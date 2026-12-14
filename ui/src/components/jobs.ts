import { create } from "zustand";

export type Job = { label: string; done: number; total: number };

export const useJobs = create<{
  job: Job | null;
  set: (job: Job | null) => void;
}>((set) => ({
  job: null,
  set: (job) => set({ job }),
}));
