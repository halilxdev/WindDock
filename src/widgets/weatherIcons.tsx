import type { SVGProps } from "react";
import type { Sky } from "./weather";

/** Line icons (24 px grid, `currentColor`), like the dock icons. */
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

const sun = (
  <>
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
  </>
);
const moon = <path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z" />;
const cloud = <path d="M7 18h10a4 4 0 0 0 .5-8 5.5 5.5 0 0 0-10.6 1.5A3.3 3.3 0 0 0 7 18z" />;
const smallCloud = <path d="M9 20h8a3.2 3.2 0 0 0 .4-6.4 4.4 4.4 0 0 0-8.5 1.2A2.6 2.6 0 0 0 9 20z" />;

/** The icon of a kind of sky (a moon instead of the sun at night). */
export function SkyIcon({ sky, isDay, ...props }: { sky: Sky; isDay: boolean } & SVGProps<SVGSVGElement>) {
  switch (sky) {
    case "clear":
      return <Icon {...props}>{isDay ? sun : moon}</Icon>;
    case "partly":
      return (
        <Icon {...props}>
          {isDay ? (
            <path d="M8 3v1.5M3.5 7.5H5M4.8 4.3l1 1M12.2 4.3l-1 1M5.3 11a4 4 0 1 1 6.8-3.3" />
          ) : (
            <path d="M11.5 7.5A4.5 4.5 0 0 1 5 3.5a4.5 4.5 0 1 0 5.6 5.6" />
          )}
          {smallCloud}
        </Icon>
      );
    case "fog":
      return (
        <Icon {...props}>
          <path d="M4 9h16M3 13h14M6 17h14" />
        </Icon>
      );
    case "drizzle":
    case "rain":
      return (
        <Icon {...props}>
          <path d="M7 15h10a4 4 0 0 0 .5-8 5.5 5.5 0 0 0-10.6 1.5A3.3 3.3 0 0 0 7 15z" />
          <path d={sky === "rain" ? "M8 18l-1 3M12 18l-1 3M16 18l-1 3" : "M9 19v.5M13 19v.5M17 19v.5"} />
        </Icon>
      );
    case "snow":
      return (
        <Icon {...props}>
          <path d="M7 15h10a4 4 0 0 0 .5-8 5.5 5.5 0 0 0-10.6 1.5A3.3 3.3 0 0 0 7 15z" />
          <path d="M8 19h.01M12 20h.01M16 19h.01M10 22h.01M14 22h.01" />
        </Icon>
      );
    case "storm":
      return (
        <Icon {...props}>
          <path d="M7 15h10a4 4 0 0 0 .5-8 5.5 5.5 0 0 0-10.6 1.5A3.3 3.3 0 0 0 7 15z" />
          <path d="M12.5 15l-2 3.5h3l-2 3.5" />
        </Icon>
      );
    default:
      return <Icon {...props}>{cloud}</Icon>;
  }
}
