import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "../ui/Button";
import { Card } from "../ui/Card";
import { Field, NumberInput, Select, TextInput } from "../ui/Field";
import { Switch } from "../ui/Switch";
import type { BarElementName, SettingsData, SettingsMonitor } from "../types";
import { AppearanceIcon, GeneralIcon, MonitorIcon, WallpaperIcon, WidgetsIcon } from "./navIcons";
import { StartupSetting, UninstallSetting } from "./LifecycleSection";
import { MonitorPreview } from "./MonitorPreview";
import { ThemeEditor, currentLook } from "./ThemeEditor";
import { ThemeGallery } from "./ThemeGallery";
import { WallpapersSection } from "./WallpapersSection";
import { WidgetsSection } from "./WidgetsSection";
import { BugReportSection } from "./BugReportSection";
import { UpdatesSection } from "./UpdatesSection";
import styles from "./Settings.module.css";

const ALL_ELEMENTS: BarElementName[] = ["start", "windows", "system", "media", "clock"];
const LANGUAGES = ["auto", "fr", "en"];

/** A page of the sidebar: `general`, `appearance`, `wallpapers`, `widgets`, or `monitor:<id>`. */
type Page = string;

/** The page the window was opened on (`open_settings` in settings.rs), if one was asked. */
const requestedPage = () => (window as unknown as { __settingsPage?: Page }).__settingsPage;

/** The settings window: a sidebar to move between pages, and the page itself. */
export function Settings() {
  const { t } = useTranslation();
  const [data, setData] = useState<SettingsData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [page, setPage] = useState<Page>(() => requestedPage() ?? "general");
  const [notice, setNotice] = useState<string | null>(null);
  // Theme creation: asking for the name, then the editor of the theme in use.
  const [naming, setNaming] = useState(false);
  const [newName, setNewName] = useState("");
  const [editing, setEditing] = useState(false);

  useEffect(() => {
    invoke<SettingsData>("get_settings")
      .then(setData)
      .catch((err) => setError(String(err)));
  }, []);

  // Asked while the window was already open.
  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<Page>("settings-page", (event) => setPage(event.payload));
    return () => void unlisten.then((off) => off());
  }, []);

  // A theme chosen in the welcome window: shown here too, or the next save would undo it.
  useEffect(() => {
    const unlisten = getCurrentWebviewWindow().listen<string>("theme-chosen", (event) =>
      setData((current) => current && { ...current, theme: event.payload }),
    );
    return () => void unlisten.then((off) => off());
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
          auto_hide: monitor.auto_hide,
          media_glow: monitor.media_glow,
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

  const updateMonitor = (id: string, patch: Partial<SettingsMonitor>) => {
    const monitors = data.monitors.map((monitor) => (monitor.id === id ? { ...monitor, ...patch } : monitor));
    const first = monitors.find((monitor) => monitor.primary);
    change({
      ...data,
      // A monitor that follows the first one shows its settings at once (`Config::monitor_for`).
      monitors: monitors.map((monitor) =>
        monitor.same_as_primary && first
          ? {
              ...monitor,
              auto_hide: first.auto_hide,
              media_glow: first.media_glow,
              windows_scope: first.windows_scope,
              elements: first.elements,
              max_apps: first.max_apps,
            }
          : monitor,
      ),
    });
  };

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

  /** Creates a theme from the look in force, switches to it and opens its editor. */
  const createTheme = async () => {
    try {
      // A copy of the theme in use (whole, even what the editor does not show).
      const base = await invoke<Record<string, string>>("theme_variables", { name: data.theme });
      const name = await invoke<string>("create_theme", {
        name: newName.trim() || t("settings.themeDefaultName"),
        variables: { ...base, ...currentLook() },
      });
      const fresh = await invoke<SettingsData>("get_settings");
      change({ ...fresh, theme: name });
      setNaming(false);
      setNewName("");
      setEditing(true);
    } catch (err) {
      setNotice(null);
      setError(t("settings.themeCreateError", { error: String(err) }));
    }
  };

  /** Deletes the theme in use and goes back to the built-in look. */
  const deleteTheme = async () => {
    try {
      await invoke("delete_theme", { name: data.theme });
      const fresh = await invoke<SettingsData>("get_settings");
      change({ ...fresh, theme: "default" });
      setEditing(false);
    } catch (err) {
      setNotice(null);
      setError(t("settings.themeDeleteError", { error: String(err) }));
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

  // The default look and the shipped themes have no file of the user to edit or export.
  const locked = data.theme === "default" || data.read_only_themes.includes(data.theme);
  const monitorIndex = data.monitors.findIndex((monitor) => page === `monitor:${monitor.id}`);
  const current = monitorIndex >= 0 ? data.monitors[monitorIndex] : null;
  // Widgets live on the main monitor for now (the landscape one).
  const primary = data.monitors.find((monitor) => monitor.primary) ?? null;

  return (
    <div className={styles.window}>
      <nav className={styles.sidebar} aria-label={t("settings.title")}>
        <h1 className={styles.brand}>{t("settings.title")}</h1>
        <NavItem tone="gray" icon={<GeneralIcon />} active={page === "general"} onClick={() => setPage("general")}>
          {t("settings.nav.general")}
        </NavItem>
        <NavItem tone="purple" icon={<AppearanceIcon />} active={page === "appearance"} onClick={() => setPage("appearance")}>
          {t("settings.nav.appearance")}
        </NavItem>
        <NavItem tone="green" icon={<WallpaperIcon />} active={page === "wallpapers"} onClick={() => setPage("wallpapers")}>
          {t("settings.nav.wallpapers")}
        </NavItem>
        <NavItem tone="orange" icon={<WidgetsIcon />} active={page === "widgets"} onClick={() => setPage("widgets")}>
          {t("settings.nav.widgets")}
        </NavItem>
        <p className={styles.navGroup}>{t("settings.nav.monitors")}</p>
        {data.monitors.map((monitor, index) => (
          <NavItem
            key={monitor.id}
            tone="blue"
            icon={<MonitorIcon />}
            active={page === `monitor:${monitor.id}`}
            onClick={() => setPage(`monitor:${monitor.id}`)}
            meta={t(`settings.orientation.${monitor.orientation}`)}
          >
            {t("settings.monitor", { number: index + 1 })}
          </NavItem>
        ))}
      </nav>

      <main key={page} className={styles.content}>
        {error && <p className={styles.error}>{error}</p>}
        {notice && <p className={styles.notice}>{notice}</p>}

        {page === "general" && (
          <Page title={t("settings.nav.general")} bare>
            {/* One card per subject: how WindDock behaves, its version, help, removal. */}
            <div className={styles.cards}>
              <Card>
                <Field label={t("settings.language")}>
                  <Select value={data.language} onChange={(event) => change({ ...data, language: event.target.value })}>
                    {LANGUAGES.map((language) => (
                      <option key={language} value={language}>
                        {t(`settings.languages.${language}`)}
                      </option>
                    ))}
                  </Select>
                </Field>
                <Field
                  as="div"
                  label={t("settings.hideNativeTaskbar")}
                  hint={t("settings.hideNativeTaskbarHint", { keys: t("welcome.rescue") })}
                >
                  <Switch
                    checked={data.hide_native_taskbar}
                    label={t("settings.hideNativeTaskbar")}
                    onChange={(checked) => change({ ...data, hide_native_taskbar: checked })}
                  />
                </Field>
                <StartupSetting />
              </Card>
              <Card>
                <UpdatesSection />
              </Card>
              <Card>
                <Field as="div" label={t("settings.welcomeTour")}>
                  <Button onClick={() => void invoke("open_welcome")}>{t("settings.show")}</Button>
                </Field>
                <Field as="div" label={t("settings.configFolder")}>
                  <Button onClick={() => void invoke("open_config_folder")}>{t("settings.openAction")}</Button>
                </Field>
                <BugReportSection />
              </Card>
              <Card>
                <UninstallSetting />
              </Card>
            </div>
          </Page>
        )}

        {page === "appearance" && (
          <Page title={t("settings.nav.appearance")} bare>
            <ThemeGallery
              themes={data.themes}
              readOnly={data.read_only_themes}
              selected={data.theme}
              onSelect={(theme) => {
                setEditing(false);
                change({ ...data, theme });
              }}
              onCreate={() => setNaming(true)}
            />
            <div className={styles.toolbar}>
              <Button
                disabled={locked}
                title={locked ? t("settings.themeEditShipped") : undefined}
                onClick={() => setEditing(!editing)}
              >
                {editing ? t("settings.themeEditDone") : t("settings.themeEdit")}
              </Button>
              <Button onClick={() => void importTheme()}>{t("settings.themeImport")}</Button>
              <Button
                disabled={locked}
                title={locked ? t("settings.themeExportShipped") : undefined}
                onClick={() => void exportTheme()}
              >
                {t("settings.themeExport")}
              </Button>
            </div>
            {naming && (
              <div className={styles.toolbar}>
                <TextInput
                  autoFocus
                  value={newName}
                  maxLength={40}
                  placeholder={t("settings.themeDefaultName")}
                  aria-label={t("settings.themeName")}
                  onChange={(event) => setNewName(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") void createTheme();
                  }}
                />
                <Button onClick={() => void createTheme()}>{t("settings.themeCreateConfirm")}</Button>
                <Button onClick={() => setNaming(false)}>{t("settings.cancel")}</Button>
              </div>
            )}
            {editing && !locked && (
              <div className={styles.editorCard}>
                <Card>
                  <ThemeEditor name={data.theme} onDelete={() => void deleteTheme()} />
                </Card>
              </div>
            )}
          </Page>
        )}

        {page === "wallpapers" && (
          <Page title={t("settings.nav.wallpapers")} bare>
            <WallpapersSection monitors={data.monitors} />
          </Page>
        )}

        {page === "widgets" && primary && (
          <Page title={t("settings.nav.widgets")} meta={t("settings.widgets.primaryOnly")}>
            <WidgetsSection monitorId={primary.id} />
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

type Tone = "gray" | "blue" | "purple" | "green" | "orange";

function NavItem({
  active,
  tone,
  icon,
  meta,
  children,
  onClick,
}: {
  active: boolean;
  tone: Tone;
  icon: React.ReactNode;
  meta?: string;
  children: React.ReactNode;
  onClick: () => void;
}) {
  return (
    <button type="button" className={styles.navItem} data-active={active || undefined} onClick={onClick}>
      <span className={styles.navIcon} data-tone={tone}>
        {icon}
      </span>
      <span className={styles.navLabel}>{children}</span>
      {meta && <span className={styles.navMeta}>{meta}</span>}
    </button>
  );
}

function Page({
  title,
  meta,
  bare,
  children,
}: {
  title: string;
  meta?: string;
  /** The page lays out its own blocks (the theme gallery). */
  bare?: boolean;
  children: React.ReactNode;
}) {
  return (
    <section>
      <h2 className={styles.pageTitle}>
        {title}
        {meta && <span className={styles.meta}>{meta}</span>}
      </h2>
      {bare ? children : <Card>{children}</Card>}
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
    <Page title={title} meta={monitor.primary ? `${meta} · ${t("settings.primary")}` : meta} bare>
      <MonitorPreview monitor={monitor} />
      <Card>
        <Field as="div" label={t("settings.barEnabled")}>
          <Switch
            checked={monitor.enabled}
            label={t("settings.barEnabled")}
            onChange={(checked) => onChange({ enabled: checked })}
          />
        </Field>

        {!monitor.primary && (
          <Field as="div" label={t("settings.differentFromFirst")}>
            <Switch
              checked={!monitor.same_as_primary}
              label={t("settings.differentFromFirst")}
              onChange={(different) => onChange({ same_as_primary: !different })}
            />
          </Field>
        )}

        {monitor.same_as_primary ? (
          <p className={styles.note}>{t("settings.followsFirst")}</p>
        ) : (
          <>
            <Field as="div" label={t("settings.autoHide")}>
              <Switch
                checked={monitor.auto_hide}
                label={t("settings.autoHide")}
                onChange={(checked) => onChange({ auto_hide: checked })}
              />
            </Field>
            {monitor.auto_hide && <p className={styles.note}>{t("settings.autoHideHint")}</p>}
            {shown.includes("media") && (
              <Field as="div" label={t("settings.mediaGlow")}>
                <Switch
                  checked={monitor.media_glow}
                  label={t("settings.mediaGlow")}
                  onChange={(checked) => onChange({ media_glow: checked })}
                />
              </Field>
            )}
            <Field label={t("settings.windowsScope")}>
              <Select
                value={monitor.windows_scope}
                onChange={(event) => onChange({ windows_scope: event.target.value as SettingsMonitor["windows_scope"] })}
              >
                <option value="all">{t("settings.scope.all")}</option>
                <option value="monitor">{t("settings.scope.monitor")}</option>
              </Select>
            </Field>
            <Field label={t("settings.maxApps")}>
              <NumberInput
                min={1}
                max={30}
                value={monitor.max_apps}
                onChange={(event) => onChange({ max_apps: Math.min(30, Math.max(1, Number(event.target.value) || 1)) })}
              />
            </Field>

            <h3 className={styles.subTitle}>{t("settings.elements")}</h3>
            <ul className={styles.list}>
              {shown.map((element, index) => (
                <li key={element} className={styles.item}>
                  <span className={styles.itemName}>{t(`settings.element.${element}`)}</span>
                  <Button
                    size="small"
                    disabled={index === 0}
                    aria-label={t("settings.moveUp")}
                    title={t("settings.moveUp")}
                    onClick={() => move(index, -1)}
                  >
                    ↑
                  </Button>
                  <Button
                    size="small"
                    disabled={index === shown.length - 1}
                    aria-label={t("settings.moveDown")}
                    title={t("settings.moveDown")}
                    onClick={() => move(index, 1)}
                  >
                    ↓
                  </Button>
                  <Button
                    size="small"
                    aria-label={t("settings.remove")}
                    title={t("settings.remove")}
                    onClick={() => onChange({ elements: shown.filter((other) => other !== element) })}
                  >
                    ✕
                  </Button>
                </li>
              ))}
              {shown.length === 0 && <li className={styles.empty}>{t("settings.noElement")}</li>}
            </ul>
            {hidden.length > 0 && (
              <div className={styles.add}>
                {hidden.map((element) => (
                  <Button key={element} onClick={() => onChange({ elements: [...shown, element] })}>
                    + {t(`settings.element.${element}`)}
                  </Button>
                ))}
              </div>
            )}
          </>
        )}
      </Card>
    </Page>
  );
}
