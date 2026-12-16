import type { TitleDetails } from "../../api";
import { CheckIcon, HeartIcon, PlayIcon } from "../../components/icons";
import RatingStars from "../../components/RatingStars";
import { findNextUp, findPrimary, pad } from "./palette";

const BookmarkIcon = ({ filled, className }: { filled?: boolean; className?: string }) => (
  <svg viewBox="0 0 24 24" className={className} fill={filled ? "currentColor" : "none"}
    stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round" aria-hidden="true">
    <path d="M6 4h12v17l-6-4-6 4z" />
  </svg>
);

type Props = {
  data: TitleDetails;
  onPlay: (fileId: number, progress: number) => void;
  onFavorite: () => void; onList: () => void;
  onWatched: (fileId: number, watched: boolean) => void;
  onRating: (rating: number | null) => void;
};
/** [Play flex-1] [bookmark] [♥] [✓ watched] on one row, rating stars
 * on their own line. Solid gold Play on every title. */
export default function ActionRow({ data, onPlay, onFavorite, onList, onWatched, onRating }: Props) {
  const isSeries = data.title.kind === "series";
  const nextUp = findNextUp(data.episodes);
  const primaryEp = findPrimary(data.episodes);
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
        <button aria-label={data.watchlist ? "Remove from watchlist" : "Add to watchlist"}
          aria-pressed={data.watchlist}
          className={`${iconBtn} ${data.watchlist ? "text-accent" : "text-white/80"}`}
          onClick={onList}>
          <BookmarkIcon filled={data.watchlist} className="size-6" />
        </button>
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
      <div className="mt-3 flex items-center gap-2">
        <span className="text-sm text-white/70">My rating</span>
        <RatingStars value={data.rating} onChange={onRating} />
      </div>
    </div>
  );
}
