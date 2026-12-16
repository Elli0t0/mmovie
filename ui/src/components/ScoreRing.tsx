export default function ScoreRing({ value }: { value: number }) {
  const r = 18, c = 2 * Math.PI * r, pct = Math.max(0, Math.min(1, value / 10));
  return (
    <svg viewBox="0 0 44 44" className="relative size-12" role="img" aria-label={`TMDB ${value.toFixed(1)}`}>
      <circle cx="22" cy="22" r={r} fill="none" strokeWidth="3" className="stroke-surface-2" />
      <circle cx="22" cy="22" r={r} fill="none" strokeWidth="3" strokeLinecap="round"
        className="origin-center -rotate-90 stroke-accent" strokeDasharray={c} strokeDashoffset={c * (1 - pct)} />
      <text x="22" y="26" textAnchor="middle" className="fill-text text-[11px] font-semibold">
        {value.toFixed(1)}
      </text>
    </svg>
  );
}
