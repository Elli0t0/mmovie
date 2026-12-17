import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { useSearchParams } from "react-router-dom";
import { keepPreviousData, useQuery, useQueryClient } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { api } from "../api";
import PosterCard from "../components/PosterCard";
import Sheet from "../components/Sheet";
import EmptyState from "../components/EmptyState";
import { GridIcon, SearchIcon } from "../components/icons";
import { toast } from "../components/toast";

const META_H = 52;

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
const pillClass = (active: boolean) => `pill shrink-0 ${active ? "pill-active" : ""}`;
const DECADES = [1950, 1960, 1970, 1980, 1990, 2000, 2010, 2020];

export default function Library() {
  const qc = useQueryClient();
  const hideTitle = (id: number) =>
    api.setTitleHidden(id, true).then(
      () => {
        qc.invalidateQueries({ queryKey: ["titles"] });
        qc.invalidateQueries({ queryKey: ["home"] });
        qc.invalidateQueries({ queryKey: ["details"] });
        qc.invalidateQueries({ queryKey: ["hidden"] });
        toast.success("Hidden — restore in Settings → Data");
      },
      (e) => toast.error(`Hide failed: ${e}`),
    );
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
  const runtimeMin = sp.get("rtmin") ?? "";
  const runtimeMax = sp.get("rtmax") ?? "";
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
    watched, minRating, unmatched && "1", favorite && "1",
    yearFrom && "1", runtimeMin && "1", runtimeMax && "1",
  ].filter(Boolean).length;
  const anyFilter = Boolean(
    kind || genre || yearFrom || yearTo || runtimeMin || runtimeMax || activeFilters,
  );

  const { data: genres = [] } = useQuery({
    queryKey: ["genres"],
    queryFn: () => api.listGenres(),
  });
  const unmatchedCount = useQuery({
    queryKey: ["titles", "unmatched-count"],
    queryFn: () => api.listTitles({ unmatched: true, limit: 5000 }),
  });
  const decade =
    yearFrom && Number(yearTo) === Number(yearFrom) + 9 && DECADES.includes(Number(yearFrom))
      ? yearFrom
      : "";
  const runtime =
    runtimeMax === "89"
      ? "lt90"
      : runtimeMin === "90" && runtimeMax === "119"
        ? "90-119"
        : runtimeMin === "120" && !runtimeMax
          ? "120plus"
          : "";

  const { data: items = [], isLoading } = useQuery({
    queryKey: [
      "titles",
      { kind, q, sort, genre, yearFrom, yearTo, runtimeMin, runtimeMax, watched, minRating, unmatched, favorite },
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
        runtimeMin: runtimeMin ? Number(runtimeMin) : undefined,
        runtimeMax: runtimeMax ? Number(runtimeMax) : undefined,
        watched: watched ? watched === "yes" : undefined,
        minPersonal: minRating ? Number(minRating) * 2 : undefined,
        unmatched: unmatched || undefined,
        favorite: favorite || undefined,
        limit: 5000,
      }),
  });

  // --- virtual grid: fixed-height rows, container-based columns (P4) ---
  const parentRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const el = parentRef.current;
    if (!el) return;
    const ro = new ResizeObserver(([e]) => setWidth(Math.floor(e.contentRect.width)));
    ro.observe(el);
    setWidth(el.clientWidth); // ResizeObserver corrects to content box
    return () => ro.disconnect();
  }, []);
  // Phones: always 3 columns (B7 — 2 huge columns felt like a gallery).
  const gap = width > 0 && width < 480 ? 10 : 16;
  const minCard = width > 0 && width < 480 ? 104 : 150;
  const cols = width > 0 && width < 480
    ? 3
    : Math.max(3, Math.floor((width + gap) / (minCard + gap)));
  const cardW = width > 0 ? (width - gap * (cols - 1)) / cols : minCard;
  const rowH = Math.round(cardW * 1.5) + META_H + gap;
  const rows = Math.ceil(items.length / cols);
  // Scroll position in a ref; storage written once on unmount (P3).
  const scrollTop = useRef(Number(sessionStorage.getItem("lib-scroll") ?? 0));
  useEffect(
    () => () => sessionStorage.setItem("lib-scroll", String(scrollTop.current)),
    [],
  );
  const virt = useVirtualizer({
    count: rows,
    getScrollElement: () => parentRef.current,
    estimateSize: () => rowH,
    overscan: 3,
    initialOffset: scrollTop.current,
  });
  useEffect(() => {
    virt.measure();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [rowH]);

  // Scroll to top when filters/search change (not on first mount: restore).
  const filterKey = [kind, q, sort, genre, yearFrom, yearTo, runtimeMin, runtimeMax, watched, minRating, unmatched, favorite].join("|");
  const firstFilter = useRef(true);
  useEffect(() => {
    if (firstFilter.current) {
      firstFilter.current = false;
      return;
    }
    parentRef.current?.scrollTo(0, 0);
    scrollTop.current = 0;
  }, [filterKey]);

  const resetFilters = () =>
    patch({ watched: "", min: "", unmatched: "", fav: "", from: "", to: "", rtmin: "", rtmax: "" });

  return (
    <div className="relative flex h-full min-h-0 flex-col">
      <header className="container-page gutter shrink-0 space-y-3 pb-3 pt-4">
        <div className="flex items-baseline gap-2">
          <h1 className="t-page">Library</h1>
          <span className="text-xs text-muted">{items.length}</span>
        </div>
        <div className="fade-x flex gap-2 overflow-x-auto pb-1">
          <select
            aria-label="Kind"
            value={kind}
            onChange={(e) => patch({ kind: e.target.value })}
            className={pillClass(Boolean(kind))}
          >
            <option value="">All titles</option>
            <option value="movie">Movies</option>
            <option value="series">Series</option>
          </select>
          <select
            aria-label="Genre"
            value={genre}
            onChange={(e) => patch({ genre: e.target.value })}
            className={pillClass(Boolean(genre))}
          >
            <option value="">All genres</option>
            {genre && !genres.includes(genre) && <option value={genre}>{genre}</option>}
            {genres.map((g) => (
              <option key={g} value={g}>
                {g}
              </option>
            ))}
          </select>
          <select
            aria-label="Sort by"
            value={sort}
            onChange={(e) => patch({ sort: e.target.value === "title" ? "" : e.target.value })}
            className={pillClass(sort !== "title")}
          >
            <option value="title">Sort: A–Z</option>
            <option value="year">Sort: Year</option>
            <option value="added">Sort: Recently added</option>
            <option value="rating">Sort: TMDB rating</option>
            <option value="personal">Sort: My rating</option>
          </select>
        </div>
        <div className="flex gap-2">
          <div className="relative min-w-0 flex-1">
            <SearchIcon className="pointer-events-none absolute left-3 top-1/2 size-5 -translate-y-1/2 text-muted" />
            <input
              ref={searchRef}
              type="search"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search"
              aria-label="Search library"
              className="h-11 w-full rounded-[14px] bg-surface pl-10 pr-3 text-sm outline-none"
            />
          </div>
          <button
            onClick={() => setSheet(true)}
            className="min-h-11 shrink-0 rounded-panel bg-surface px-4 text-sm"
          >
            Filters
            {activeFilters > 0 && (
              <span className="ml-2 rounded-full bg-accent px-1.5 text-xs text-black">
                {activeFilters}
              </span>
            )}
          </button>
        </div>
        {!unmatched && (unmatchedCount.data?.length ?? 0) > 0 && (
          <button onClick={() => patch({ unmatched: "1" })}
            className="flex min-h-11 w-full items-center justify-between rounded-panel border border-border bg-surface px-4 text-left text-sm">
            <span>{unmatchedCount.data!.length} titles aren&apos;t matched — review</span>
            <span className="text-accent">Review</span>
          </button>
        )}
      </header>

      <div
        ref={parentRef}
        className="container-page gutter relative min-h-0 flex-1 overflow-y-auto"
        onScroll={(e) => {
          scrollTop.current = e.currentTarget.scrollTop;
        }}
      >
        {isLoading && <p className="mt-16 text-center text-sm text-muted">Loading…</p>}
        {!isLoading && items.length === 0 && (
          anyFilter || q
            ? <EmptyState icon={GridIcon} title="No titles match" body="Try a different search or clear the filters." />
            : <EmptyState icon={GridIcon} title="Nothing here yet" body="Add a folder in Settings and scan it." action={{ label: "Settings", to: "/settings" }} />
        )}
        <div style={{ height: virt.getTotalSize(), position: "relative" }} className="relative">
          {virt.getVirtualItems().map((row) => (
            <div
              key={row.key}
              data-index={row.index}
              className="absolute left-0 top-0 grid w-full"
              style={{
                height: rowH,
                columnGap: gap,
                transform: `translateY(${row.start}px)`,
                gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))`,
              }}
            >
              {items
                .slice(row.index * cols, row.index * cols + cols)
                .map((t) => (
                  <PosterCard key={t.id} title={t} onHide={unmatched ? hideTitle : undefined} />
                ))}
            </div>
          ))}
        </div>
      </div>

      <Sheet open={sheet} onClose={() => setSheet(false)} title="Filters">
        <div className="space-y-4">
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
                    watched === v ? "bg-accent text-black" : "text-muted"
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
          <div>
            <span className={labelClass}>Decade</span>
            <select
              aria-label="Decade"
              value={decade}
              onChange={(e) =>
                patch(
                  e.target.value
                    ? { from: e.target.value, to: String(Number(e.target.value) + 9) }
                    : { from: "", to: "" },
                )
              }
              className={inputClass}
            >
              <option value="">All decades</option>
              {DECADES.map((d) => (
                <option key={d} value={d}>
                  {d}s
                </option>
              ))}
            </select>
          </div>
          <div>
            <span className={labelClass}>Runtime</span>
            <select
              aria-label="Runtime"
              value={runtime}
              onChange={(e) =>
                patch(
                  e.target.value === "lt90"
                    ? { rtmin: "", rtmax: "89" }
                    : e.target.value === "90-119"
                      ? { rtmin: "90", rtmax: "119" }
                      : e.target.value === "120plus"
                        ? { rtmin: "120", rtmax: "" }
                        : { rtmin: "", rtmax: "" },
                )
              }
              className={inputClass}
            >
              <option value="">Any runtime</option>
              <option value="lt90">Under 90 min</option>
              <option value="90-119">90–119 min</option>
              <option value="120plus">120+ min</option>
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
                  className={`absolute top-0.5 size-5 rounded-full bg-white transition-transform duration-150 ${
                    on ? "translate-x-[22px]" : "translate-x-0.5"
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
              className="min-h-11 flex-1 rounded-panel bg-accent text-sm font-medium text-black"
            >
              Done
            </button>
          </div>
        </div>
      </Sheet>
    </div>
  );
}
