import { useRef, useState, type PointerEvent } from "react";
import { useToasts, type ToastItem } from "./toast";

const tone = { info: "bg-surface-2", success: "bg-success text-black", error: "bg-danger text-white" };
const DISMISS_PX = 80;

/** One toast; drag horizontally with the finger/mouse to throw it away.
 * Auto-dismiss (toast.ts timers) is unchanged. */
function Toast({ t, dismiss }: { t: ToastItem; dismiss: (id: number) => void }) {
  const [dx, setDx] = useState(0);
  const [leaving, setLeaving] = useState(false);
  const [dragging, setDragging] = useState(false);
  const startX = useRef<number | null>(null);
  const moved = useRef(false);

  const onDown = (e: PointerEvent<HTMLDivElement>) => {
    startX.current = e.clientX;
    setDragging(true);
    moved.current = false;
    e.currentTarget.setPointerCapture(e.pointerId);
  };
  const onMove = (e: PointerEvent<HTMLDivElement>) => {
    if (startX.current == null) return;
    const d = e.clientX - startX.current;
    if (Math.abs(d) > 6) moved.current = true;
    setDx(d);
  };
  const onUp = () => {
    if (startX.current == null) return;
    startX.current = null;
    setDragging(false);
    if (Math.abs(dx) >= DISMISS_PX) {
      setLeaving(true);
      setDx(Math.sign(dx) * window.innerWidth);
      setTimeout(() => dismiss(t.id), 160);
    } else {
      setDx(0);
    }
  };

  return (
    <div role="status"
      onPointerDown={onDown} onPointerMove={onMove}
      onPointerUp={onUp} onPointerCancel={onUp}
      onClickCapture={(e) => { if (moved.current) { e.preventDefault(); e.stopPropagation(); } }}
      style={{
        transform: `translateX(${dx}px)`,
        opacity: Math.max(0, 1 - Math.abs(dx) / 220),
        transition: !dragging || leaving ? "transform .16s ease-out, opacity .16s ease-out" : "none",
        touchAction: "pan-y",
      }}
      className={`pointer-events-auto flex w-full max-w-md cursor-grab items-center gap-3 rounded-panel px-4 py-3 text-sm active:cursor-grabbing ${tone[t.kind]}`}>
      <span className="min-w-0 flex-1 select-none">{t.message}</span>
      {t.action && (
        <button className="min-h-11 shrink-0 font-medium text-accent"
          onClick={() => { t.action!.run(); dismiss(t.id); }}>
          {t.action.label}
        </button>
      )}
    </div>
  );
}

export default function ToastHost() {
  const { items, dismiss } = useToasts();
  return (
    <div className="pointer-events-none fixed inset-x-0 bottom-20 z-50 flex flex-col items-center gap-2 px-4">
      {items.map((t) => <Toast key={t.id} t={t} dismiss={dismiss} />)}
    </div>
  );
}
