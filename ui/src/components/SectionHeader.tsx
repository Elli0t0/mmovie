export default function SectionHeader({ title, count, to }: { title: string; count?: number; to?: string }) {
  return (
    <h2 className="mb-3 flex items-center gap-3 gutter text-[11px] font-semibold uppercase tracking-[0.2em] text-muted">
      <span className="h-px w-4 bg-accent" />
      {title}
      {count != null && <span className="font-normal opacity-60">{count}</span>}
      <span className="h-px flex-1 bg-border" />
      {to && <a href={`#${to}`} className="text-accent normal-case tracking-normal">See all</a>}
    </h2>
  );
}
