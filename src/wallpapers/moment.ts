// The time as a wallpaper that follows it sees it: the day cut in quarter hours.

/** How long such a wallpaper stays before it is drawn again. */
export const MOMENT_MINUTES = 15;

/** The quarter hour of the day, counted from 1 (0 stands for a still picture). */
export const currentMoment = (now = new Date()) =>
  Math.floor((now.getHours() * 60 + now.getMinutes()) / MOMENT_MINUTES) + 1;

/** The minute of the day a moment is drawn at: its middle. */
export const minutesOf = (moment: number) => (moment - 1) * MOMENT_MINUTES + Math.floor(MOMENT_MINUTES / 2);
