import type { ReactNode } from "react";

function base(children: ReactNode) {
  return function Icon({ className }: { className?: string }) {
    return (
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8}
        strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className={className}>
        {children}
      </svg>
    );
  };
}

export const HomeIcon = base(<path d="M4 11.5 12 4l8 7.5V20a1 1 0 0 1-1 1h-4.5v-6h-5v6H5a1 1 0 0 1-1-1z" />);
export const GridIcon = base(
  <>
    <rect x="4" y="4" width="7" height="7" rx="1.5" />
    <rect x="13" y="4" width="7" height="7" rx="1.5" />
    <rect x="4" y="13" width="7" height="7" rx="1.5" />
    <rect x="13" y="13" width="7" height="7" rx="1.5" />
  </>,
);
export const FolderIcon = base(<path d="M3.5 7a1.5 1.5 0 0 1 1.5-1.5h4l2 2.5h8A1.5 1.5 0 0 1 20.5 9.5v8A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5z" />);
export const SlidersIcon = base(
  <>
    <path d="M5 7h9M18 7h1M5 12h3M12 12h7M5 17h11M20 17h-1" />
    <circle cx="16" cy="7" r="2" />
    <circle cx="10" cy="12" r="2" />
    <circle cx="18" cy="17" r="2" />
  </>,
);
export const BookIcon = base(<path d="M6 3.5h12A1.5 1.5 0 0 1 19.5 5v14.5H7A2.5 2.5 0 0 1 4.5 17V5A1.5 1.5 0 0 1 6 3.5zM4.5 17A2.5 2.5 0 0 1 7 14.5h12.5" />);
export const PlayIcon = base(<path d="M8 5.5v13l11-6.5z" />);
export const ShuffleIcon = base(
  <path d="M3 6h4l10 12h4m0 0-3-3m3 3-3 3M3 18h4l2.5-3M13.5 9 17 6h4m0 0-3-3m3 3-3 3" />,
);
export const CheckIcon = base(<path d="m5 12.5 4.5 4.5L19 7.5" />);
export const ChevronLeftIcon = base(<path d="m14.5 5.5-6.5 6.5 6.5 6.5" />);
export const HeartIcon = base(
  <path d="M12 20.5C7 16.8 3.5 13.6 3.5 9.9A4.6 4.6 0 0 1 12 6.6a4.6 4.6 0 0 1 8.5 3.3c0 3.7-3.5 6.9-8.5 10.6z" />,
);
export const SearchIcon = base(<><circle cx="11" cy="11" r="7" /><path d="m20 20-3.8-3.8" /></>);
export const EyeIcon = base(<><path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z" /><circle cx="12" cy="12" r="3" /></>);
export const EyeOffIcon = base(<><path d="M4 4l16 16M9.9 6.2A9.6 9.6 0 0 1 12 6c6 0 9.5 6 9.5 6a17 17 0 0 1-3 3.7M6 8.5A16.6 16.6 0 0 0 2.5 12S6 18 12 18c1 0 1.9-.2 2.8-.5" /></>);
export const ChevronRightIcon = base(<path d="m9.5 5.5 6.5 6.5-6.5 6.5" />);
