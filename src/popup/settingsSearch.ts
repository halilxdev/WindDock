// Pages of the Windows Settings app that the search can open, by their documented
// `ms-settings:` address (learn.microsoft.com, "Launch the Windows Settings app"). Their names
// and search words are translations (`settingsPage.<id>`).

const PAGES = {
  display: "display",
  nightlight: "nightlight",
  sound: "sound",
  notifications: "notifications",
  power: "powersleep",
  storage: "storagesense",
  multitasking: "multitasking",
  clipboard: "clipboard",
  bluetooth: "bluetooth",
  printers: "printers",
  mouse: "mousetouchpad",
  wifi: "network-wifi",
  ethernet: "network-ethernet",
  vpn: "network-vpn",
  background: "personalization-background",
  colors: "colors",
  lockscreen: "lockscreen",
  themes: "themes",
  fonts: "fonts",
  apps: "appsfeatures",
  defaultapps: "defaultapps",
  startupapps: "startupapps",
  account: "yourinfo",
  signin: "signinoptions",
  datetime: "dateandtime",
  language: "regionlanguage",
  typing: "typing",
  gamemode: "gaming-gamemode",
  textsize: "easeofaccess-display",
  microphone: "privacy-microphone",
  camera: "privacy-webcam",
  update: "windowsupdate",
  recovery: "recovery",
  about: "about",
} as const;

export type SettingsPage = { id: string; name: string; target: string };

/** Pages listed at most: the apps come first, these are a short second list. */
const MOST = 5;

/** Lower case, without accents ("Paramètres" -> "parametres"). */
export const fold = (text: string) => text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

/** Folded, hyphens and apostrophes as spaces ("Wi-Fi", "d'écran"). */
const loose = (text: string) => fold(text).replace(/[\s\-'’]+/g, " ").trim();

const atWordStart = (text: string, needle: string) => ` ${text}`.includes(` ${needle}`);

/** The settings pages whose name or search words start like `query`, best first. */
export function findSettingsPages(query: string, translate: (key: string) => string): SettingsPage[] {
  const needle = loose(query);
  // A single letter would match half of the pages.
  if (needle.length < 2) return [];
  return Object.entries(PAGES)
    .flatMap(([id, page]) => {
      const name = translate(`settingsPage.${id}.name`);
      const label = loose(name);
      const rank = label.startsWith(needle)
        ? 0
        : atWordStart(label, needle)
          ? 1
          : atWordStart(loose(translate(`settingsPage.${id}.words`)), needle)
            ? 2
            : null;
      return rank === null ? [] : [{ rank, id, name, target: `ms-settings:${page}` }];
    })
    .sort((a, b) => a.rank - b.rank)
    .slice(0, MOST)
    .map(({ id, name, target }) => ({ id, name, target }));
}
