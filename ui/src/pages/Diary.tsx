import { Link } from "react-router-dom";
import { useQuery } from "@tanstack/react-query";
import { api, type WatchLogEntry } from "../api";
import { imageSrc } from "../api/images";
import AmbientLayer from "../components/AmbientLayer";
import SectionHeader from "../components/SectionHeader";
import EmptyState from "../components/EmptyState";

function Row({ e }: { e: WatchLogEntry }) {
  const src = imageSrc(e.poster_path);
  const date = new Date(e.watched_at * 1000);
  const stars = e.rating != null ? Math.round(e.rating / 2) : 0;
  return (
    <Link to={`/title/${e.title_id}`} className="flex items-center gap-3 border-b border-border py-2">
      <div className="relative h-[72px] w-12 shrink-0 overflow-hidden rounded-[6px] bg-surface">
        {src && <img src={src} alt="" loading="lazy" decoding="async" className="absolute inset-0 h-full w-full object-cover" />}
      </div>
      <div className="min-w-0 flex-1">
        <div className="truncate text-sm font-medium">{e.title}</div>
        <div className="text-xs text-muted">
          {[e.season != null && e.episode != null ? `S${String(e.season).padStart(2, "0")}E${String(e.episode).padStart(2, "0")}` : null,
            e.year].filter(Boolean).join(" · ")}
        </div>
        {stars > 0 && <div className="text-xs text-gold">{"★".repeat(stars)}<span className="text-muted">{"★".repeat(5 - stars)}</span></div>}
      </div>
      <div className="shrink-0 text-xs text-muted">
        {date.toLocaleDateString(undefined, { day: "numeric", month: "short" })}
      </div>
    </Link>
  );
}

export default function Diary() {
  const { data = [], isLoading } = useQuery({ queryKey: ["diary"], queryFn: api.listWatchLog });
  const months = new Map<string, WatchLogEntry[]>();
  for (const e of data) {
    const k = new Date(e.watched_at * 1000).toLocaleDateString(undefined, { month: "long", year: "numeric" });
    months.set(k, [...(months.get(k) ?? []), e]);
  }
  return (
    <div className="relative min-h-full"><AmbientLayer kind="cool" /><div className="container-page relative pb-6 pt-4">
      <div className="gutter mb-4 flex items-baseline justify-between">
        <h1 className="page-title">Diary</h1>
        <Link to="/recap" className="text-sm text-accent">Recap</Link>
      </div>
      {!isLoading && data.length === 0 && (
        <EmptyState title="Nothing watched yet" body="Mark something watched and it lands here." />
      )}
      {[...months.entries()].map(([month, entries]) => (
        <section key={month} className="mb-6">
          <SectionHeader title={month} count={entries.length} />
          <div className="gutter">{entries.map((e) => <Row key={e.id} e={e} />)}</div>
        </section>
      ))}
    </div>
    </div>
  );
}
