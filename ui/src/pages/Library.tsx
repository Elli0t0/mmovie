import { useCallback, useEffect, useRef, useState } from "react";
import { useSearchParams } from "react-router-dom";
import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { api } from "../api";
import PosterCard from "../components/PosterCard";
import Sheet from "../components/Sheet";

const GAP = 12;
const columnsFor = (w: number) => (w < 640 ? 3 : w < 1024 ? 4 : w < 1440 ? 6 : 8);

function useDebounced<T>(value: T, ms = 250) {
  const [v, setV] = useState(value);
  useEffect(() => {
    const t = setTimeout(() => setV(value), ms);
    return () => clearTimeout(t);
  }, [value, ms]);
  return v;
}

const inputClass =
  "min-h-11 w-full rounded-panel bg-surface-2 px-3 text-sm outline-none";
const labelClass = "mb-1 block text-xs font-medium uppercase tracking-wide text-muted";

export default function Library() {
  const [sp, setSp] = useSearchParams();
  const patch = useCallback(
    (changes: Record<string, string>) =>
      setSp(
        (prev) => {
          const next = new URLSearchParams(prev);
          for (const [k, v] of Object.entries(changes))
            if (v) next.set(k, v);
            else next.delete(k);
          return next;
        },
        { replace: true },
      ),
    [setSp],
  );

  const kind = sp.get("kind") ?? "";
  const sort = sp.get("sort") ?? "title";
  const genre = sp.get("genre") ?? "";
  const yearFrom = sp.get("from") ?? "";
  const yearTo = sp.get("to") ?? "";
  const watched = sp.get("watched") ?? ""; // "" | yes | no
  const minRating = sp.get("min") ?? ""; // stars 1-5
  const unmatched = sp.get("unmatched") === "1";
  const favorite = sp.get("fav") === "1";

  const [search, setSearch] = useState(sp.get("q") ?? "");
  const q = useDebounced(search);
  useEffect(() => {
    patch({ q });
  }, [q, patch]);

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

  const [sheet, setSheet] = useState(false);
  const activeFilters = [
    genre,
    yearFrom,
    yearTo,
    watched,
    minRating,
    unmatched && "1",
    favorite && "1",
  ].filter(Boolean).length;

  const { data: items = [], isLoading } = useQuery({
    queryKey: [
      "titles",
      { kind, q, sort, genre, yearFrom, yearTo, watched, minRating, unmatched, favorite },
    ],
    placeholderData: keepPreviousData,
    queryFn: () =>
      api.listTitles({
        kind: kind || undefined,
        query: q || undefined,
        sort,
        genre: genre || undefined,
        yearFrom: yearFrom ? Number(yearFrom) : undefined,
        yearTo: yearTo ? Number(yearTo) : undefined,
        watched: watched ? watched === "yes" : undefined,
        minPersonal: minRating ? Number(minRating) * 2 : undefined,
        unmatched: unmatched || undefined,
        favorite: favorite || undefined,
        limit: 5000,
      }),
  });

  // --- virtual grid ---
  const parentRef = useRef<HTMLDivElement>(null);
  const [cols, setCols] = useState(() => columnsFor(window.innerWidth));
  useEffect(() => {
    const on = () => setCols(columnsFor(window.innerWidth));
    window.addEventListener("resize", on);
    return () => window.removeEventListener("resize", on);
  }, []);
  const rows = Math.ceil(items.length / cols);
  const estimate = useCallback(() => {
    const w = (window.innerWidth - 32 - GAP * (cols - 1)) / cols; // 32 = page padding
    return Math.round(w * 1.5 + 56 + GAP); // 2:3 poster + 2-line title + meta
  }, [cols]);
  const virt = useVirtualizer({
    count: rows,
    getScrollElement: () => parentRef.current,
    estimateSize: estimate,
    overscan: 4,
    initialOffset: Number(sessionStorage.getItem("lib-scroll") ?? 0),
  });
  useEffect(() => {
    virt.measure();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [cols]);

  // Scroll to top when filters/search change (not on first mount: restore).
  const filterKey = [kind, q, sort, genre, yearFrom, yearTo, watched, minRating, unmatched, favorite].join("|");
  const firstFilter = useRef(true);
  useEffect(() => {
    if (firstFilter.current) {
      firstFilter.current = false;
      return;
    }
    parentRef.current?.scrollTo(0, 0);
    sessionStorage.setItem("lib-scroll", "0");
  }, [filterKey]);

  const resetFilters = () =>
    patch({ sort: "", genre: "", from: "", to: "", watched: "", min: "", unmatched: "", fav: "" });

  return (
    <div className="ambient-cool flex h-full flex-col">
      <header className="shrink-0 space-y-3 px-4 pb-3 pt-4">
        <div className="flex items-baseline gap-2">
          <h1 className="page-title">Library</h1>
          <span className="text-xs text-muted">{items.length}</span>
        </div>
        <div className="flex gap-2 overflow-x-auto">
          {(
            [
              ["", "All"],
              ["movie", "Movies"],
              ["series", "Series"],
            ] as const
          ).map(([k, label]) => (
            <button
              key={k || "all"}
              onClick={() => patch({ kind: k })}
              className={`min-h-9 shrink-0 rounded-full px-4 text-sm ${
                kind === k ? "bg-accent text-white" : "bg-surface text-muted"
              }`}
            >
              {label}
            </button>
          ))}
        </div>
        <div className="flex gap-2">
          <input
            ref={searchRef}
            type="search"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Search"
            aria-label="Search library"
            className="min-h-11 min-w-0 flex-1 rounded-panel bg-surface px-3 text-sm outline-none"
          />
          <button
            onClick={() => setSheet(true)}
            className="min-h-11 shrink-0 rounded-panel bg-surface px-4 text-sm"
          >
            Filters
            {activeFilters > 0 && (
              <span className="ml-2 rounded-full bg-accent px-1.5 text-xs text-white">
                {activeFilters}
              </span>
            )}
          </button>
        </div>
      </header>

      <div
        ref={parentRef}
        className="min-h-0 flex-1 overflow-y-auto px-4"
        onScroll={(e) =>
          sessionStorage.setItem("lib-scroll", String(e.currentTarget.scrollTop))
        }
      >
        {isLoading && <p className="mt-16 text-center text-sm text-muted">Loading…</p>}
        {!isLoading && items.length === 0 && (
          <p className="mt-16 text-center text-sm text-muted">
            {activeFilters || q
              ? "No titles match."
              : "Nothing here yet — add a folder in Settings."}
          </p>
        )}
        <div style={{ height: virt.getTotalSize(), position: "relative" }}>
          {virt.getVirtualItems().map((row) => (
            <div
              key={row.key}
              data-index={row.index}
              ref={virt.measureElement}
              className="absolute left-0 top-0 grid w-full gap-3 pb-3"
              style={{
                transform: `translateY(${row.start}px)`,
                gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))`,
              }}
            >
              {items
                .slice(row.index * cols, row.index * cols + cols)
                .map((t) => (
                  <PosterCard key={t.id} title={t} />
                ))}
            </div>
          ))}
        </div>
      </div>

      <Sheet open={sheet} onClose={() => setSheet(false)} title="Filters">
        <div className="space-y-4">
          <div>
            <label htmlFor="lib-sort" className={labelClass}>
              Sort by:
            </label>
            <select
              id="lib-sort"
              value={sort}
              onChange={(e) => patch({ sort: e.target.value === "title" ? "" : e.target.value })}
              className={inputClass}
            >
              <option value="title">Title</option>
              <option value="year">Year</option>
              <option value="added">Recently added</option>
              <option value="rating">TMDB rating</option>
              <option value="personal">My rating</option>
            </select>
          </div>
          <div>
            <label htmlFor="lib-genre" className={labelClass}>
              Genre
            </label>
            <input
              id="lib-genre"
              value={genre}
              onChange={(e) => patch({ genre: e.target.value })}
              placeholder="e.g. Drama"
              className={inputClass}
            />
          </div>
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label htmlFor="lib-from" className={labelClass}>
                Year from
              </label>
              <input
                id="lib-from"
                value={yearFrom}
                onChange={(e) => patch({ from: e.target.value })}
                inputMode="numeric"
                placeholder="1990"
                className={inputClass}
              />
            </div>
            <div>
              <label htmlFor="lib-to" className={labelClass}>
                Year to
              </label>
              <input
                id="lib-to"
                value={yearTo}
                onChange={(e) => patch({ to: e.target.value })}
                inputMode="numeric"
                placeholder="2026"
                className={inputClass}
              />
            </div>
          </div>
          <div>
            <span className={labelClass}>Watched</span>
            <div className="grid grid-cols-3 gap-1 rounded-panel bg-surface-2 p-1">
              {(
                [
                  ["", "Any"],
                  ["yes", "Watched"],
                  ["no", "Unwatched"],
                ] as const
              ).map(([v, label]) => (
                <button
                  key={v || "any"}
                  aria-pressed={watched === v}
                  onClick={() => patch({ watched: v })}
                  className={`min-h-11 rounded-panel text-sm ${
                    watched === v ? "bg-accent text-white" : "text-muted"
                  }`}
                >
                  {label}
                </button>
              ))}
            </div>
          </div>
          <div>
            <label htmlFor="lib-min" className={labelClass}>
              My rating at least
            </label>
            <select
              id="lib-min"
              value={minRating}
              onChange={(e) => patch({ min: e.target.value })}
              className={inputClass}
            >
              <option value="">Any</option>
              {[1, 2, 3, 4, 5].map((s) => (
                <option key={s} value={s}>
                  {"★".repeat(s)}
                </option>
              ))}
            </select>
          </div>
          {(
            [
              ["Favorites only", favorite, () => patch({ fav: favorite ? "" : "1" })],
              ["Unmatched only", unmatched, () => patch({ unmatched: unmatched ? "" : "1" })],
            ] as const
          ).map(([label, on, toggle]) => (
            <button
              key={label}
              role="switch"
              aria-checked={on}
              onClick={toggle}
              className="flex min-h-11 w-full items-center justify-between rounded-panel bg-surface-2 px-3 text-sm"
            >
              {label}
              <span
                className={`relative h-6 w-11 shrink-0 rounded-full ${on ? "bg-accent" : "bg-surface"}`}
              >
                <span
                  className={`absolute top-0.5 size-5 rounded-full bg-white transition-all ${
                    on ? "left-[22px]" : "left-0.5"
                  }`}
                />
              </span>
            </button>
          ))}
          <div className="flex gap-2 pb-2">
            <button
              onClick={resetFilters}
              className="min-h-11 flex-1 rounded-panel bg-surface-2 text-sm text-muted"
            >
              Reset
            </button>
            <button
              onClick={() => setSheet(false)}
              className="min-h-11 flex-1 rounded-panel bg-accent text-sm text-white"
            >
              Done
            </button>
          </div>
        </div>
      </Sheet>
    </div>
  );
}
