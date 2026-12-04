import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Switch } from "../popup/Switch";
import type { BarElementName, SettingsData, SettingsMonitor } from "../types";
import styles from "./Settings.module.css";

const ALL_ELEMENTS: BarElementName[] = ["start", "windows", "system", "clock"];
const LANGUAGES = ["auto", "fr", "en"];

/** A page of the sidebar: `general`, `appearance`, or `monitor:<id>`. */
type Page = string;

/** The settings window: a sidebar to move between pages, and the page itself. */
export function Settings() {
  const { t } = useTranslation();
  const [data, setData] = useState<SettingsData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [page, setPage] = useState<Page>("general");
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    invoke<SettingsData>("get_settings")
      .then(setData)
      .catch((err) => setError(String(err)));
  }, []);

  /** Updates the screen at once, then saves; the dock follows through the config watcher. */
  const change = useCallback((next: SettingsData) => {
    setData(next);
    setError(null);
    setNotice(null);
    const monitors = Object.fromEntries(
      next.monitors.map((monitor) => [
        monitor.id,
        {
          same_as_primary: monitor.same_as_primary,
          enabled: monitor.enabled,
          windows_scope: monitor.windows_scope,
          elements: monitor.elements,
          max_apps: monitor.max_apps,
        },
      ]),
    );
    invoke("save_settings", {
      patch: {
        language: next.language,
        theme: next.theme,
        hide_native_taskbar: next.hide_native_taskbar,
        monitors,
      },
    }).catch((err) => setError(t("settings.saveError", { error: String(err) })));
  }, [t]);

  if (!data) {
    return <div className={styles.window}>{error && <p className={styles.error}>{error}</p>}</div>;
  }

  const updateMonitor = (id: string, patch: Partial<SettingsMonitor>) =>
    change({
      ...data,
      monitors: data.monitors.map((monitor) => (monitor.id === id ? { ...monitor, ...patch } : monitor)),
    });

  /** Imports a theme file, then switches to it. */
  const importTheme = async () => {
    try {
      const name = await invoke<string | null>("import_theme", {
        title: t("settings.themeImportTitle"),
        filterLabel: t("settings.themeFilter"),
      });
      if (name === null) return;
      const fresh = await invoke<SettingsData>("get_settings");
      change({ ...fresh, theme: name });
      setNotice(t("settings.themeImported", { name }));
    } catch (err) {
      setNotice(null);
      setError(t("settings.themeImportError", { error: String(err) }));
    }
  };

  /** Saves a copy of the theme in use, where the user chooses. */
  const exportTheme = async () => {
    try {
      const saved = await invoke<boolean>("export_theme", {
        name: data.theme,
        title: t("settings.themeExportTitle"),
        filterLabel: t("settings.themeFilter"),
      });
      if (saved) setNotice(t("settings.themeExported"));
    } catch (err) {
      setNotice(null);
      setError(t("settings.themeExportError", { error: String(err) }));
    }
  };

  const monitorIndex = data.monitors.findIndex((monitor) => page === `monitor:${monitor.id}`);
  const current = monitorIndex >= 0 ? data.monitors[monitorIndex] : null;

  return (
    <div className={styles.window}>
      <nav className={styles.sidebar} aria-label={t("settings.title")}>
        <h1 className={styles.brand}>{t("settings.title")}</h1>
        <NavItem active={page === "general"} onClick={() => setPage("general")}>
          {t("settings.nav.general")}
        </NavItem>
        <NavItem active={page === "appearance"} onClick={() => setPage("appearance")}>
          {t("settings.nav.appearance")}
        </NavItem>
        <p className={styles.navGroup}>{t("settings.nav.monitors")}</p>
        {data.monitors.map((monitor, index) => (
          <NavItem
            key={monitor.id}
            active={page === `monitor:${monitor.id}`}
            onClick={() => setPage(`monitor:${monitor.id}`)}
            meta={t(`settings.orientation.${monitor.orientation}`)}
          >
            {t("settings.monitor", { number: index + 1 })}
          </NavItem>
        ))}
      </nav>

      <main className={styles.content}>
        {error && <p className={styles.error}>{error}</p>}
        {notice && <p className={styles.notice}>{notice}</p>}

        {page === "general" && (
          <Page title={t("settings.nav.general")}>
            <label className={styles.field}>
              <span>{t("settings.language")}</span>
              <select value={data.language} onChange={(event) => change({ ...data, language: event.target.value })}>
                {LANGUAGES.map((language) => (
                  <option key={language} value={language}>
                    {t(`settings.languages.${language}`)}
                  </option>
                ))}
              </select>
            </label>
            <div className={styles.field}>
              <span>{t("settings.hideNativeTaskbar")}</span>
              <Switch
                checked={data.hide_native_taskbar}
                label={t("settings.hideNativeTaskbar")}
                onChange={(checked) => change({ ...data, hide_native_taskbar: checked })}
              />
            </div>
            <div className={styles.actions}>
              <button type="button" className={styles.button} onClick={() => void invoke("open_config_folder")}>
                {t("settings.openFolder")}
              </button>
            </div>
          </Page>
        )}

        {page === "appearance" && (
          <Page title={t("settings.nav.appearance")}>
            <label className={styles.field}>
              <span>{t("settings.theme")}</span>
              <select value={data.theme} onChange={(event) => change({ ...data, theme: event.target.value })}>
                {data.themes.map((theme) => (
                  <option key={theme} value={theme}>
                    {theme === "default" ? t("settings.defaultTheme") : theme}
                  </option>
                ))}
              </select>
            </label>
            <div className={styles.actions}>
              <button type="button" className={styles.button} onClick={() => void importTheme()}>
                {t("settings.themeImport")}
              </button>
              <button
                type="button"
                className={styles.button}
                disabled={data.theme === "default"}
                title={data.theme === "default" ? t("settings.themeExportDefault") : undefined}
                onClick={() => void exportTheme()}
              >
                {t("settings.themeExport")}
              </button>
            </div>
          </Page>
        )}

        {current && (
          <MonitorPage
            monitor={current}
            title={t("settings.monitor", { number: monitorIndex + 1 })}
            onChange={(patch) => updateMonitor(current.id, patch)}
          />
        )}
      </main>
    </div>
  );
}

function NavItem({
  active,
  meta,
  children,
  onClick,
}: {
  active: boolean;
  meta?: string;
  children: React.ReactNode;
  onClick: () => void;
}) {
  return (
    <button type="button" className={styles.navItem} data-active={active || undefined} onClick={onClick}>
      <span>{children}</span>
      {meta && <span className={styles.navMeta}>{meta}</span>}
    </button>
  );
}

function Page({ title, meta, children }: { title: string; meta?: string; children: React.ReactNode }) {
  return (
    <section>
      <h2 className={styles.pageTitle}>
        {title}
        {meta && <span className={styles.meta}>{meta}</span>}
      </h2>
      <div className={styles.card}>{children}</div>
    </section>
  );
}

/** One monitor's bar: on/off, follows the first monitor or not, windows, elements and their order. */
function MonitorPage({
  monitor,
  title,
  onChange,
}: {
  monitor: SettingsMonitor;
  title: string;
  onChange: (patch: Partial<SettingsMonitor>) => void;
}) {
  const { t } = useTranslation();
  const shown = monitor.elements;
  const hidden = ALL_ELEMENTS.filter((element) => !shown.includes(element));

  const move = (index: number, by: number) => {
    const next = [...shown];
    const target = index + by;
    if (target < 0 || target >= next.length) return;
    [next[index], next[target]] = [next[target], next[index]];
    onChange({ elements: next });
  };

  const meta = `${t(`settings.orientation.${monitor.orientation}`)} · ${monitor.width}×${monitor.height}`;

  return (
    <Page title={title} meta={monitor.primary ? `${meta} · ${t("settings.primary")}` : meta}>
      <div className={styles.field}>
        <span>{t("settings.barEnabled")}</span>
        <Switch
          checked={monitor.enabled}
          label={t("settings.barEnabled")}
          onChange={(checked) => onChange({ enabled: checked })}
        />
      </div>

      {!monitor.primary && (
        <div className={styles.field}>
          <span>{t("settings.differentFromFirst")}</span>
          <Switch
            checked={!monitor.same_as_primary}
            label={t("settings.differentFromFirst")}
            onChange={(different) => onChange({ same_as_primary: !different })}
          />
        </div>
      )}

      {monitor.same_as_primary ? (
        <p className={styles.note}>{t("settings.followsFirst")}</p>
      ) : (
        <>
          <label className={styles.field}>
            <span>{t("settings.windowsScope")}</span>
            <select
              value={monitor.windows_scope}
              onChange={(event) => onChange({ windows_scope: event.target.value as SettingsMonitor["windows_scope"] })}
            >
              <option value="all">{t("settings.scope.all")}</option>
              <option value="monitor">{t("settings.scope.monitor")}</option>
            </select>
          </label>
          <label className={styles.field}>
            <span>{t("settings.maxApps")}</span>
            <input
              type="number"
              min={1}
              max={30}
              value={monitor.max_apps}
              onChange={(event) => onChange({ max_apps: Math.min(30, Math.max(1, Number(event.target.value) || 1)) })}
            />
          </label>

          <h3 className={styles.subTitle}>{t("settings.elements")}</h3>
          <ul className={styles.list}>
            {shown.map((element, index) => (
              <li key={element} className={styles.item}>
                <span className={styles.itemName}>{t(`settings.element.${element}`)}</span>
                <button
                  type="button"
                  className={styles.small}
                  disabled={index === 0}
                  aria-label={t("settings.moveUp")}
                  title={t("settings.moveUp")}
                  onClick={() => move(index, -1)}
                >
                  ↑
                </button>
                <button
                  type="button"
                  className={styles.small}
                  disabled={index === shown.length - 1}
                  aria-label={t("settings.moveDown")}
                  title={t("settings.moveDown")}
                  onClick={() => move(index, 1)}
                >
                  ↓
                </button>
                <button
                  type="button"
                  className={styles.small}
                  aria-label={t("settings.remove")}
                  title={t("settings.remove")}
                  onClick={() => onChange({ elements: shown.filter((other) => other !== element) })}
                >
                  ✕
                </button>
              </li>
            ))}
            {shown.length === 0 && <li className={styles.empty}>{t("settings.noElement")}</li>}
          </ul>
          {hidden.length > 0 && (
            <div className={styles.add}>
              {hidden.map((element) => (
                <button
                  key={element}
                  type="button"
                  className={styles.button}
                  onClick={() => onChange({ elements: [...shown, element] })}
                >
                  + {t(`settings.element.${element}`)}
                </button>
              ))}
            </div>
          )}
        </>
      )}
    </Page>
  );
}
