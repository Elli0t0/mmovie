import { useState, type ReactNode } from "react";
import { useNavigate } from "react-router-dom";
import { useQueryClient } from "@tanstack/react-query";
import { api, type Collection, type TitleDetails, type TmdbHit } from "../../api";
import { imageSrc } from "../../api/images";
import { CheckIcon, PlayIcon } from "../../components/icons";
import Sheet from "../../components/Sheet";
import { toast } from "../../components/toast";
import { parseJson, type Palette } from "./palette";

type CastMember = { name: string; character: string | null; profile?: string | null };

function Card({ pal, title, children, action }: { pal: Palette; title?: string; children: ReactNode; action?: ReactNode }) {
  return (
    <div className="details-card rounded-panel border p-4" style={{ backgroundColor: pal.card, borderColor: pal.border }}>
      {title && (
        <div className="mb-3 flex items-center justify-between gap-2">
          <h2 className="t-h2 flex items-center gap-2">
            <span className="h-3.5 w-1 rounded" style={{ backgroundColor: pal.accent }} />{title}
          </h2>{action}
        </div>
      )}
      {children}
    </div>
  );
}

export function Overview({ data, pal }: { data: TitleDetails; pal: Palette }) {
  const [open, setOpen] = useState(false);
  const text = data.title.overview;
  if (!text) return null;
  return (
    <Card pal={pal}>
      <p className={`t-body ${open ? "" : "line-clamp-4"}`}>{text}</p>
      {text.length > 280 && (
        <button className="mt-1 min-h-11 text-sm font-medium" style={{ color: pal.soft }} onClick={() => setOpen(!open)}>
          {open ? "Less" : "More"}
        </button>
      )}
    </Card>
  );
}

function CastAvatar({ member, pal }: { member: CastMember; pal: Palette }) {
  const src = imageSrc(member.profile);
  const [broken, setBroken] = useState(false);
  if (src && !broken)
    return <img src={src} alt={member.name} loading="lazy" decoding="async" onError={() => setBroken(true)}
      className="mx-auto size-14 rounded-full object-cover" />;
  return (
    <div className="mx-auto grid size-14 place-items-center rounded-full text-sm font-semibold"
      style={{ backgroundColor: pal.chip, color: pal.soft }}>
      {member.name.split(" ").map((w) => w[0]).slice(0, 2).join("")}
    </div>
  );
}

export function Cast({ data, pal }: { data: TitleDetails; pal: Palette }) {
  const cast = parseJson<CastMember[]>(data.title.cast_json, []);
  if (cast.length === 0) return null;
  return (
    <Card pal={pal} title="Cast">
      <div className="row-scroll flex gap-3 overflow-x-auto pb-1">
        {cast.slice(0, 15).map((c) => (
          <div key={`${c.name}-${c.profile ?? ""}`} className="w-20 shrink-0 text-center">
            <CastAvatar member={c} pal={pal} />
            <p className="mt-1 line-clamp-2 text-xs leading-tight">{c.name}</p>
            {c.character && <p className="line-clamp-1 text-[11px] text-muted">{c.character}</p>}
          </div>
        ))}
      </div>
    </Card>
  );
}

export function Episodes({ data, pal, onPlay, onWatched, onSeasonWatched }: {
  data: TitleDetails; pal: Palette;
  onPlay: (fileId: number, progress: number) => void;
  onWatched: (fileId: number, watched: boolean) => void;
  onSeasonWatched: (fileIds: number[]) => void;
}) {
  const seasons = [...new Set(data.episodes.map((e) => e.season))];
  const nextUp = data.episodes.find((e) => e.file_id != null && !e.is_watched);
  const [seasonSel, setSeasonSel] = useState<number | null>(null);
  const season = seasonSel ?? nextUp?.season ?? seasons[0];
  if (data.episodes.length === 0) return null;
  const accentBtn = { backgroundImage: `linear-gradient(135deg, ${pal.accent}, ${pal.chip})`, color: pal.accentText };
  const chipStyle = { backgroundColor: pal.chip, borderColor: pal.border };
  return (
    <div className="max-w-3xl">
    <Card pal={pal} title="Episodes" action={
      <button className="min-h-11 px-2 text-sm font-medium" style={{ color: pal.soft }}
        onClick={() => {
          const ids = data.episodes.filter((e) => e.season === season && e.file_id != null).map((e) => e.file_id!);
          if (ids.length) onSeasonWatched(ids);
        }}>Mark season watched</button>
    }>
      {seasons.length > 1 && (
        <div className="mb-2 flex gap-2 overflow-x-auto pb-1">
          {seasons.map((s) => (
            <button key={s} onClick={() => setSeasonSel(s)}
              className="min-h-11 shrink-0 rounded-full border px-4 text-sm"
              style={season === s ? accentBtn : chipStyle}>
              {s === 0 ? "Specials" : `Season ${s}`}
            </button>
          ))}
        </div>
      )}
      <ul>
        {data.episodes.filter((e) => e.season === season).map((e) => (
          <li key={e.id} className="flex items-center gap-1 border-b" style={{ borderColor: pal.border }}>
            <button disabled={e.file_id == null} onClick={() => onPlay(e.file_id!, e.progress_seconds)}
              className="flex min-h-14 min-w-0 flex-1 items-center gap-3 text-left disabled:opacity-40">
              <span className="w-7 shrink-0 text-center text-sm text-muted">{e.episode}</span>
              <span className="min-w-0 flex-1">
                <span className="block truncate text-sm">{e.name ?? `Episode ${e.episode}`}</span>
                <span className="block text-xs text-muted">
                  {[e.runtime_min && `${e.runtime_min} min`, e.file_id == null && "no file"].filter(Boolean).join(" · ")}
                </span>
                {e.progress_seconds > 30 && !e.is_watched && e.duration_seconds > 0 && (
                  <span className="mt-1 block h-0.5 rounded bg-surface-2">
                    <span className="block h-full rounded"
                      style={{ width: `${Math.min(100, (e.progress_seconds / e.duration_seconds) * 100)}%`, backgroundColor: pal.accent }} />
                  </span>
                )}
              </span>
              <PlayIcon className="size-5 shrink-0" />
            </button>
            {e.file_id != null && (
              <button aria-label={e.is_watched ? "Mark unwatched" : "Mark watched"} aria-pressed={e.is_watched}
                onClick={() => onWatched(e.file_id!, !e.is_watched)}
                className="grid size-11 shrink-0 place-items-center">
                <CheckIcon className={`size-5 ${e.is_watched ? "text-success" : "text-muted"}`} />
              </button>
            )}
          </li>
        ))}
      </ul>
    </Card>
    </div>
  );
}

export function Notes({ data, pal, onSave }: {
  data: TitleDetails; pal: Palette; onSave: (notes: string) => void;
}) {
  const [notes, setNotes] = useState<string | null>(null);
  return (
    <Card pal={pal}>
      <label className="t-h2 mb-2 flex items-center gap-2" htmlFor="notes">
        <span className="h-3.5 w-1 rounded" style={{ backgroundColor: pal.accent }} />Notes
      </label>
      <textarea id="notes" value={notes ?? data.notes ?? ""} onChange={(e) => setNotes(e.target.value)}
        onBlur={() => { if (notes !== null && notes !== (data.notes ?? "")) onSave(notes); }}
        className="w-full rounded-panel border p-3 text-sm outline-none"
        style={{ backgroundColor: pal.chip, borderColor: pal.border }} rows={3} />
    </Card>
  );
}

export function CollectionsCard({ data, pal, collections, onToggle }: {
  data: TitleDetails; pal: Palette; collections: Collection[] | undefined;
  onToggle: (collectionId: number, on: boolean) => void;
}) {
  const accentBtn = { backgroundImage: `linear-gradient(135deg, ${pal.accent}, ${pal.chip})`, color: pal.accentText };
  const chipStyle = { backgroundColor: pal.chip, borderColor: pal.border };
  return (
    <Card pal={pal} title="Collections">
      <div className="flex flex-wrap gap-2">
        {collections?.map((c) => {
          const on = data.collection_ids.includes(c.id);
          return (
            <button key={c.id} aria-pressed={on} onClick={() => onToggle(c.id, !on)}
              className="min-h-11 rounded-full border px-4 text-sm" style={on ? accentBtn : chipStyle}>
              {on ? "✓ " : "+ "}{c.name}
            </button>
          );
        })}
        {collections?.length === 0 && <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>}
      </div>
    </Card>
  );
}

export function FixMatch({ data, pal, titleId, onFixed }: {
  data: TitleDetails; pal: Palette; titleId: number; onFixed: () => void;
}) {
  const t = data.title;
  const nav = useNavigate();
  const qc = useQueryClient();
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<TmdbHit[]>([]);
  const [openSel, setOpenSel] = useState<boolean | null>(null);
  const show = openSel ?? (t.match_status === "pending" || t.match_status === "not_found");
  const accentBtn = { backgroundImage: `linear-gradient(135deg, ${pal.accent}, ${pal.chip})`, color: pal.accentText };
  const chipStyle = { backgroundColor: pal.chip, borderColor: pal.border };
  return (
    <Card pal={pal}>
      <button className="min-h-11 text-sm text-white/70" aria-expanded={show} onClick={() => setOpenSel(!show)}>
        {show ? "▾" : "▸"} Wrong match? / Change match
      </button>
      {show && (
        <div className="mt-2">
          <div className="flex gap-2">
            <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder={t.title}
              aria-label="Search TMDB" className="min-h-11 min-w-0 flex-1 rounded-panel border px-3 text-sm outline-none" style={chipStyle} />
            <button className="min-h-11 shrink-0 rounded-panel px-4 text-sm font-semibold" style={accentBtn}
              onClick={() => api.searchTmdb(t.kind, query || t.title).then(setHits, (e) => toast.error(`Search failed: ${e}`))}>
              Search TMDB
            </button>
          </div>
          <button className="mt-2 min-h-11 rounded-panel border px-4 text-sm" style={chipStyle}
            onClick={() => api.retryMatch(titleId).then(
              () => toast.info("Retrying auto-match…"),
              (e) => toast.error(`Retry failed: ${e}`))}>
            Retry auto-match
          </button>
          <button className="ml-2 mt-2 min-h-11 rounded-panel border px-4 text-sm" style={chipStyle}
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
            <button key={h.id} className="mt-2 block w-full rounded-panel border px-3 py-2 text-left text-sm" style={chipStyle}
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

export function ListSheet({ data, pal, collections, open, onClose, onWatchlist, onToggle }: {
  data: TitleDetails; pal: Palette; collections: Collection[] | undefined;
  open: boolean; onClose: () => void;
  onWatchlist: () => void; onToggle: (collectionId: number, on: boolean) => void;
}) {
  const accentBtn = { backgroundImage: `linear-gradient(135deg, ${pal.accent}, ${pal.chip})`, color: pal.accentText };
  const chipStyle = { backgroundColor: pal.chip, borderColor: pal.border };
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
              className="min-h-11 rounded-full border px-4 text-sm" style={on ? accentBtn : chipStyle}>
              {on ? "✓ " : "+ "}{c.name}
            </button>
          );
        })}
        {collections?.length === 0 && <p className="text-sm text-muted">No collections yet — create one in the Collections tab.</p>}
      </div>
    </Sheet>
  );
}
