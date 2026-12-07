import type { Place } from "../types";

/** The kinds of weather the widget tells apart (one icon and one label each). */
export type Sky = "clear" | "partly" | "cloudy" | "fog" | "drizzle" | "rain" | "snow" | "storm";

export interface Weather {
  /** Degrees Celsius, rounded. */
  temperature: number;
  min: number;
  max: number;
  sky: Sky;
  isDay: boolean;
}

/** WMO weather code (Open-Meteo) to the kind of sky. */
export function skyOf(code: number): Sky {
  if (code === 0) return "clear";
  if (code <= 2) return "partly";
  if (code === 3) return "cloudy";
  if (code === 45 || code === 48) return "fog";
  if (code >= 51 && code <= 57) return "drizzle";
  if ((code >= 61 && code <= 67) || (code >= 80 && code <= 82)) return "rain";
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return "snow";
  if (code >= 95) return "storm";
  return "cloudy";
}

/** The colour of a sky tile: the sky, or the night for a clear or partly cloudy night. */
export function tileSky(weather: Pick<Weather, "sky" | "isDay">): string {
  return !weather.isDay && (weather.sky === "clear" || weather.sky === "partly") ? "night" : weather.sky;
}

/** One day of the forecast. */
export interface Day {
  /** `2026-03-12`, in the time zone of the place. */
  date: string;
  sky: Sky;
  min: number;
  max: number;
  /** Chance of rain or snow, in percent. */
  rain: number;
}

export interface Forecast {
  now: Weather;
  /** Today first. */
  days: Day[];
}

/** Days of the forecast, today included. */
export const FORECAST_DAYS = 6;

/** Open-Meteo (free, no API key). Only the coordinates of the city the user chose are sent. */
async function openMeteo(place: Place, daily: string, days: number) {
  const url = new URL("https://api.open-meteo.com/v1/forecast");
  url.search = new URLSearchParams({
    latitude: String(place.latitude),
    longitude: String(place.longitude),
    current: "temperature_2m,weather_code,is_day",
    daily,
    forecast_days: String(days),
    timezone: "auto",
  }).toString();
  const response = await fetch(url);
  if (!response.ok) throw new Error(`weather: HTTP ${response.status}`);
  return response.json();
}

/** The current weather of an answer, with the low and high of today. */
function weatherNow(data: Awaited<ReturnType<typeof openMeteo>>): Weather {
  return {
    temperature: Math.round(data.current.temperature_2m),
    min: Math.round(data.daily.temperature_2m_min[0]),
    max: Math.round(data.daily.temperature_2m_max[0]),
    sky: skyOf(data.current.weather_code),
    isDay: data.current.is_day === 1,
  };
}

/** The weather now at `place`. */
export async function fetchWeather(place: Place): Promise<Weather> {
  return weatherNow(await openMeteo(place, "temperature_2m_max,temperature_2m_min", 1));
}

/** The weather now and over the next days at `place`. */
export async function fetchForecast(place: Place): Promise<Forecast> {
  const daily = "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max";
  const data = await openMeteo(place, daily, FORECAST_DAYS);
  return {
    now: weatherNow(data),
    days: (data.daily.time as string[]).map((date, index) => ({
      date,
      sky: skyOf(data.daily.weather_code[index]),
      min: Math.round(data.daily.temperature_2m_min[index]),
      max: Math.round(data.daily.temperature_2m_max[index]),
      rain: data.daily.precipitation_probability_max[index] ?? 0,
    })),
  };
}

/** Cities matching `name` (Open-Meteo geocoding), for the settings window. */
export async function searchPlaces(name: string, language: string): Promise<Place[]> {
  const url = new URL("https://geocoding-api.open-meteo.com/v1/search");
  url.search = new URLSearchParams({ name, count: "6", language, format: "json" }).toString();
  const response = await fetch(url);
  if (!response.ok) throw new Error(`geocoding: HTTP ${response.status}`);
  const data = await response.json();
  type Result = { name: string; latitude: number; longitude: number; admin1?: string; country?: string };
  return ((data.results ?? []) as Result[]).map((result) => ({
    name: [result.name, result.admin1, result.country].filter(Boolean).join(", "),
    latitude: result.latitude,
    longitude: result.longitude,
  }));
}
