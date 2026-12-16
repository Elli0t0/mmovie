import { useCallback, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";
import { ChevronLeftIcon } from "../../components/icons";

/** True once the sentinel (inside the hero) has scrolled out of view.
 * Callback ref: the sentinel only mounts after details load, so a
 * plain ref effect would run before it exists and never observe it. */
export function useScrolledPast() {
  const [past, setPast] = useState(false);
  const io = useRef<IntersectionObserver | null>(null);
  const sentinel = useCallback((el: HTMLElement | null) => {
    io.current?.disconnect();
    io.current = null;
    if (!el) { setPast(false); return; }
    io.current = new IntersectionObserver(
      ([e]) => setPast(!e.isIntersecting), { threshold: 0 });
    io.current.observe(el);
  }, []);
  return [sentinel, past] as const;
}

/** Sticky top bar (B2): transparent over the hero, solid with the
 * title after scrolling past it. Replaces the floating back button
 * that covered content while scrolling. */
export default function TopBar({ title, solid }: { title: string; solid: boolean }) {
  const nav = useNavigate();
  const goBack = () =>
    (window.history.state?.idx > 0 ? nav(-1) : nav("/", { replace: true }));
  return (
    <div className={`sticky top-0 z-30 -mb-14 flex h-14 items-center gap-2 px-3 transition-colors duration-150 ${solid ? "border-b border-border bg-bg" : "bg-transparent"}`}>
      <button aria-label="Back" onClick={goBack}
        className={`grid size-10 shrink-0 place-items-center rounded-full text-white ${solid ? "" : "bg-black/55"}`}>
        <ChevronLeftIcon className="size-5" />
      </button>
      <span className={`truncate text-[15px] font-semibold transition-opacity duration-150 ${solid ? "opacity-100" : "opacity-0"}`}>{title}</span>
    </div>
  );
}
