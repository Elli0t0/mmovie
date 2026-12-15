import { useState } from "react";
import AmbientLayer from "../components/AmbientLayer";
import { Link } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, type Collection } from "../api";
import PosterCard from "../components/PosterCard";
import SectionHeader from "../components/SectionHeader";
import Sheet from "../components/Sheet";
import { toast } from "../components/toast";

export default function Collections() {
  const qc = useQueryClient();
  const [tab, setTab] = useState<"mine" | "franchises">("mine");
  const [name, setName] = useState("");
  const [menuFor, setMenuFor] = useState<Collection | null>(null);
  const collections = useQuery({
    queryKey: ["collections"],
    queryFn: api.listCollections,
  });
  const franchises = useQuery({
    queryKey: ["franchises"],
    queryFn: api.listFranchises,
    enabled: tab === "franchises",
  });
  const titles = useQuery({
    queryKey: ["titles", "all"],
    queryFn: () => api.listTitles({ limit: 5000 }),
  });
  const invalidate = () =>
    qc.invalidateQueries({ queryKey: ["collections"] });
  const create = useMutation({
    mutationFn: () => api.createCollection(name.trim()),
    onSuccess: () => {
      setName("");
      invalidate();
    },
    onError: (e) => toast.error(String(e)),
  });

  const byId = new Map(titles.data?.map((t) => [t.id, t]));

  const move = (c: Collection, id: number, dir: -1 | 1) => {
    const ids = [...c.title_ids];
    const i = ids.indexOf(id);
    const j = i + dir;
    if (i < 0 || j < 0 || j >= ids.length) return;
    [ids[i], ids[j]] = [ids[j], ids[i]];
    api
      .reorderCollection(c.id, ids)
      .then(invalidate)
      .catch((e) => toast.error(String(e)));
  };

  return (
    <div className="relative min-h-full"><AmbientLayer kind="cool" /><div className="relative py-4">
      <div className="flex items-baseline justify-between px-4 pb-4">
        <h1 className="page-title">Collections</h1>
        <Link to="/watchlist" className="text-sm text-accent">Watchlist</Link>
      </div>
      <div className="mb-6 flex gap-2 px-4" role="tablist" aria-label="Collections">
        {(
          [
            ["mine", "My collections"],
            ["franchises", "Franchises"],
          ] as const
        ).map(([k, label]) => (
          <button
            key={k}
            role="tab"
            aria-selected={tab === k}
            onClick={() => setTab(k)}
            className={`min-h-11 rounded-full px-4 text-sm ${
              tab === k ? "bg-accent font-medium text-white" : "bg-surface text-muted"
            }`}
          >
            {label}
          </button>
        ))}
      </div>
      {tab === "franchises" ? (
        <Franchises
          data={franchises.data}
          isLoading={franchises.isLoading}
          byId={byId}
        />
      ) : (
        <>
      <form
        className="mb-6 flex gap-2 px-4"
        onSubmit={(e) => {
          e.preventDefault();
          if (name.trim()) create.mutate();
        }}
      >
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="New collection"
          aria-label="New collection name"
          className="min-h-11 min-w-0 flex-1 rounded-panel bg-surface px-3 text-sm outline-none"
        />
        <button
          type="submit"
          className="min-h-11 shrink-0 rounded-panel bg-accent px-4 text-sm font-medium text-white disabled:opacity-50"
          disabled={!name.trim() || create.isPending}
        >
          Create
        </button>
      </form>

      {collections.data?.length === 0 && (
        <p className="px-4 text-sm text-muted">
          No collections yet. Create one above, then add titles from a
          title&apos;s page.
        </p>
      )}

      {collections.data?.map((c) => (
        <section key={c.id} className="mb-8">
          <div className="flex items-start">
            <div className="min-w-0 flex-1">
              <SectionHeader title={c.name} count={c.title_ids.length} />
            </div>
            <button
              aria-label={`Options for ${c.name}`}
              className="mr-2 grid size-11 shrink-0 place-items-center rounded-panel text-lg text-muted"
              onClick={() => setMenuFor(c)}
            >
              ⋯
            </button>
          </div>
          {c.title_ids.length === 0 ? (
            <p className="px-4 text-sm text-muted">
              Empty. Add titles from their details page.
            </p>
          ) : (
            <div className="grid grid-cols-3 gap-3 px-4 sm:grid-cols-4 lg:grid-cols-6">
              {c.title_ids.map((id, i) => {
                const t = byId.get(id);
                if (!t) return null;
                return (
                  <div key={id} className="relative">
                    <PosterCard title={t} />
                    <div className="absolute right-1 top-1 flex gap-1">
                      <button
                        aria-label={`Move ${t.title} earlier`}
                        disabled={i === 0}
                        onClick={() => move(c, id, -1)}
                        className="grid size-8 place-items-center rounded-full bg-black/60 text-sm text-white disabled:opacity-30"
                      >
                        ←
                      </button>
                      <button
                        aria-label={`Move ${t.title} later`}
                        disabled={i === c.title_ids.length - 1}
                        onClick={() => move(c, id, 1)}
                        className="grid size-8 place-items-center rounded-full bg-black/60 text-sm text-white disabled:opacity-30"
                      >
                        →
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>
      ))}

        </>
      )}

      {menuFor && (
        <CollectionSheet
          collection={menuFor}
          onClose={() => setMenuFor(null)}
        />
      )}
    </div>
    </div>
  );
}

function Franchises({
  data,
  isLoading,
  byId,
}: {
  data: Awaited<ReturnType<typeof api.listFranchises>> | undefined;
  isLoading: boolean;
  byId: Map<number, import("../api").TitleCard>;
}) {
  if (isLoading)
    return <p className="px-4 text-sm text-muted">Loading…</p>;
  if (!data?.length)
    return (
      <p className="px-4 text-sm text-muted">
        No franchises yet. They appear when two or more matched movies belong
        to the same TMDB collection — run Fetch posters in Settings to fill
        this in for titles matched before this update.
      </p>
    );
  const nexts = data
    .map((f) => ({ f, t: f.next_title_id != null ? byId.get(f.next_title_id) : undefined }))
    .filter((x) => x.t);
  return (
    <>
      {nexts.length > 0 && (
        <section className="mb-8">
          <SectionHeader title="Next in the series" count={nexts.length} />
          <div className="flex gap-3 overflow-x-auto px-4 pb-1">
            {nexts.map(({ f, t }) => (
              <div key={f.franchise_id} className="w-28 shrink-0 sm:w-36">
                <PosterCard title={t!} />
                <p className="mt-1 truncate text-[11px] text-muted">{f.name}</p>
              </div>
            ))}
          </div>
        </section>
      )}
      {data.map((f) => (
        <section key={f.franchise_id} className="mb-8">
          <SectionHeader title={f.name} count={f.title_ids.length} />
          <div className="grid grid-cols-3 gap-3 px-4 sm:grid-cols-4 lg:grid-cols-6">
            {f.title_ids.map((id) => {
              const t = byId.get(id);
              return t ? <PosterCard key={id} title={t} /> : null;
            })}
          </div>
        </section>
      ))}
    </>
  );
}

function CollectionSheet({
  collection,
  onClose,
}: {
  collection: Collection;
  onClose: () => void;
}) {
  const qc = useQueryClient();
  const [rename, setRename] = useState(collection.name);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const invalidate = () => {
    qc.invalidateQueries({ queryKey: ["collections"] });
    qc.invalidateQueries({ queryKey: ["details"] });
  };
  const renameMut = useMutation({
    mutationFn: () => api.renameCollection(collection.id, rename.trim()),
    onSuccess: () => {
      invalidate();
      onClose();
    },
    onError: (e) => toast.error(String(e)),
  });
  const deleteMut = useMutation({
    mutationFn: () => api.deleteCollection(collection.id),
    onSuccess: () => {
      invalidate();
      onClose();
    },
    onError: (e) => toast.error(String(e)),
  });

  return (
    <Sheet open onClose={onClose} title={collection.name}>
      <form
        className="space-y-3"
        onSubmit={(e) => {
          e.preventDefault();
          if (rename.trim() && rename.trim() !== collection.name)
            renameMut.mutate();
        }}
      >
        <label htmlFor="collection-rename" className="block text-sm text-muted">
          Name
        </label>
        <div className="flex gap-2">
          <input
            id="collection-rename"
            value={rename}
            onChange={(e) => setRename(e.target.value)}
            className="min-h-11 min-w-0 flex-1 rounded-panel bg-surface-2 px-3 text-sm outline-none"
          />
          <button
            type="submit"
            disabled={
              !rename.trim() ||
              rename.trim() === collection.name ||
              renameMut.isPending
            }
            className="min-h-11 shrink-0 rounded-panel bg-accent px-4 text-sm font-medium text-white disabled:opacity-50"
          >
            Rename
          </button>
        </div>
      </form>
      <button
        disabled={deleteMut.isPending}
        onClick={() => {
          if (confirmDelete) deleteMut.mutate();
          else setConfirmDelete(true);
        }}
        className="mt-6 min-h-11 w-full rounded-panel bg-danger px-4 text-sm font-medium text-white disabled:opacity-50"
      >
        {confirmDelete ? "Tap again to confirm" : "Delete collection"}
      </button>
    </Sheet>
  );
}
