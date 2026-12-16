import type { TitleDetails } from "../../api";
import { CheckIcon, HeartIcon, PlayIcon } from "../../components/icons";
import RatingStars from "../../components/RatingStars";
import { pad } from "./palette";

type Props = {
  data: TitleDetails;
  onPlay: (fileId: number, progress: number) => void;
  onFavorite: () => void; onList: () => void;
  onWatched: (fileId: number, watched: boolean) => void;
  onRating: (rating: number | null) => void;
};
/** B4: [Play flex-1] [♥] [✓ watched] on one row, Watchlist ghost row below,
 * rating stars on their own line. Solid gold Play on every title. */
export default function ActionRow({ data, onPlay, onFavorite, onList, onWatched, onRating }: Props) {
  const isSeries = data.title.kind === "series";
  const nextUp = data.episodes.find((e) => e.file_id != null && !e.is_watched);
  const primaryEp = nextUp ?? data.episodes.find((e) => e.file_id != null);
  const iconBtn = "grid size-11 shrink-0 place-items-center rounded-full bg-white/[.06]";
  return (
    <div>
      <div className="flex items-center gap-2">
        {isSeries
          ? primaryEp?.file_id != null && (
              <button className="btn-primary min-w-0 flex-1 whitespace-nowrap sm:flex-none sm:min-w-[170px]"
                onClick={() => onPlay(primaryEp.file_id!, primaryEp.progress_seconds)}>
                <PlayIcon className="size-5" />
                {nextUp ? `${nextUp.progress_seconds > 30 ? "Resume" : "Play"} S${pad(nextUp.season)}E${pad(nextUp.episode)}` : "Watch again"}
              </button>
            )
          : data.file_id != null && (
              <button className="btn-primary min-w-0 flex-1 whitespace-nowrap sm:flex-none sm:min-w-[170px]"
                onClick={() => onPlay(data.file_id!, data.progress_seconds)}>
                <PlayIcon className="size-5" />
                {data.progress_seconds > 30 && !data.is_watched ? "Resume" : "Play"}
              </button>
            )}
        <button aria-label={data.favorite ? "Remove from favorites" : "Add to favorites"} aria-pressed={data.favorite}
          className={`${iconBtn} ${data.favorite ? "text-danger" : "text-white/80"}`} onClick={onFavorite}>
          <HeartIcon className="size-6" />
        </button>
        {!isSeries && data.file_id != null && (
          <button aria-label={data.is_watched ? "Mark unwatched" : "Mark watched"} aria-pressed={data.is_watched}
            className={`${iconBtn} ${data.is_watched ? "text-success" : "text-white/80"}`}
            onClick={() => onWatched(data.file_id!, !data.is_watched)}>
            <CheckIcon className="size-6" />
          </button>
        )}
      </div>
      <div className="mt-2 flex">
        <button className="btn-ghost whitespace-nowrap" aria-pressed={data.watchlist} onClick={onList}>
          {data.watchlist ? "✓ Watchlist" : "+ Watchlist"}
        </button>
      </div>
      <div className="mt-3 flex items-center gap-2">
        <span className="text-sm text-white/70">My rating</span>
        <RatingStars value={data.rating} onChange={onRating} />
      </div>
    </div>
  );
}
