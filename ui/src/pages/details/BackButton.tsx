import { useNavigate } from "react-router-dom";
import { ChevronLeftIcon } from "../../components/icons";
/** Sticky inside the scroll container; never overlaps the sidebar (V1). */
export default function BackButton() {
  const nav = useNavigate();
  return (
    <div className="pointer-events-none sticky top-0 z-30 h-0">
      <button aria-label="Back" onClick={() => nav(-1)}
        className="pointer-events-auto absolute left-3 top-3 grid size-10 place-items-center rounded-full bg-black/60 text-white">
        <ChevronLeftIcon className="size-5" />
      </button>
    </div>
  );
}
