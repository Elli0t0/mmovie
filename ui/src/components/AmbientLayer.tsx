/**
 * Sticky ambient background layer (Phase 1.5): painted once, does not
 * repaint with scrolling content in WebKitGTK. Parent must be
 * `relative min-h-full`; page content goes in a following `relative` div.
 */
export default function AmbientLayer({
  kind,
  backgroundImage,
}: {
  kind?: "home" | "cool";
  backgroundImage?: string;
}) {
  const style = backgroundImage
    ? { backgroundImage }
    : {
        backgroundImage: `linear-gradient(180deg, var(--color-ambient-${kind ?? "cool"}) 0%, var(--color-bg) 60%)`,
      };
  return <div className="ambient-layer" style={style} aria-hidden />;
}
