import { Link } from "react-router-dom";

/** Calm section header (B5): title left, count + See all right, no line. */
export default function SectionHeader({ title, count, to }: { title: string; count?: number; to?: string }) {
  return (
    <h2 className="gutter mb-3 flex items-baseline gap-2">
      <span className="t-h1">{title}</span>
      {count != null && <span className="text-sm text-muted">{count}</span>}
      {to && <Link to={to} className="ml-auto shrink-0 text-sm text-accent">See all</Link>}
    </h2>
  );
}
