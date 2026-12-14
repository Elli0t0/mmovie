import { create } from "zustand";

export type ToastItem = {
  id: number;
  message: string;
  kind: "info" | "success" | "error";
  action?: { label: string; run: () => void };
};
type PushArg = Omit<ToastItem, "id"> & { ms?: number };

let seq = 0;
export const useToasts = create<{
  items: ToastItem[];
  push: (t: PushArg) => void;
  dismiss: (id: number) => void;
}>((set, get) => ({
  items: [],
  push: ({ ms, ...t }) => {
    const id = ++seq;
    set((s) => ({ items: [...s.items.slice(-2), { ...t, id }] }));
    setTimeout(() => get().dismiss(id), ms ?? 5000);
  },
  dismiss: (id) => set((s) => ({ items: s.items.filter((x) => x.id !== id) })),
}));

export const toast = {
  info: (message: string) => useToasts.getState().push({ message, kind: "info" }),
  success: (message: string) => useToasts.getState().push({ message, kind: "success" }),
  error: (message: string) => useToasts.getState().push({ message, kind: "error", ms: 8000 }),
  action: (message: string, label: string, run: () => void) =>
    useToasts.getState().push({ message, kind: "info", ms: 10000, action: { label, run } }),
};
