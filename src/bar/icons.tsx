import type { SVGProps } from "react";

/** Line icons (24 px grid, `currentColor`), so the theme colours them. */
function Icon({ children, ...props }: SVGProps<SVGSVGElement>) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      {...props}
    >
      {children}
    </svg>
  );
}

export const PreviousIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M6 5v14" />
    <path d="M18 6l-9 6 9 6z" />
  </Icon>
);

export const NextIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M18 5v14" />
    <path d="M6 6l9 6-9 6z" />
  </Icon>
);

export const PlayIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M8 5l11 7-11 7z" />
  </Icon>
);

export const PauseIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M9 5v14M15 5v14" />
  </Icon>
);

export const MusicIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M9 18V6l10-2v12" />
    <circle cx="7" cy="18" r="2.5" />
    <circle cx="17" cy="16" r="2.5" />
  </Icon>
);

export const CloseIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M7 7l10 10M17 7L7 17" />
  </Icon>
);

export const ActivityIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M3 12.5h4l2.5-6 4.5 11 2.5-5H21" />
  </Icon>
);

export const BellIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M6 16.5V10.8a6 6 0 0 1 12 0v5.7l1.5 1.5h-15L6 16.5Z" />
    <path d="M10 20.5a2.2 2.2 0 0 0 4 0" />
  </Icon>
);

export const SearchIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <circle cx="11" cy="11" r="6.5" />
    <path d="M16 16l5 5" />
  </Icon>
);

/** A battery filled to `level` (0 to 1), with a bolt on mains power. */
export const BatteryIcon = ({ level, plugged, ...p }: SVGProps<SVGSVGElement> & { level: number; plugged: boolean }) => (
  <Icon {...p}>
    <rect x="2.5" y="7" width="16.5" height="10" rx="2.5" />
    <path d="M21.5 10.5v3" />
    <rect x="4.75" y="9.25" width={12 * level} height="5.5" rx="1" fill="currentColor" stroke="none" />
    {plugged && (
      // Over the case and the fill: a wide edge in the glass colour, painted under the bolt,
      // keeps its shape clear.
      <path
        d="M13 3 6.5 13h4l-1.5 8 6.5-10h-4z"
        fill="currentColor"
        strokeWidth="3.4"
        style={{ stroke: "var(--bar-tint)", paintOrder: "stroke" }}
      />
    )}
  </Icon>
);

/** The arcs of a Wi-Fi signal, from the outer one, and the signal (0 to 4) that lights each. */
const WIFI_ARCS = [
  ["M2 9a15 15 0 0 1 20 0", 4],
  ["M5 12.5a10.5 10.5 0 0 1 14 0", 3],
  ["M8.5 16a5.5 5.5 0 0 1 7 0", 2],
] as const;

/** `bars` dims the arcs a weaker signal does not reach. */
export const WifiIcon = ({ bars = 4, ...p }: SVGProps<SVGSVGElement> & { bars?: number }) => (
  <Icon {...p}>
    {WIFI_ARCS.map(([d, needed]) => (
      <path key={d} d={d} opacity={bars >= needed ? 1 : 0.3} />
    ))}
    <circle cx="12" cy="19.5" r="1" fill="currentColor" />
  </Icon>
);

/** No connection: the faded arcs, struck through. */
export const OfflineIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M2 9a15 15 0 0 1 20 0M5 12.5a10.5 10.5 0 0 1 14 0M8.5 16a5.5 5.5 0 0 1 7 0" opacity={0.3} />
    <circle cx="12" cy="19.5" r="1" fill="currentColor" />
    <path d="m4 4 16 16" />
  </Icon>
);

export const BluetoothIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M7 7l10 10-5 5V2l5 5L7 17" />
  </Icon>
);

/** `level` (0 to 100) sets the number of waves. */
export const VolumeIcon = ({ level = 100, ...p }: SVGProps<SVGSVGElement> & { level?: number }) => (
  <Icon {...p}>
    <path d="M4 9v6h4l5 4V5L8 9H4z" />
    {level > 0 && <path d="M16.5 9a4 4 0 0 1 0 6" />}
    {level >= 50 && <path d="M19 6.5a8 8 0 0 1 0 11" />}
  </Icon>
);

export const MuteIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M4 9v6h4l5 4V5L8 9H4z" />
    <path d="M17 9.5l4 5M21 9.5l-4 5" />
  </Icon>
);

export const SettingsIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M4 7h9M19 7h1M4 17h1M11 17h9" />
    <circle cx="16" cy="7" r="2.2" />
    <circle cx="8" cy="17" r="2.2" />
  </Icon>
);

export const MoreIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <circle cx="5.5" cy="12" r="1.3" fill="currentColor" />
    <circle cx="12" cy="12" r="1.3" fill="currentColor" />
    <circle cx="18.5" cy="12" r="1.3" fill="currentColor" />
  </Icon>
);

/** Sliding something sideways (the dock, by its dividers). */
export const SlideIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M8 8l-4 4 4 4M16 8l4 4-4 4M12 5v14" />
  </Icon>
);

/** The Windows logo (four panes). */
export const WindowsLogo = (p: SVGProps<SVGSVGElement>) => (
  <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" {...p}>
    <path d="M2 3.6 10.4 2.5v8.1H2zM11.6 2.3 22 .8v9.8H11.6zM2 11.8h8.4v8.1L2 18.8zM11.6 11.8H22v9.8l-10.4-1.5z" />
  </svg>
);

export const EthernetIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="4" y="5" width="16" height="10" rx="2" />
    <path d="M8 15v3M12 15v3M16 15v3M6 18h12M8 9v2M12 9v2M16 9v2" />
  </Icon>
);

export const LockIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="5" y="11" width="14" height="9" rx="2" />
    <path d="M8 11V8a4 4 0 0 1 8 0v3" />
  </Icon>
);

export const SleepIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z" />
  </Icon>
);

export const SignOutIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M10 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h4M15 8l4 4-4 4M19 12H9" />
  </Icon>
);

export const RestartIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M20 12a8 8 0 1 1-2.6-5.9M20 4v5h-5" />
  </Icon>
);

export const PowerIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M12 3v8M7 6.5a7.5 7.5 0 1 0 10 0" />
  </Icon>
);

export const KeyboardIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="2.5" y="6.5" width="19" height="11" rx="2" />
    <path d="M6 10h.01M9.5 10h.01M13 10h.01M16.5 10h.01M7 14h10" />
  </Icon>
);

export const MouseIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="6.5" y="3" width="11" height="18" rx="5.5" />
    <path d="M12 3v6" />
  </Icon>
);

/** The figures of the widget System: a chip, a memory stick, a graphics card, a drive, arrows. */
export const ProcessorIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="6" y="6" width="12" height="12" rx="2" />
    <rect x="9.5" y="9.5" width="5" height="5" rx="1" />
    <path d="M9.5 3v3M14.5 3v3M9.5 18v3M14.5 18v3M3 9.5h3M3 14.5h3M18 9.5h3M18 14.5h3" />
  </Icon>
);

export const MemoryIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="2.5" y="7" width="19" height="9" rx="1.5" />
    <path d="M6.5 10v3M10 10v3M13.5 10v3M17 10v3M5 16v2.5M19 16v2.5" />
  </Icon>
);

export const GraphicsIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M2.5 6.5h17a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-17z" />
    <circle cx="15" cy="12" r="2.8" />
    <path d="M6 10h3M6 14h3M5 17.5V20" />
  </Icon>
);

export const DriveIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="3" y="5" width="18" height="14" rx="2.5" />
    <path d="M3 13.5h18M16.5 16.3h.01M7 16.3h5" />
  </Icon>
);

export const TrafficIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M8 4v15M4.5 15.5 8 19l3.5-3.5M16 20V5M12.5 8.5 16 5l3.5 3.5" />
  </Icon>
);

export const HeadphonesIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M4 15v-3a8 8 0 0 1 16 0v3" />
    <rect x="3" y="14" width="4" height="6" rx="1.5" />
    <rect x="17" y="14" width="4" height="6" rx="1.5" />
  </Icon>
);

export const GamepadIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M7 7h10a4 4 0 0 1 4 4l-.8 5a2.5 2.5 0 0 1-4.2 1.3L14 15h-4l-2 2.3A2.5 2.5 0 0 1 3.8 16L3 11a4 4 0 0 1 4-4z" />
    <path d="M8 10v3M6.5 11.5h3M15.5 10.5h.01M17.5 12.5h.01" />
  </Icon>
);

export const PhoneIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="7" y="2.5" width="10" height="19" rx="2.5" />
    <path d="M11 18.5h2" />
  </Icon>
);


export const WarningIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M12 4l9 16H3L12 4z" />
    <path d="M12 10v4M12 17h.01" />
  </Icon>
);

export const ChevronLeftIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M14.5 6l-6 6 6 6" />
  </Icon>
);

export const ChevronRightIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M9.5 6l6 6-6 6" />
  </Icon>
);

export const NewWindowIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <rect x="4" y="4" width="16" height="16" rx="3" />
    <path d="M12 8.5v7M8.5 12h7" />
  </Icon>
);

export const UnpinIcon = (p: SVGProps<SVGSVGElement>) => (
  <Icon {...p}>
    <path d="M9 3h6l-1 6 3 3v2H7v-2l3-3-1-6zM12 14v7M4 3l16 18" />
  </Icon>
);

export function PinIcon({ className }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8"
      strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M9 3h6l-1 6 3 3v2H7v-2l3-3-1-6zM12 14v7" />
    </svg>
  );
}
