import { useRef, useState, type ChangeEvent } from "react";
import AmbientLayer from "../components/AmbientLayer";
import { Link } from "react-router-dom";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { api, type ImportedEntry } from "../api";
import PosterCard from "../components/PosterCard";
import SectionHeader from "../components/SectionHeader";
import EmptyState from "../components/EmptyState";
import { toast } from "../components/toast";

function ImportedCard({ e, onRemove }: { e: ImportedEntry; onRemove: (id: number) => void }) {
  const inner = (
    <>
      <div className="flex aspect-[2/3] items-center justify-center rounded-[6px] bg-surface p-2 text-center">
        <span className="line-clamp-4 text-xs font-medium text-muted">{e.name}</span>
      </div>
      <div className="mt-1.5 line-clamp-2 min-h-8 text-[12px] font-medium leading-tight">{e.name}</div>
      <div className="flex items-center justify-between text-[11px] text-muted">
        <span>{e.year ?? ""}</span>
        {e.title_id != null && <span className="text-gold">In library</span>}
      </div>
    </>
  );
  return (
    <div className="relative rounded-card border border-border bg-surface/40 p-1.5">
      {e.title_id != null ? (
        <Link to={`/title/${e.title_id}`} className="block">{inner}</Link>
      ) : (
        inner
      )}
      <button
        aria-label={`Remove ${e.name} from imported list`}
        onClick={() => onRemove(e.id)}
        className="absolute right-1 top-1 grid size-8 place-items-center rounded-full bg-black/55 text-sm text-white"
      >
        ×
      </button>
    </div>
  );
}

export default function Watchlist() {
  const qc = useQueryClient();
  const fileRef = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState(false);
  const watchlist = useQuery({ queryKey: ["watchlist"], queryFn: api.listWatchlist });
  const imported = useQuery({ queryKey: ["imported"], queryFn: api.listImported });
  const owned = (imported.data ?? []).filter((e) => e.title_id != null);
  const missing = (imported.data ?? []).filter((e) => e.title_id == null);
  const empty =
    !watchlist.isLoading && !imported.isLoading &&
    (watchlist.data?.length ?? 0) === 0 && (imported.data?.length ?? 0) === 0;

  const onFile = async (ev: ChangeEvent<HTMLInputElement>) => {
    const file = ev.target.files?.[0];
    ev.target.value = "";
    if (!file) return;
    setBusy(true);
    try {
      const s = await api.importLetterboxd(await file.text());
      qc.invalidateQueries({ queryKey: ["imported"] });
      toast.success(
        `Imported ${s.imported} · ${s.owned} in library · ${s.not_in_library} not in library`,
      );
    } catch (e) {
      toast.error(`Import failed: ${e}`);
    } finally {
      setBusy(false);
    }
  };

  const remove = (id: number) =>
    api.deleteImported(id)
      .then(() => qc.invalidateQueries({ queryKey: ["imported"] }))
      .catch((e) => toast.error(String(e)));

  return (
    <div className="relative min-h-full"><AmbientLayer kind="cool" /><div className="container-page relative pb-6 pt-4">
      <div className="gutter mb-4 flex items-baseline justify-between">
        <h1 className="page-title">Watchlist</h1>
        <Link to="/collections" className="text-sm text-accent">Collections</Link>
      </div>
      <div className="gutter mb-6">
        <button
          onClick={() => fileRef.current?.click()}
          disabled={busy}
          className="min-h-11 rounded-full border border-border px-4 text-sm disabled:opacity-50"
        >
          {busy ? "Importing…" : "Import Letterboxd CSV"}
        </button>
        <input
          ref={fileRef}
          type="file"
          accept=".csv,text/csv"
          className="hidden"
          onChange={onFile}
          aria-label="Letterboxd CSV file"
        />
        <p className="mt-2 text-xs text-muted">
          Letterboxd → Settings → Import &amp; Export → Export your data, then pick
          watchlist.csv from the zip.
        </p>
      </div>
      {empty && (
<EmptyState title="Nothing here yet" body="Tap + Watchlist on a title, or import your Letterboxd watchlist." />
      )}
      {(watchlist.data?.length ?? 0) > 0 && (
        <section className="mb-6">
          <SectionHeader title="In your library" count={watchlist.data!.length} />
          <div className="gutter grid grid-cols-3 gap-3 sm:grid-cols-4 lg:grid-cols-6">
            {watchlist.data!.map((t) => <PosterCard key={t.id} title={t} />)}
          </div>
        </section>
      )}
      {missing.length > 0 && (
        <section className="mb-6">
          <SectionHeader title="Not in library" count={missing.length} />
          <div className="gutter grid grid-cols-3 gap-3 sm:grid-cols-4 lg:grid-cols-6">
            {missing.map((e) => <ImportedCard key={e.id} e={e} onRemove={remove} />)}
          </div>
        </section>
      )}
      {owned.length > 0 && (
        <section className="mb-6">
          <SectionHeader title="From Letterboxd · owned" count={owned.length} />
          <div className="gutter grid grid-cols-3 gap-3 sm:grid-cols-4 lg:grid-cols-6">
            {owned.map((e) => <ImportedCard key={e.id} e={e} onRemove={remove} />)}
          </div>
        </section>
      )}
    </div>
    </div>
  );
}
