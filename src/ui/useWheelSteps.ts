import { useRef } from "react";

/**
 * Turns wheel travel into whole steps of `unit` pixels, keeping the rest for the next event: a
 * mouse wheel sends one large delta per notch, a touchpad many small ones. With `pause`, at most
 * one step comes out per `pause` milliseconds, so that a swipe does not run away.
 */
export function useWheelSteps(unit: number, pause = 0) {
  const rest = useRef(0);
  const last = useRef(-Infinity);
  return ({ deltaY, timeStamp }: { deltaY: number; timeStamp: number }): number => {
    rest.current += deltaY / unit;
    const steps = Math.trunc(rest.current);
    if (!steps) return 0;
    rest.current -= steps;
    if (!pause) return steps;
    rest.current = 0;
    if (timeStamp - last.current < pause) return 0;
    last.current = timeStamp;
    return Math.sign(steps);
  };
}
