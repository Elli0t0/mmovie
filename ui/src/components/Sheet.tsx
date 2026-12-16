import { useEffect, type ReactNode } from "react";
import { createPortal } from "react-dom";

/** Bottom sheet / dialog. Portaled to <body> so it always renders
 * above the nav (B1: `main` stacking context trapped it below). */
export default function Sheet({ open, onClose, title, children }: {
  open: boolean; onClose: () => void; title: string; children: ReactNode;
}) {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    const prev = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => { window.removeEventListener("keydown", onKey); document.body.style.overflow = prev; };
  }, [open, onClose]);
  if (!open) return null;
  return createPortal(
    <div className="fixed inset-0 z-[100] flex items-end justify-center bg-black/70 sm:items-center" onClick={onClose}>
      <div role="dialog" aria-modal="true" aria-label={title}
        className="sheet-up max-h-[88dvh] w-full max-w-lg overflow-y-auto rounded-t-[20px] bg-surface px-4 pt-3 sm:rounded-[20px]"
        style={{ paddingBottom: "calc(env(safe-area-inset-bottom) + 16px)" }}
        onClick={(e) => e.stopPropagation()}>
        <div className="mx-auto mb-3 h-1 w-10 rounded-full bg-white/15 sm:hidden" />
        <div className="mb-2 flex items-center justify-between">
          <h2 className="t-h1">{title}</h2>
          <button className="min-h-11 px-3 text-muted" onClick={onClose}>Close</button>
        </div>
        {children}
      </div>
    </div>,
    document.body,
  );
}
