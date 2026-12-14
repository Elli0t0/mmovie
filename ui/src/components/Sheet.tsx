import type { ReactNode } from "react";

export default function Sheet({ open, onClose, title, children }: {
  open: boolean; onClose: () => void; title: string; children: ReactNode;
}) {
  if (!open) return null;
  return (
    <div className="fixed inset-0 z-40 flex items-end bg-black/70" onClick={onClose}>
      <div role="dialog" aria-modal="true" aria-label={title}
        className="max-h-[85dvh] w-full overflow-y-auto rounded-t-2xl bg-surface p-4"
        onClick={(e) => e.stopPropagation()}>
        <div className="mb-3 flex items-center justify-between">
          <h2 className="font-medium">{title}</h2>
          <button className="min-h-11 px-3 text-muted" onClick={onClose}>Close</button>
        </div>
        {children}
      </div>
    </div>
  );
}
