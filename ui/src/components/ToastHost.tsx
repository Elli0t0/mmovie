import { useToasts } from "./toast";

const tone = { info: "bg-surface-2", success: "bg-success text-black", error: "bg-danger text-white" };

export default function ToastHost() {
  const { items, dismiss } = useToasts();
  return (
    <div className="pointer-events-none fixed inset-x-0 bottom-20 z-50 flex flex-col items-center gap-2 px-4">
      {items.map((t) => (
        <div key={t.id} role="status"
          className={`pointer-events-auto flex w-full max-w-md items-center gap-3 rounded-panel px-4 py-3 text-sm ${tone[t.kind]}`}>
          <span className="min-w-0 flex-1">{t.message}</span>
          {t.action && (
            <button className="min-h-11 font-medium text-accent"
              onClick={() => { t.action!.run(); dismiss(t.id); }}>
              {t.action.label}
            </button>
          )}
        </div>
      ))}
    </div>
  );
}
