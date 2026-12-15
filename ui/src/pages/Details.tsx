import { useState } from "react";
import { useParams } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { imageSrc } from "../api/images";
import AmbientLayer from "../components/AmbientLayer";
import ScoreRing from "../components/ScoreRing";
import { toast } from "../components/toast";
import { usePlayer } from "../hooks/usePlayer";
import ActionRow from "./details/ActionRow";
import BackButton from "./details/BackButton";
import { Cast, CollectionsCard, Episodes, FixMatch, ListSheet, Notes, Overview } from "./details/Sections";
import TitleBlock from "./details/TitleBlock";
import { ambientPalette, parseJson } from "./details/palette";

export default function Details() {
  const { id } = useParams();
  const titleId = Number(id);
  const qc = useQueryClient();
  const play = usePlayer();
  const { data } = useQuery({ queryKey: ["details", titleId], queryFn: () => api.getDetails(titleId) });
  const collections = useQuery({ queryKey: ["collections"], queryFn: api.listCollections });
  const [listOpen, setListOpen] = useState(false);
  const backdrop = imageSrc(data?.title.backdrop_path);
  const poster = imageSrc(data?.title.poster_path);

  const invalidateDetails = () => {
    qc.invalidateQueries({ queryKey: ["details", titleId] });
    qc.invalidateQueries({ queryKey: ["titles"] });
    qc.invalidateQueries({ queryKey: ["home"] });
    qc.invalidateQueries({ queryKey: ["continue"] });
  };
  const saveUser = useMutation({
    mutationFn: (v: { rating: number | null; notes: string | null; favorite: boolean }) =>
      api.setUserData(titleId, v.rating, v.notes, v.favorite),
    onSuccess: invalidateDetails,
  });
  const watched = useMutation({
    mutationFn: (v: { fileId: number; watched: boolean }) => api.setFileWatched(v.fileId, v.watched),
    onSuccess: invalidateDetails,
  });
  const toggleCollection = (collectionId: number, on: boolean) =>
    api.setCollectionItem(collectionId, titleId, on).then(() => {
      qc.invalidateQueries({ queryKey: ["details", titleId] });
      qc.invalidateQueries({ queryKey: ["collections"] });
    });

  if (!data)
    return (
      <div className="relative min-h-full">
        <BackButton />
        <p className="gutter pt-16 text-muted">Loading…</p>
      </div>
    );
  const t = data.title;
  const genres = parseJson<string[]>(t.genres, []);
  const pal = ambientPalette(t.ambient_rgb);

  return (
    <div className="relative min-h-full">
      <AmbientLayer backgroundImage={pal.page} />
      <div className="relative">
        <BackButton />
        {backdrop && (
          <div className="relative h-[38dvh] min-h-[240px] overflow-hidden bg-surface lg:h-[46dvh]">
            <img src={backdrop} alt="" decoding="async" className="absolute inset-0 h-full w-full object-cover object-[center_20%]" />
            <div className="absolute inset-0" style={{ backgroundImage: pal.heroFade }} />
            {t.tmdb_rating != null && (
              <div className="absolute right-4 top-3 rounded-full bg-black/50 p-1">
                <ScoreRing value={t.tmdb_rating} />
              </div>
            )}
          </div>
        )}
        <div className={`container-page gutter grid gap-6 lg:grid-cols-[260px_minmax(0,1fr)] lg:gap-10 ${backdrop ? "" : "pt-16"}`}>
          <aside className={`${backdrop ? "-mt-24" : ""} lg:sticky lg:top-6 lg:self-start`}>
            {poster && (
              <div className="poster-frame w-28 sm:w-40 lg:w-full" style={{ boxShadow: `0 18px 44px -10px ${pal.glow}` }}>
                <img src={poster} alt={t.title} decoding="async" className="absolute inset-0 size-full object-cover" />
              </div>
            )}
          </aside>
          <div className="min-w-0 space-y-6 pb-16">
            <TitleBlock t={t} genres={genres} pal={pal} />
            <ActionRow data={data} pal={pal}
              onPlay={(fileId, progress) => void play(fileId, progress)}
              onFavorite={() => saveUser.mutate({ rating: data.rating, notes: data.notes, favorite: !data.favorite })}
              onList={() => setListOpen(true)}
              onWatched={(fileId, w) => watched.mutate({ fileId, watched: w })}
              onRating={(rating) => saveUser.mutate({ rating, notes: data.notes, favorite: data.favorite })} />
            <Overview data={data} pal={pal} />
            <Cast data={data} pal={pal} />
            <Episodes data={data} pal={pal}
              onPlay={(fileId, progress) => void play(fileId, progress)}
              onWatched={(fileId, w) => watched.mutate({ fileId, watched: w })}
              onSeasonWatched={(ids) => api.setFilesWatched(ids, true).then(invalidateDetails)} />
            <Notes data={data} pal={pal}
              onSave={(notes) => saveUser.mutate(
                { rating: data.rating, notes, favorite: data.favorite },
                { onSuccess: () => toast.success("Saved") })} />
            <CollectionsCard data={data} pal={pal} collections={collections.data} onToggle={toggleCollection} />
            <FixMatch data={data} pal={pal} titleId={titleId} onFixed={invalidateDetails} />
          </div>
        </div>
        <ListSheet data={data} pal={pal} collections={collections.data}
          open={listOpen} onClose={() => setListOpen(false)}
          onWatchlist={() => api.setWatchlist(titleId, !data.watchlist).then(() => {
            invalidateDetails();
            qc.invalidateQueries({ queryKey: ["watchlist"] });
          })}
          onToggle={toggleCollection} />
      </div>
    </div>
  );
}
