import { lazy, Suspense, useEffect, useState } from "react";
import { HashRouter, NavLink, Route, Routes } from "react-router-dom";
import { listen } from "@tauri-apps/api/event";
import { useQueryClient } from "@tanstack/react-query";
const Home = lazy(() => import("./pages/Home"));
const Library = lazy(() => import("./pages/Library"));
const Settings = lazy(() => import("./pages/Settings"));
const Details = lazy(() => import("./pages/Details"));
const Collections = lazy(() => import("./pages/Collections"));

const linkClass = ({ isActive }: { isActive: boolean }) =>
  `block rounded-panel px-3 py-2 text-sm ${isActive ? "bg-surface-2 text-text" : "text-muted"}`;

export default function App() {
  const qc = useQueryClient();
  const [toast, setToast] = useState("");
  useEffect(() => {
    const uns = [
      listen("playback-ended", () => qc.invalidateQueries()),
      listen("metadata-done", () => qc.invalidateQueries()),
      listen<string>("playback-error", (e) => {
        setToast(`Playback failed: ${e.payload}`);
        setTimeout(() => setToast(""), 6000);
      }),
      listen("playback-progress", () =>
        qc.invalidateQueries({ queryKey: ["continue"] }),
      ),
    ];
    return () => {
      uns.forEach((un) => un.then((f) => f()));
    };
  }, [qc]);
  return (
    <HashRouter>
      <div className="app-shell flex h-screen bg-bg text-text">
        <nav className="app-nav w-48 shrink-0 space-y-1 border-r border-border p-4">
          <div className="mb-6 px-3 text-lg font-semibold">mmovie</div>
          <NavLink to="/" className={linkClass}>Home</NavLink>
          <NavLink to="/library" className={linkClass}>Library</NavLink>
          <NavLink to="/collections" className={linkClass}>Collections</NavLink>
          <NavLink to="/settings" className={linkClass}>Settings</NavLink>
        </nav>
        <main className="min-w-0 flex-1 overflow-y-auto">
          {toast && (
            <div className="fixed bottom-20 left-1/2 z-50 -translate-x-1/2 rounded-panel bg-danger px-4 py-2 text-sm text-white">
              {toast}
            </div>
          )}
          <Suspense fallback={<p className="p-6 text-muted">Loading…</p>}>
          <Routes>
            <Route path="/" element={<Home />} />
            <Route path="/library" element={<Library />} />
            <Route path="/settings" element={<Settings />} />
            <Route path="/collections" element={<Collections />} />
            <Route path="/title/:id" element={<Details />} />
          </Routes>
          </Suspense>
        </main>
      </div>
    </HashRouter>
  );
}
