import { Component, lazy, Suspense, useEffect, useLayoutEffect, useRef, type ReactNode } from "react";
import { HashRouter, NavLink, Route, Routes, useLocation } from "react-router-dom";
import { listen } from "@tauri-apps/api/event";
import { useQueryClient } from "@tanstack/react-query";
import ToastHost from "./components/ToastHost";
import PerfMeter, { perfEnabled } from "./components/PerfMeter";
import { toast } from "./components/toast";
import { useJobs } from "./components/jobs";
import { BookIcon, FolderIcon, GridIcon, HomeIcon, SlidersIcon } from "./components/icons";
const Home = lazy(() => import("./pages/Home"));
const Library = lazy(() => import("./pages/Library"));
const Settings = lazy(() => import("./pages/Settings"));
const Details = lazy(() => import("./pages/Details"));
const Collections = lazy(() => import("./pages/Collections"));
const Diary = lazy(() => import("./pages/Diary"));
const Recap = lazy(() => import("./pages/Recap"));
const Watchlist = lazy(() => import("./pages/Watchlist"));

const tabs = [
  { to: "/", label: "Home", Icon: HomeIcon },
  { to: "/library", label: "Library", Icon: GridIcon },
  { to: "/collections", label: "Collections", Icon: FolderIcon },
  { to: "/diary", label: "Diary", Icon: BookIcon },
  { to: "/settings", label: "Settings", Icon: SlidersIcon },
];
const linkClass = ({ isActive }: { isActive: boolean }) =>
  `flex min-h-14 flex-1 flex-col items-center justify-center gap-1 rounded-panel px-1 py-2 text-[11px] sm:min-h-11 sm:flex-none sm:flex-row sm:justify-start sm:gap-3 sm:px-3 sm:text-sm ${
    isActive ? "bg-white/[.06] text-accent" : "text-muted"}`;

type Progress = { done: number; total: number };
type EnrichSummary = { matched: number; not_found: number; failed: number; images_failed: number };

export default function App() {
  const qc = useQueryClient();
  const mainRef = useRef<HTMLElement>(null);
  const job = useJobs((s) => s.job);
  useEffect(() => {
    let lastProgress = 0;
    const setJob = useJobs.getState().set;
    const uns = [
      listen("playback-ended", () => {
        qc.invalidateQueries({ queryKey: ["continue"] });
        qc.invalidateQueries({ queryKey: ["details"] });
        qc.invalidateQueries({ queryKey: ["titles"] });
        qc.invalidateQueries({ queryKey: ["home"] });
      }),
      listen<EnrichSummary>("metadata-done", (e) => {
        setJob(null);
        qc.invalidateQueries({ queryKey: ["titles"] });
        qc.invalidateQueries({ queryKey: ["home"] });
        qc.invalidateQueries({ queryKey: ["details"] });
        qc.invalidateQueries({ queryKey: ["continue"] });
        qc.invalidateQueries({ queryKey: ["stats"] });
        qc.invalidateQueries({ queryKey: ["health"] });
        const s = e.payload;
        // All-zero summary also fires after an error (already toasted via
        // playback-error); don't add a misleading "Matched 0".
        if (!s || (s.matched === 0 && s.not_found === 0 && s.failed === 0 && s.images_failed === 0)) return;
        if (s.failed > 0) {
          toast.error(`TMDB unreachable — ${s.failed} failed, will retry on Fetch posters`);
        } else {
          const parts = [`Matched ${s.matched}`];
          if (s.not_found > 0) parts.push(`${s.not_found} not found`);
          if (s.images_failed > 0) parts.push(`${s.images_failed} posters failed`);
          toast.success(parts.join(" · "));
        }
      }),
      listen<string>("playback-error", (e) => toast.error(e.payload)),
      listen("playback-progress", () => {
        // Throttle: progress ticks must not invalidate on every event (P7).
        const now = Date.now();
        if (now - lastProgress < 15_000) return;
        lastProgress = now;
        qc.invalidateQueries({ queryKey: ["continue"] });
      }),
      listen<Progress>("scan-progress", (e) => {
        const { done, total } = e.payload;
        // done === total (incl. empty scan) means scanning finished.
        setJob(total > 0 && done >= total ? null : { label: "Scanning", done, total });
        if (done >= total) {
          qc.invalidateQueries({ queryKey: ["titles"] });
          qc.invalidateQueries({ queryKey: ["home"] });
          qc.invalidateQueries({ queryKey: ["details"] });
        }
      }),
      listen<Progress>("metadata-progress", (e) => {
        const { done, total } = e.payload;
        setJob({ label: "Matching", done, total });
      }),
    ];
    return () => {
      uns.forEach((un) => un.then((f) => f()));
    };
  }, [qc]);
  const pct = job && job.total > 0 ? Math.min(100, (job.done / job.total) * 100) : null;
  return (
    <HashRouter>
      <div className="app-shell flex h-screen overflow-hidden bg-bg text-text">
        <nav className="app-nav relative z-10 flex shrink-0 items-stretch gap-0.5 bg-bg sm:w-[232px] sm:flex-col sm:gap-1 sm:border-r sm:border-border sm:p-4">
          <div className="mb-6 px-3 text-lg font-semibold">mmovie</div>
          {tabs.map(({ to, label, Icon }) => (
            <NavLink key={to} to={to} end={to === "/"} className={linkClass}>
              <span className="grid size-6 shrink-0 place-items-center"><Icon className="size-6" /></span>
              {label}
            </NavLink>
          ))}
        </nav>
        <main ref={mainRef} className="relative min-h-0 min-w-0 flex-1 overflow-y-auto">
          {job && (
            <div className="sticky top-0 z-30 h-0.5 bg-surface-2" role="progressbar"
              aria-label={job.label} aria-valuemin={0} aria-valuemax={job.total || undefined}
              aria-valuenow={job.total > 0 ? job.done : undefined}>
              <div className={`h-full origin-left bg-accent transition-transform duration-150 ${pct == null ? "w-1/6 animate-pulse" : "w-full"}`}
                style={pct == null ? undefined : { transform: `scaleX(${pct / 100})` }} />
            </div>
          )}
          <PageRoutes onRoute={() => { mainRef.current?.scrollTo(0, 0); }} />
        </main>
        <ToastHost />
        {perfEnabled() && <PerfMeter />}
      </div>
    </HashRouter>
  );
}

function PageRoutes({ onRoute }: { onRoute: () => void }) {
  const { pathname } = useLocation();
  // Block body: onRoute must not return scrollTo()'s Promise (new Chrome
  // returns one) — React would call it as effect cleanup and crash.
  useLayoutEffect(() => { onRoute(); }, [pathname]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div key={pathname} className="page-enter h-full min-h-0">
      <ErrorBoundary key={pathname}>
        <Suspense fallback={<p className="p-6 text-muted">Loading…</p>}>
      <Routes>
        <Route path="/" element={<Home />} />
        <Route path="/library" element={<Library />} />
        <Route path="/settings" element={<Settings />} />
        <Route path="/collections" element={<Collections />} />
        <Route path="/diary" element={<Diary />} />
        <Route path="/recap" element={<Recap />} />
        <Route path="/watchlist" element={<Watchlist />} />
        <Route path="/title/:id" element={<Details />} />
      </Routes>
        </Suspense>
      </ErrorBoundary>
    </div>
  );
}

/** A render crash must never be a pure black screen: show it + Reload. */
class ErrorBoundary extends Component<{ children: ReactNode }, { error: Error | null }> {
  state = { error: null as Error | null };
  static getDerivedStateFromError(error: Error) {
    return { error };
  }
  componentDidCatch(error: Error) {
    console.error("mmovie render error:", error);
  }
  render() {
    if (!this.state.error) return this.props.children;
    return (
      <div className="flex h-full min-h-0 flex-col items-center justify-center gap-3 p-6 text-center">
        <p className="t-h1">Something went wrong</p>
        <p className="max-w-md break-words text-sm text-muted">{this.state.error.message}</p>
        <button className="btn-primary" onClick={() => window.location.reload()}>Reload</button>
      </div>
    );
  }
}
