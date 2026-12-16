import { useState, type ReactNode } from "react";
import { useNavigate } from "react-router-dom";
import { useQueryClient } from "@tanstack/react-query";
import { api, type Collection, type TitleDetails, type TmdbHit } from "../../api";
import { imageSrc } from "../../api/images";
import Sheet from "../../components/Sheet";
import { toast } from "../../components/toast";
import { NEUTRAL, parseJson } from "./palette";

type CastMember = { name: string; character: string | null; profile?: string | null };

function Card({ title, children, action }: { title?: string; children: ReactNode; action?: ReactNode }) {
  return (
    <div className="details-card rounded-[14px] bg-white/[.04] p-4">
      {title && (
        <div className="mb-3 flex items-center justify-between gap-2">
          <h2 className="t-eyebrow">{title}</h2>{action}
        </div>
      )}
      {children}
    </div>
  );
}

export function Overview({ data }: { data: TitleDetails }) {
  const [open, setOpen] = useState(false);
  const text = data.title.overview;
  if (!text) return null;
  const long = text.length > 280;
  return (
    <p className="t-body max-w-3xl">
      <span className={open || !long ? "" : "line-clamp-3"}>{text}</span>
      {long && (
        <button className="ml-1 min-h-11 align-baseline text-sm font-medium text-muted"
          aria-expanded={open} onClick={() => setOpen(!open)}>
          {open ? "See less" : "See more"}
        </button>
      )}
    </p>
  );
}

function CastCard({ member }: { member: CastMember }) {
  const src = imageSrc(member.profile);
  const [broken, setBroken] = useState(false);
  return (
    <div className="relative aspect-[3/4] w-[104px] shrink-0 overflow-hidden rounded-xl bg-white/[.05] sm:w-[120px]">
      {src && !broken
        ? <img src={src} alt={member.name} loading="lazy" decoding="async"
            onError={() => setBroken(true)} className="absolute inset-0 size-full object-cover" />
        : <span className="absolute inset-0 grid place-items-center text-lg font-semibold text-white/30">
            {member.name.split(" ").map((w) => w[0]).slice(0, 2).join("")}
          </span>}
      <span className="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/85 via-black/45 to-transparent px-2 pb-1.5 pt-6">
        <span className="block truncate text-[13px] font-medium leading-tight">{member.name}</span>
        {member.character && (
          <span className="block truncate text-[11px] uppercase tracking-wide text-white/65">
            {member.character}
          </span>
        )}
      </span>
    </div>
  );
}

export function Cast({ data }: { data: TitleDetails }) {
  const cast = parseJson<CastMember[]>(data.title.cast_json, []);
  if (cast.length === 0) return null;
  return (
    <section aria-label="Cast">
      <h2 className="mb-2 text-[15px] font-semibold">Cast</h2>
      <div className="row-scroll -mx-4 flex gap-2.5 overflow-x-auto px-4 pb-1 sm:-mx-8 sm:px-8 lg:mx-0 lg:px-0">
        {cast.slice(0, 15).map((c) => (
          <CastCard key={`${c.name}-${c.profile ?? ""}`} member={c} />
        ))}
      </div>
    </section>
  );
}

export function Notes({ data, onSave }: {
  data: TitleDetails; onSave: (notes: string) => void;
}) {
  const [notes, setNotes] = useState<string | null>(null);
  return (
    <Card>
      <label className="t-eyebrow mb-2 block" htmlFor="notes">Notes</label>
      <textarea id="notes" value={notes ?? data.notes ?? ""} onChange={(e) => setNotes(e.target.value)}
        onBlur={() => { if (notes !== null && notes !== (data.notes ?? "")) onSave(notes); }}
        className="w-full rounded-panel bg-white/[.06] p-3 text-sm outline-none" rows={3} />
    </Card>
  );
}

export function CollectionsCard({ data, collections, onToggle }: {
  data: TitleDetails; collections: Collection[] | undefined;
  onToggle: (collectionId: number, on: boolean) => void;
}) {
  const accentBtn = { backgroundColor: "var(--color-accent)", color: "#171106" };
  const chipStyle = { backgroundColor: NEUTRAL.chip };
  return (
    <Card title="Collections">
      <div className="flex flex-wrap gap-2">
        {collections?.map((c) => {
          const on = data.collection_ids.includes(c.id);
          return (
            <button key={c.id} aria-pressed={on} onClick={() => onToggle(c.id, !on)}
              className="min-h-11 rounded-full px-4 text-sm" style={on ? accentBtn : chipStyle}>
              {on ? "✓ " : "+ "}{c.name}
            </button>
          );
        })}
        {collections?.length === 0 && <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>}
      </div>
    </Card>
  );
}

export function FixMatch({ data, titleId, onFixed }: {
  data: TitleDetails; titleId: number; onFixed: () => void;
}) {
  const t = data.title;
  const nav = useNavigate();
  const qc = useQueryClient();
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<TmdbHit[]>([]);
  const [openSel, setOpenSel] = useState<boolean | null>(null);
  const show = openSel ?? (t.match_status === "pending" || t.match_status === "not_found");
  const accentBtn = { backgroundColor: "var(--color-accent)", color: "#171106" };
  const chipStyle = { backgroundColor: NEUTRAL.chip };
  return (
    <Card>
      <button className="min-h-11 text-sm text-white/70" aria-expanded={show} onClick={() => setOpenSel(!show)}>
        {show ? "▾" : "▸"} Wrong match? / Change match
      </button>
      {show && (
        <div className="mt-2">
          <div className="flex gap-2">
            <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t.title}
              aria-label="Search TMDB" className="min-h-11 min-w-0 flex-1 rounded-panel px-3 text-sm outline-none" style={chipStyle} />
            <button className="min-h-11 shrink-0 rounded-panel px-4 text-sm font-semibold" style={accentBtn}
              onClick={() => api.searchTmdb(t.kind, query || t.title).then(setHits, (e) => toast.error(`Search failed: ${e}`))}>
              Search TMDB
            </button>
          </div>
          <button className="mt-2 min-h-11 rounded-panel px-4 text-sm" style={chipStyle}
            onClick={() => api.retryMatch(titleId).then(
              () => toast.info("Retrying auto-match…"),
              (e) => toast.error(`Retry failed: ${e}`))}>
            Retry auto-match
          </button>
          <button className="ml-2 mt-2 min-h-11 rounded-panel px-4 text-sm" style={chipStyle}
            onClick={() => api.setTitleHidden(titleId, true).then(
              () => {
                qc.invalidateQueries({ queryKey: ["titles"] });
                qc.invalidateQueries({ queryKey: ["home"] });
                qc.invalidateQueries({ queryKey: ["details"] });
                qc.invalidateQueries({ queryKey: ["hidden"] });
                toast.success("Hidden — restore in Settings → Data");
                nav(-1);
              },
              (e) => toast.error(`Hide failed: ${e}`))}>
            This isn&apos;t a movie/series — hide it
          </button>
          {hits.map((h) => (
            <button key={h.id} className="mt-2 block w-full rounded-panel px-3 py-2 text-left text-sm" style={chipStyle}
              onClick={() => api.fixMatch(titleId, h.id).then(
                () => { setHits([]); onFixed(); },
                (e) => toast.error(`Fix match failed: ${e}`))}>
              <span className="font-medium">{h.title} ({h.year ?? "?"})</span>
              {h.overview && <span className="mt-0.5 line-clamp-1 block text-xs text-muted">{h.overview}</span>}
            </button>
          ))}
        </div>
      )}
    </Card>
  );
}

export function ListSheet({ data, collections, open, onClose, onWatchlist, onToggle }: {
  data: TitleDetails; collections: Collection[] | undefined;
  open: boolean; onClose: () => void;
  onWatchlist: () => void; onToggle: (collectionId: number, on: boolean) => void;
}) {
  const accentBtn = { backgroundColor: "var(--color-accent)", color: "#171106" };
  const chipStyle = { backgroundColor: NEUTRAL.chip };
  return (
    <Sheet open={open} onClose={onClose} title="Add to list">
      <div className="flex flex-wrap gap-2">
        <button aria-pressed={data.watchlist} onClick={onWatchlist}
          className={`min-h-11 rounded-full px-4 text-sm ${data.watchlist ? "bg-accent font-medium text-black" : "bg-surface text-muted"}`}>
          {data.watchlist ? "✓ " : "+ "}Watchlist
        </button>
        {collections?.map((c) => {
          const on = data.collection_ids.includes(c.id);
          return (
            <button key={c.id} aria-pressed={on} onClick={() => onToggle(c.id, !on)}
              className="min-h-11 rounded-full px-4 text-sm" style={on ? accentBtn : chipStyle}>
              {on ? "✓ " : "+ "}{c.name}
            </button>
          );
        })}
        {collections?.length === 0 && <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>}
      </div>
    </Sheet>
  );
}
