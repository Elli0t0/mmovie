import { useEffect, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { api } from "../api";
import PosterCard from "../components/PosterCard";

const COLUMNS = 6;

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
  const { data, isLoading } = useQuery({
    queryKey: ["titles", kind, query, sort],
    queryFn: () =>
      api.listTitles({
        kind: kind || undefined,
        query: query || undefined,
        sort,
        limit: 5000,
      }),
  });

  const rows = Math.ceil((data?.length ?? 0) / COLUMNS);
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
          className="rounded-panel bg-surface px-3 py-1 text-sm outline-none"
        />
        <select
          value={sort}
          onChange={(e) => setSort(e.target.value)}
          className="rounded-panel bg-surface px-3 py-1 text-sm"
        >
          <option value="title">Title</option>
          <option value="year">Year</option>
          <option value="added">Recently added</option>
          <option value="rating">TMDB rating</option>
        </select>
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
              }}
              className="grid grid-cols-6 gap-4 pb-4"
            >
              {data
                ?.slice(row.index * COLUMNS, row.index * COLUMNS + COLUMNS)
                .map((t) => <PosterCard key={t.id} title={t} />)}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
