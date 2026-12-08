import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { KeyboardIcon, MouseIcon, SlideIcon, WindowsLogo } from "../bar/icons";
import { StartupSetting } from "../settings/LifecycleSection";
import { MiniDock, useClockTime, useOpenIcons } from "../settings/MiniDock";
import { ThemeGallery } from "../settings/ThemeGallery";
import type { SettingsData } from "../types";
import { Button } from "../ui/Button";
import styles from "./Welcome.module.css";

const STEPS = ["hello", "style", "gestures"] as const;

/** The gestures worth knowing on the first day: a tile, a name, what it does. */
const GESTURES = [
  { key: "windowsKey", tone: "blue", Icon: WindowsLogo },
  { key: "pin", tone: "purple", Icon: MouseIcon },
  { key: "move", tone: "orange", Icon: SlideIcon },
  { key: "rescue", tone: "red", Icon: KeyboardIcon },
] as const;

/** The two screens of a mixed setup, each with its own dock: what WindDock is for. */
function Screens() {
  const icons = useOpenIcons();
  const time = useClockTime();
  return (
    <div className={styles.screens} aria-hidden="true" inert>
      <div className={styles.screen} data-orientation="landscape">
        <MiniDock icons={icons} time={time} />
      </div>
      <div className={styles.screen} data-orientation="portrait">
        <MiniDock icons={icons.slice(0, 2)} time={time} orientation="portrait" />
      </div>
    </div>
  );
}

function Heading({ title, text }: { title: string; text: string }) {
  return (
    <header className={styles.heading}>
      <h1 className={styles.title}>{title}</h1>
      <p className={styles.text}>{text}</p>
    </header>
  );
}

/** Choosing a theme changes the docks at once, behind this window. */
function Style() {
  const { t } = useTranslation();
  const [data, setData] = useState<SettingsData | null>(null);
  const [theme, setTheme] = useState("default");
  useEffect(() => {
    void invoke<SettingsData>("get_settings").then((settings) => {
      setData(settings);
      setTheme(settings.theme);
    });
  }, []);
  return (
    <>
      <Heading title={t("welcome.styleTitle")} text={t("welcome.styleText")} />
      {data && (
        <div className={styles.gallery}>
          <ThemeGallery
            themes={data.themes}
            readOnly={data.read_only_themes}
            selected={theme}
            onSelect={(name) => {
              setTheme(name);
              void invoke("choose_theme", { name });
            }}
          />
        </div>
      )}
    </>
  );
}

function Gestures() {
  const { t } = useTranslation();
  return (
    <>
      <Heading title={t("welcome.gesturesTitle")} text={t("welcome.gesturesText")} />
      <ul className={styles.gestures}>
        {GESTURES.map(({ key, tone, Icon }, index) => (
          <li key={key} className={styles.gesture} style={{ animationDelay: `calc(var(--app-stagger) * ${index * 3})` }}>
            <span className={styles.tile} data-tone={tone}>
              <Icon />
            </span>
            <span>
              <strong className={styles.gestureName}>{t(`welcome.${key}`)}</strong>
              <span className={styles.gestureText}>{t(`welcome.${key}Text`)}</span>
            </span>
          </li>
        ))}
      </ul>
      {/* On by default: the first start is the moment to say so, and to say no. */}
      <div className={styles.startup}>
        <StartupSetting />
      </div>
    </>
  );
}

/** The first start: what WindDock is, a theme to choose, the gestures to know. */
export function Welcome() {
  const { t } = useTranslation();
  const [step, setStep] = useState(0);
  const last = step === STEPS.length - 1;
  return (
    <main className={styles.window}>
      <div key={step} className={styles.step}>
        {STEPS[step] === "hello" && (
          <>
            <Screens />
            <Heading title={t("welcome.title")} text={t("welcome.text")} />
          </>
        )}
        {STEPS[step] === "style" && <Style />}
        {STEPS[step] === "gestures" && <Gestures />}
      </div>
      <footer className={styles.footer}>
        <Button className={styles.back} disabled={step === 0} onClick={() => setStep(step - 1)}>
          {t("welcome.back")}
        </Button>
        <div className={styles.dots} role="img" aria-label={t("welcome.step", { number: step + 1, total: STEPS.length })}>
          {STEPS.map((name, index) => (
            <span key={name} data-current={index === step || undefined} />
          ))}
        </div>
        <Button
          variant="primary"
          className={styles.next}
          autoFocus
          onClick={() => (last ? void invoke("close_welcome") : setStep(step + 1))}
        >
          {last ? t("welcome.start") : t("welcome.next")}
        </Button>
      </footer>
    </main>
  );
}
