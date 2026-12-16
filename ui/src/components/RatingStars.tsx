export default function RatingStars({ value, onChange }: {
  value: number | null; onChange: (v: number | null) => void;
}) {
  const stars = Math.round((value ?? 0) / 2); // stored 0-10, 1 star = 2
  return (
    <div className="flex items-center" role="radiogroup" aria-label="My rating">
      {[1, 2, 3, 4, 5].map((s) => (
        <button key={s} role="radio" aria-checked={stars === s}
          aria-label={`${s} star${s > 1 ? "s" : ""}`}
          className="grid size-11 place-items-center"
          onClick={() => onChange(stars === s ? null : s * 2)}>
          <svg viewBox="0 0 24 24" strokeWidth="1.8" stroke="currentColor"
            className={`size-6 ${s <= stars ? "fill-accent text-accent" : "fill-none text-muted"}`}>
            <path d="M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9L12 16.9 6.8 19.7l1-5.9L3.5 9.7l5.9-.8z" />
          </svg>
        </button>
      ))}
    </div>
  );
}
