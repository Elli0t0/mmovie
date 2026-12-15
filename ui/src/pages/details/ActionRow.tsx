import type { TitleDetails } from "../../api";
import { HeartIcon, PlayIcon } from "../../components/icons";
import RatingStars from "../../components/RatingStars";
import { pad, type Palette } from "./palette";

type Props = {
  data: TitleDetails; pal: Palette;
  onPlay: (fileId: number, progress: number) => void;
  onFavorite: () => void; onList: () => void;
  onWatched: (fileId: number, watched: boolean) => void;
  onRating: (rating: number | null) => void;
};
/** Wraps, never overflows at 360px (V4). */
export default function ActionRow({ data, pal, onPlay, onFavorite, onList, onWatched, onRating }: Props) {
  const isSeries = data.title.kind === "series";
  const nextUp = data.episodes.find((e) => e.file_id != null && !e.is_watched);
  const primaryEp = nextUp ?? data.episodes.find((e) => e.file_id != null);
  const accentBtn = { backgroundImage: `linear-gradient(135deg, ${pal.accent}, ${pal.chip})`, color: pal.accentText };
  const chipStyle = { backgroundColor: pal.chip, borderColor: pal.border };
  const cardStyle = { backgroundColor: pal.card, borderColor: pal.border };
  return (
    <div>
      <div className="flex flex-wrap items-center gap-2">
        {isSeries
          ? primaryEp?.file_id != null && (
              <button className="btn-primary min-w-[150px] flex-1 whitespace-nowrap sm:flex-none" style={accentBtn}
                onClick={() => onPlay(primaryEp.file_id!, primaryEp.progress_seconds)}>
                <PlayIcon className="size-5" />
                {nextUp ? `${nextUp.progress_seconds > 30 ? "Resume" : "Play"} S${pad(nextUp.season)}E${pad(nextUp.episode)}` : "Watch again"}
              </button>
            )
          : data.file_id != null && (
              <button className="btn-primary min-w-[150px] flex-1 whitespace-nowrap sm:flex-none" style={accentBtn}
                onClick={() => onPlay(data.file_id!, data.progress_seconds)}>
                <PlayIcon className="size-5" />
                {data.progress_seconds > 30 && !data.is_watched ? "Resume" : "Play"}
              </button>
            )}
        <button aria-label={data.favorite ? "Remove from favorites" : "Add to favorites"} aria-pressed={data.favorite}
          className={`grid size-11 shrink-0 place-items-center rounded-full border ${data.favorite ? "text-danger" : "text-white/80"}`}
          style={cardStyle} onClick={onFavorite}>
          <HeartIcon className="size-6" />
        </button>
        <button className="btn-ghost whitespace-nowrap" style={data.watchlist ? accentBtn : chipStyle} onClick={onList}>
          {data.watchlist ? "✓ Watchlist" : "+ Watchlist"}
        </button>
        {!isSeries && data.file_id != null && (
          <button className="btn-ghost whitespace-nowrap" style={cardStyle}
            onClick={() => onWatched(data.file_id!, !data.is_watched)}>
            {data.is_watched ? "✓ Watched" : "Mark watched"}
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
