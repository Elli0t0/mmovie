import { Link } from "react-router-dom";
import AmbientLayer from "../components/AmbientLayer";
import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import EmptyState from "../components/EmptyState";
import SectionHeader from "../components/SectionHeader";

function Tile({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-panel bg-surface p-3">
      <div className="truncate text-xl font-semibold">{value}</div>
      <div className="mt-1 text-xs text-muted">{label}</div>
    </div>
  );
}

const ACHIEVEMENTS: { at: number; name: string }[] = [
  { at: 1, name: "First film" },
  { at: 10, name: "Ten watched" },
  { at: 25, name: "Regular" },
  { at: 50, name: "Fifty watched" },
  { at: 100, name: "Century" },
  { at: 250, name: "Marathon" },
  { at: 500, name: "Five hundred" },
];

export default function Recap() {
  const { data: s, isLoading } = useQuery({ queryKey: ["recap"], queryFn: api.recapStats });
  const maxGenre = Math.max(1, ...(s?.genres.map((g) => g.count) ?? [1]));
  const maxHist = Math.max(1, ...(s?.histogram ?? [1]));

  // Heatmap: last 26 weeks, columns = weeks, rows = weekdays (Mon first).
  const counts = new Map((s?.days ?? []).map((d) => [d.day, d.count]));
  const today = new Date();
  today.setHours(0, 0, 0, 0);
  const start = new Date(today);
  start.setDate(start.getDate() - 181 - ((start.getDay() + 6) % 7));
  const cells: { key: string; count: number; future: boolean }[] = [];
  for (let i = 0; i < 26 * 7; i++) {
    const d = new Date(start);
    d.setDate(d.getDate() + i);
    const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    cells.push({ key, count: counts.get(key) ?? 0, future: d > today });
  }
  const shade = (c: number) =>
    c === 0 ? "bg-surface-2" : c === 1 ? "bg-gold/40" : c === 2 ? "bg-gold/70" : "bg-gold";

  return (
    <div className="relative min-h-full"><AmbientLayer kind="cool" /><div className="container-page relative pb-6 pt-4">
      <div className="mb-4 flex items-baseline justify-between gutter">
        <h1 className="page-title">Recap</h1>
        <Link to="/diary" className="text-sm text-accent">Diary</Link>
      </div>
      {!isLoading && s && s.total === 0 && (
        <EmptyState title="Nothing watched yet" body="Your recap builds itself as you watch." />
      )}
      {s && s.total > 0 && (
        <>
          <div className="mb-6 grid grid-cols-2 gap-2 gutter sm:grid-cols-4">
            <Tile label="Watched" value={String(s.total)} />
            <Tile label="Hours" value={(s.minutes / 60).toFixed(1)} />
            <Tile label="Top genre" value={s.genres[0]?.genre ?? "—"} />
            <Tile label="Avg rating" value={s.avg_rating != null ? `${(s.avg_rating / 2).toFixed(1)} ★` : "—"} />
            <Tile label="Movies" value={String(s.movies)} />
            <Tile label="Episodes" value={String(s.episodes)} />
            <Tile label="Titles" value={String(s.distinct_titles)} />
            <Tile label="Favorites" value={String(s.favorites)} />
          </div>

          <section className="mb-6">
            <SectionHeader title="Activity" count={s.days.reduce((a, d) => a + d.count, 0)} />
            <div className="overflow-x-auto gutter pb-1">
              <div className="grid w-max grid-flow-col grid-rows-7 gap-[3px]">
                {cells.map((c) => (
                  <span key={c.key} title={`${c.key}: ${c.count}`}
                    className={`size-[11px] rounded-[2px] ${c.future ? "bg-transparent" : shade(c.count)}`} />
                ))}
              </div>
            </div>
          </section>

          {s.genres.length > 0 && (
            <section className="mb-6">
              <SectionHeader title="Genres" />
              <div className="space-y-2 gutter">
                {s.genres.map((g) => (
                  <div key={g.genre} className="flex items-center gap-3 text-sm">
                    <span className="w-24 shrink-0 truncate">{g.genre}</span>
                    <span className="h-2 flex-1 rounded bg-surface-2">
                      <span className="block h-full rounded bg-gold" style={{ width: `${(g.count / maxGenre) * 100}%` }} />
                    </span>
                    <span className="w-8 shrink-0 text-right text-muted">{g.count}</span>
                  </div>
                ))}
              </div>
            </section>
          )}

          {s.rated > 0 && (
            <section className="mb-6">
              <SectionHeader title="My ratings" count={s.rated} />
              <div className="space-y-2 gutter">
                {s.histogram.map((c, i) => (
                  <div key={i} className="flex items-center gap-3 text-sm">
                    <span className="w-24 shrink-0 text-gold">{"★".repeat(i + 1)}</span>
                    <span className="h-2 flex-1 rounded bg-surface-2">
                      <span className="block h-full rounded bg-accent" style={{ width: `${(c / maxHist) * 100}%` }} />
                    </span>
                    <span className="w-8 shrink-0 text-right text-muted">{c}</span>
                  </div>
                ))}
              </div>
            </section>
          )}

          <section>
            <SectionHeader title="Achievements" />
            <div className="flex flex-wrap gap-2 gutter">
              {ACHIEVEMENTS.map((a) => {
                const on = s.total >= a.at;
                return (
                  <span key={a.at}
                    className={`rounded-full gutter py-2 text-sm ${on ? "bg-gold text-black" : "bg-surface text-muted"}`}>
                    {a.name} · {a.at}
                  </span>
                );
              })}
            </div>
          </section>
        </>
      )}
    </div>
    </div>
  );
}
