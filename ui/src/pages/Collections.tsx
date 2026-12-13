import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, api2, collectionsApi } from "../api";
import PosterCard from "../components/PosterCard";

export default function Collections() {
  const qc = useQueryClient();
  const [name, setName] = useState("");
  const collections = useQuery({
    queryKey: ["collections"],
    queryFn: api2.listCollections,
  });
  const titles = useQuery({
    queryKey: ["titles", "all"],
    queryFn: () => api.listTitles({ limit: 5000 }),
  });
  const create = useMutation({
    mutationFn: () => api2.createCollection(name.trim()),
    onSuccess: () => {
      setName("");
      qc.invalidateQueries();
    },
  });
  const remove = useMutation({
    mutationFn: (id: number) => api2.deleteCollection(id),
    onSuccess: () => qc.invalidateQueries(),
  });

  const byId = new Map(titles.data?.map((t) => [t.id, t]));

  return (
    <div className="p-6">
      <h1 className="mb-4 text-xl font-semibold">Collections</h1>
      <div className="mb-6 flex gap-2">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="New collection"
          className="rounded-panel bg-surface px-3 py-2 text-sm outline-none"
        />
        <button
          className="rounded-panel bg-accent px-4 py-2 text-sm text-white disabled:opacity-50"
          disabled={!name.trim()}
          onClick={() => create.mutate()}
        >
          Create
        </button>
      </div>
      {collections.data?.map((c) => (
        <section key={c.id} className="mb-8">
          <div className="mb-2 flex items-center gap-3">
            <h2 className="font-medium">{c.name}</h2>
            <button
              className="text-sm text-muted"
              onClick={() => {
                const next = window.prompt("Rename collection", c.name);
                if (next?.trim()) {
                  collectionsApi
                    .rename(c.id, next.trim())
                    .then(() => qc.invalidateQueries());
                }
              }}
            >
              Rename
            </button>
            <button
              className="text-sm text-danger"
              onClick={() => remove.mutate(c.id)}
            >
              Delete
            </button>
          </div>
          <div className="flex gap-4 overflow-x-auto pb-2">
            {c.title_ids.map((id) => {
              const t = byId.get(id);
              return t ? (
                <div key={id} className="w-36 shrink-0">
                  <PosterCard title={t} />
                  <div className="mt-1 flex gap-2">
                    <button
                      className="min-h-11 flex-1 rounded-panel bg-surface text-sm"
                      onClick={() => {
                        const ids = [...c.title_ids];
                        const i = ids.indexOf(id);
                        if (i > 0) {
                          [ids[i - 1], ids[i]] = [ids[i], ids[i - 1]];
                          collectionsApi
                            .reorder(c.id, ids)
                            .then(() => qc.invalidateQueries());
                        }
                      }}
                    >
                      ←
                    </button>
                    <button
                      className="min-h-11 flex-1 rounded-panel bg-surface text-sm"
                      onClick={() => {
                        const ids = [...c.title_ids];
                        const i = ids.indexOf(id);
                        if (i < ids.length - 1) {
                          [ids[i + 1], ids[i]] = [ids[i], ids[i + 1]];
                          collectionsApi
                            .reorder(c.id, ids)
                            .then(() => qc.invalidateQueries());
                        }
                      }}
                    >
                      →
                    </button>
                  </div>
                </div>
              ) : null;
            })}
            {c.title_ids.length === 0 && (
              <p className="text-sm text-muted">Empty. Add titles from their details page.</p>
            )}
          </div>
        </section>
      ))}
    </div>
  );
}
