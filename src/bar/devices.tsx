import type { ReactElement } from "react";
import type { BluetoothDevice } from "../types";
import { BluetoothIcon, GamepadIcon, HeadphonesIcon, KeyboardIcon, MouseIcon, PhoneIcon } from "./icons";

export const DEVICE_ICONS: Record<BluetoothDevice["kind"], () => ReactElement> = {
  keyboard: () => <KeyboardIcon />,
  mouse: () => <MouseIcon />,
  headphones: () => <HeadphonesIcon />,
  gamepad: () => <GamepadIcon />,
  phone: () => <PhoneIcon />,
  other: () => <BluetoothIcon />,
};

/** Battery level (percent) under which a device is "low", and under which it is "medium". */
const BATTERY_LOW = 20;
const BATTERY_MEDIUM = 50;

/** Colour class of a battery level: `good`, `medium` or `low` (CSS variables `--battery-*-color`). */
export function batteryLevel(percent: number): "good" | "medium" | "low" {
  if (percent <= BATTERY_LOW) return "low";
  if (percent < BATTERY_MEDIUM) return "medium";
  return "good";
}
