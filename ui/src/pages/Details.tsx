import { useState } from "react";
import { useParams } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../api";
import { imageSrc } from "../api/images";
import AmbientLayer from "../components/AmbientLayer";
import Backdrop from "../components/Backdrop";
import RatingStars from "../components/RatingStars";
import { toast } from "../components/toast";
import { usePlayer } from "../hooks/usePlayer";
import ActionRow from "./details/ActionRow";
import TopBar, { useScrolledPast } from "./details/TopBar";
import { Cast, CollectionsCard, FixMatch, ListSheet, Notes, Overview } from "./details/Sections";
import Episodes from "./details/Episodes";
import TitleBlock, { MetaBlock } from "./details/TitleBlock";
import { glowFor, parseJson, type GlowMode } from "./details/palette";

export default function Details() {
  const { id } = useParams();
  const titleId = Number(id);
  const qc = useQueryClient();
  const play = usePlayer();
  const { data } = useQuery({ queryKey: ["details", titleId], queryFn: () => api.getDetails(titleId) });
  const collections = useQuery({ queryKey: ["collections"], queryFn: api.listCollections });
  const settings = useQuery({ queryKey: ["settings"], queryFn: api.getSettings });
  const [listOpen, setListOpen] = useState(false);
  const [sentinel, solid] = useScrolledPast();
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
        <TopBar title="" solid />
        <p className="gutter pt-16 text-muted">Loading…</p>
      </div>
    );
  const t = data.title;
  const genres = parseJson<string[]>(t.genres, []);
  const glowMode: GlowMode = settings.data?.poster_glow === "subtle" ? "subtle" : "off";
  const glow = glowFor(t.ambient_rgb, glowMode);

  return (
    <div className="relative min-h-full">
      {glow && <AmbientLayer backgroundImage={glow} />}
      <div className="relative">
        <TopBar title={t.title} solid={solid || !backdrop} />
        {backdrop && (
          <div className="relative">
            <Backdrop src={backdrop} className="h-[38dvh] min-h-[240px] lg:h-[46dvh]" />
            <div ref={sentinel} className="absolute top-[60%] h-px w-px" aria-hidden />
          </div>
        )}
        {/* Phone: backdrop -> centered title -> actions -> meta/overview.
            Desktop: poster aside + same column beside it. */}
        <div className={`container-page gutter relative z-10 lg:grid lg:grid-cols-[260px_minmax(0,1fr)] lg:gap-x-10 ${backdrop ? "-mt-14 lg:-mt-24" : "pt-16"}`}>
          <aside className="hidden lg:sticky lg:top-20 lg:block lg:self-start">
            {poster && (
              <div className="poster-frame w-full shadow-[0_12px_32px_-12px_rgb(0_0_0/.8)]">
                <img src={poster} alt={t.title} decoding="async" className="absolute inset-0 size-full object-cover" />
              </div>
            )}
          </aside>
          <div className="min-w-0 space-y-4 pb-24">
            <TitleBlock t={t} />
            <ActionRow data={data}
              onPlay={(fileId, progress) => void play(fileId, progress)}
              onFavorite={() => saveUser.mutate({ rating: data.rating, notes: data.notes, favorite: !data.favorite })}
              onList={() => setListOpen(true)}
              onWatched={(fileId, w) => watched.mutate({ fileId, watched: w })} />
            <MetaBlock t={t} genres={genres} />
            <Overview data={data} />
            <Episodes data={data}
              stills={settings.data?.episode_stills !== "off"}
              onPlay={(fileId, progress) => void play(fileId, progress)}
              onWatched={(fileId, w) => watched.mutate({ fileId, watched: w })}
              onSeasonWatched={(ids, w) => api.setFilesWatched(ids, w).then(invalidateDetails)} />
            <Cast data={data} />
            <div className="flex items-center gap-2">
              <span className="text-sm text-white/70">My rating</span>
              <RatingStars value={data.rating}
                onChange={(rating) => saveUser.mutate({ rating, notes: data.notes, favorite: data.favorite })} />
            </div>
            <Notes data={data}
              onSave={(notes) => saveUser.mutate(
                { rating: data.rating, notes, favorite: data.favorite },
                { onSuccess: () => toast.success("Saved") })} />
            <CollectionsCard data={data} collections={collections.data} onToggle={toggleCollection} />
            <FixMatch data={data} titleId={titleId} onFixed={invalidateDetails} />
          </div>
        </div>
        <ListSheet data={data} collections={collections.data}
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
