import { useEffect, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { api } from "../api";
import PosterCard from "../components/PosterCard";

function columnsForWidth(w: number) {
  return w < 640 ? 3 : w < 1024 ? 4 : 6;
}

export default function Library() {
  const searchRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "/" && document.activeElement?.tagName !== "INPUT") {
        e.preventDefault();
        searchRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const [kind, setKind] = useState<string>("");
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState("title");
  const [genre, setGenre] = useState("");
  const [yearFrom, setYearFrom] = useState("");
  const [yearTo, setYearTo] = useState("");
  const [watched, setWatched] = useState("");
  const [minPersonal, setMinPersonal] = useState("");
  const [unmatched, setUnmatched] = useState(false);
  const [columns, setColumns] = useState(() =>
    columnsForWidth(window.innerWidth),
  );
  useEffect(() => {
    const onResize = () => setColumns(columnsForWidth(window.innerWidth));
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);
  const { data, isLoading } = useQuery({
    queryKey: ["titles", kind, query, sort, genre, yearFrom, yearTo, watched, minPersonal, unmatched],
    queryFn: () =>
      api.listTitles({
        kind: kind || undefined,
        query: query || undefined,
        sort,
        genre: genre || undefined,
        yearFrom: yearFrom ? Number(yearFrom) : undefined,
        yearTo: yearTo ? Number(yearTo) : undefined,
        watched: watched === "" ? undefined : watched === "yes",
        minPersonal: minPersonal ? Number(minPersonal) : undefined,
        unmatched: unmatched || undefined,
        limit: 5000,
      }),
  });

  const rows = Math.ceil((data?.length ?? 0) / columns);
  const parentRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualizer({
    count: rows,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 300,
    overscan: 2,
  });

  return (
    <div className="flex h-full flex-col p-6">
      <div className="mb-4 flex flex-wrap items-center gap-3">
        <h1 className="text-xl font-semibold">Library</h1>
        {(["", "movie", "series"] as const).map((k) => (
          <button
            key={k || "all"}
            onClick={() => setKind(k)}
            className={`rounded-panel px-3 py-1 text-sm ${
              kind === k ? "bg-accent text-white" : "bg-surface text-muted"
            }`}
          >
            {k === "" ? "All" : k === "movie" ? "Movies" : "Series"}
          </button>
        ))}
        <input
          ref={searchRef}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search"
          className="min-h-11 w-full rounded-panel bg-surface px-3 py-2 text-sm outline-none sm:w-auto"
        />
        <select
          value={sort}
          onChange={(e) => setSort(e.target.value)}
          className="min-h-11 w-full rounded-panel bg-surface px-3 py-2 text-sm sm:w-auto"
        >
          <option value="title">Title</option>
          <option value="year">Year</option>
          <option value="added">Recently added</option>
          <option value="rating">TMDB rating</option>
          <option value="personal">My rating</option>
        </select>
      </div>
      <div className="mb-4 flex flex-wrap gap-2">
        <input value={genre} onChange={(e) => setGenre(e.target.value)} placeholder="Genre"
          className="min-h-11 flex-1 rounded-panel bg-surface px-3 py-2 text-sm outline-none" />
        <input value={yearFrom} onChange={(e) => setYearFrom(e.target.value)} placeholder="Year from" inputMode="numeric"
          className="min-h-11 w-28 rounded-panel bg-surface px-3 py-2 text-sm outline-none" />
        <input value={yearTo} onChange={(e) => setYearTo(e.target.value)} placeholder="Year to" inputMode="numeric"
          className="min-h-11 w-28 rounded-panel bg-surface px-3 py-2 text-sm outline-none" />
        <select value={watched} onChange={(e) => setWatched(e.target.value)}
          className="min-h-11 rounded-panel bg-surface px-3 py-2 text-sm">
          <option value="">Watched: any</option>
          <option value="yes">Watched</option>
          <option value="no">Unwatched</option>
        </select>
        <input value={minPersonal} onChange={(e) => setMinPersonal(e.target.value)} placeholder="My rating ≥" inputMode="decimal"
          className="min-h-11 w-28 rounded-panel bg-surface px-3 py-2 text-sm outline-none" />
        <label className="flex min-h-11 items-center gap-2 rounded-panel bg-surface px-3 py-2 text-sm">
          <input type="checkbox" checked={unmatched} onChange={(e) => setUnmatched(e.target.checked)} />
          Unmatched
        </label>
      </div>
      {isLoading && <p className="text-muted">Loading…</p>}
      <div ref={parentRef} className="min-h-0 flex-1 overflow-y-auto">
        <div
          style={{ height: virtualizer.getTotalSize(), position: "relative" }}
        >
          {virtualizer.getVirtualItems().map((row) => (
            <div
              key={row.key}
              style={{
                position: "absolute",
                top: 0,
                left: 0,
                width: "100%",
                transform: `translateY(${row.start}px)`,
                gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`,
              }}
              className="grid gap-4 pb-4"
            >
              {data
                ?.slice(row.index * columns, row.index * columns + columns)
                .map((t) => <PosterCard key={t.id} title={t} />)}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
