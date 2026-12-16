/** Optional poster-colour glow (B3): absolute layer over the top ~60dvh of
 * Details only, above the page bg and below content. Rendered only when the
 * "Subtle" glow setting is on; the page itself is always --color-bg. */
export default function AmbientLayer({ backgroundImage }: { backgroundImage: string }) {
  return (
    <div aria-hidden className="pointer-events-none absolute inset-x-0 top-0 h-[60dvh]"
      style={{ backgroundImage }} />
  );
}
