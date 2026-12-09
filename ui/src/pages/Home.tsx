import { useQuery } from "@tanstack/react-query";
import { api } from "../api";
import PosterCard from "../components/PosterCard";

export default function Home() {
  const { data, isLoading } = useQuery({
    queryKey: ["titles", "recent"],
    queryFn: () => api.listTitles({ sort: "added", limit: 30 }),
  });
  return (
    <div className="p-6">
      <h1 className="mb-4 text-xl font-semibold">Recently Added</h1>
      {isLoading && <p className="text-muted">Loading…</p>}
      {data && data.length === 0 && (
        <p className="text-muted">
          Nothing here yet. Add a library folder in Settings and scan it.
        </p>
      )}
      <div className="flex gap-4 overflow-x-auto pb-2">
        {data?.map((t) => (
          <div key={t.id} className="w-36 shrink-0">
            <PosterCard title={t} />
          </div>
        ))}
      </div>
    </div>
  );
}
