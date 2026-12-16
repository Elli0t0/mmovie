import { scrim } from "../lib/scrim";

/** Backdrop with eased scrims ending at exactly --color-bg (B2).
 * Content below overlaps the bottom fade (-mt-*) so there is no seam. */
export default function Backdrop({ src, className = "h-[clamp(360px,52dvh,620px)]" }: {
  src: string; className?: string;
}) {
  return (
    <div className={`relative overflow-hidden ${className}`}>
      <img src={src} alt="" decoding="async"
        className="absolute inset-0 size-full object-cover object-[center_18%]" />
      <div className="absolute inset-x-0 bottom-0 h-[70%]" style={{ backgroundImage: scrim("to bottom") }} aria-hidden />
      <div className="absolute inset-x-0 top-0 h-24" style={{ backgroundImage: scrim("to top") }} aria-hidden />
      <div className="absolute inset-y-0 left-0 hidden w-[45%] lg:block" style={{ backgroundImage: scrim("to right") }} aria-hidden />
    </div>
  );
}
