import { useEffect, useRef, useState } from "react";

/** Dev-only frame meter (Phase 0): mount with ?perf=1 or localStorage.perf="1". */
export default function PerfMeter() {
  const [fps, setFps] = useState(0);
  const [worst, setWorst] = useState(0);
  const last = useRef(0);
  const frames = useRef(0);
  const worstRef = useRef(0);
  useEffect(() => {
    let raf = 0;
    let t0 = performance.now();
    last.current = t0;
    const tick = (now: number) => {
      worstRef.current = Math.max(worstRef.current, now - last.current);
      last.current = now;
      frames.current++;
      if (now - t0 >= 1000) {
        setFps(frames.current);
        setWorst(Math.round(worstRef.current));
        frames.current = 0;
        worstRef.current = 0;
        t0 = now;
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, []);
  return (
    <div className="fixed bottom-2 right-2 z-50 rounded bg-black/80 px-2 py-1 font-mono text-[11px] text-white">
      {fps} fps · worst {worst} ms
    </div>
  );
}

export const perfEnabled = () =>
  new URLSearchParams(window.location.search).has("perf") ||
  window.location.hash.includes("perf=1") ||
  localStorage.getItem("perf") === "1";
