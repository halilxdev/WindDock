# Architecture (état réel du code)

Voir « Architecture cible » dans [`AGENTS.md`](../AGENTS.md) pour ce qui reste à venir.

## Backend Rust (`src-tauri/src/`)

| Module | Rôle |
|---|---|
| `lib.rs` | Assemble l'app : état partagé, commande `bar_context`, démarrage (`bars::reconcile`), veille des changements d'écran, gestion de la sortie |
| `monitors.rs` | `list()` : écrans (id stable `display1`, position, taille, échelle DPI, orientation). `watch_display_changes()` : fenêtre cachée qui reçoit `WM_DISPLAYCHANGE` |
| `bars.rs` | `reconcile()` : une fenêtre `bar-<id>` par écran activé (crée, replace, supprime). `BarContext` envoyé au front. `schedule_reconcile()` : anti-rebond 600 ms, exécuté sur le thread principal. `start_dock_drag()` : glissement horizontal du dock (voir plus bas) |
| `dock_target.rs` | Fenêtre `dock-target`, créée cachée : cadre discret qui marque la place du dock centré pendant un glissement (`show(rect)` / `show(None)`) |
| `appbar.rs` | Réservation d'espace (`ABM_NEW`/`SETPOS`/`REMOVE`) en bas d'un écran, juste au-dessus de sa barre native (`Shell_TrayWnd` / `Shell_SecondaryTrayWnd`) ; placement par `SetWindowPos` |
| `fullscreen.rs` | Cache la barre d'un écran tant qu'une fenêtre le couvre entièrement (vidéo, jeu), la remet ensuite |
| `bluetooth.rs` | Radio Bluetooth, appareils associés (connecté, batterie) via SetupAPI |
| `network.rs` | Connexion active, réseaux Wi-Fi, connexion / déconnexion ; `network_link` (connexion en cours, sans balayage) pour l'icône du dock. Un changement depuis nos panneaux émet `radios-changed` |
| `radios.rs`, `winrt.rs` | Radios Windows (on / off) ; `blocking` exécute un appel bloquant hors du thread principal |
| `keyhook.rs` | Touche Windows seule = pop-up Démarrer de WindDock. Le hook clavier tourne dans un processus auxiliaire (ce même exécutable lancé avec `--key-helper <pid>`, sans fenêtre, qui quitte avec l'app) ; il prévient l'app par un événement nommé `Local\WindDock.WindowsKey.<pid>`. Commande `open_notification_center` : envoie Win+N avec la marque des touches de WindDock (le hook les laisse passer) |
| `start_menu.rs` | Menu Démarrer : liste des apps (AppsFolder, thread STA, plus les programmes installés sans raccourci, registre en lecture seule), actions d'alimentation (liste fixe) |
| `tabs.rs` | Nombre d'onglets d'une fenêtre (navigateurs, Explorateur, Terminal, Bloc-notes) par UI Automation, sur un fil à part, sans jamais lire le contenu des pages ; commande `window_tabs` |
| `hover_preview.rs` | Aperçu au survol d'une appli du dock : fenêtre à part, jamais active (`hover-preview`), images des fenêtres via `shots.rs`, ou seulement son nom si elle n'a pas de fenêtre, fermée par un fil qui surveille le curseur ; commandes `show_hover_preview`, `hide_hover_preview`, `hover_request` |
| `media.rs` | Lecteur média : session média de Windows (`Windows.Media.Control`), titre, artiste, pochette (data URL envoyée seulement quand la piste change), précédent / lecture-pause / suivant ; commandes `media_state`, `media_control` |
| `usage.rs` | Applis les plus utilisées : compte une ouverture quand une appli obtient sa première fenêtre (appelé par `window_tracker`), `usage.json` à côté de `config.json`, commande `frequent_apps` |
| `attention.rs` | Fenêtres qui réclament l'attention (bouton de la barre de Windows qui clignote), entendues par un hook shell (`RegisterShellHookWindow`) et retenues jusqu'à ce qu'elles passent au premier plan ; `window_tracker` en fait le champ `attention`. Test manuel : `cargo test attention -- --ignored` |
| `audio.rs` | Volume maître du périphérique de lecture par défaut (Core Audio) : `get_volume`, `set_volume`, `set_muted` ; un changement par nos commandes émet `volume-changed`, le dock relit sinon toutes les 2 s |
| `popups.rs` | Fenêtre `popup` unique (créée cachée au démarrage) : `toggle_popup` la place au-dessus du bouton cliqué (d'un dock ou d'un widget, voir `widgets::geometry`), `popup_request`, `hide_popup`. Se ferme par `ShowWindow(SW_HIDE)` |
| `power.rs` | Batterie d'un portable (`GetSystemPowerStatus`) : `battery_state`, rien sans batterie ; lue toutes les 10 s par la section système |
| `popup_guard.rs` | Thread de surveillance : clic hors du pop-up ou Échap le ferme (indépendant du focus) |
| `native_taskbar.rs` | Barre native Windows : `apply` (masque ou restaure selon `hide_native_taskbar`), `restore` (idempotent), raccourci d'urgence `Ctrl+Alt+Shift+F12`, panic hook, re-masquage toutes les 500 ms, processus gardien (`--restore-taskbar-after <pid>`, `run_if_watchdog`) |
| `autostart.rs` | « Lancer au démarrage de Windows » : valeur `WindDock` de `HKCU\…\CurrentVersion\Run` (exe entre guillemets), suit `start_with_windows` de `config.json` au démarrage et à chaque changement, en build release seulement (`apply`, `is_active`) |
| `hang_guard.rs` | Garde anti-blocage : signe de vie du fil principal chaque seconde ; après 10 s sans réponse, barre native réaffichée et ligne au journal ; réglage réappliqué au retour |
| `lifecycle.rs` | Cycle de vie de l'appli installée : `--quit` (demandé par les hooks NSIS `src-tauri/windows/hooks.nsh`) fait quitter l'appli en cours par l'événement `Local\WindDock.Quit`, ce qui restaure la barre native ; une seule appli par session (mutex `Local\WindDock.Instance` : un second lancement fait ouvrir les réglages à l'appli en cours par l'événement `Local\WindDock.Show`, puis quitte ; noms `.Dev.` en développement) ; commandes `lifecycle_state`, `set_start_with_windows`, `start_uninstall` (lance `uninstall.exe` à côté de l'exe puis quitte) ; affichées par `settings/LifecycleSection.tsx` |
| `backdrop.rs` | Flou Windows (acrylique, `SetWindowCompositionAttribute`) derrière l'écran Démarrer plein écran seulement |
| `glass.rs` | Flou derrière le dock et les widgets (`Windows.UI.Composition`, `CreateHostBackdropBrush`, découpe arrondie) : la page envoie la forme de son verre (`set_glass`, hook `src/ui/useGlass.ts`) et la suit image par image pendant les animations ; bord net, ou fondu par 12 copies empilées ; un dock caché d'un thème `--bar-glass-over-apps: off` n'a pas de flou si une fenêtre est dessous (`window_tracker::any_window_over`, revu à chaque `windows-changed`) ; coupé avec les effets de transparence de Windows (événement `glass-changed`) |
| `shots.rs` | Images des fenêtres (Démarrer, aperçu au survol) : `capture_window` (`PrintWindow`, réduite par GDI, PNG en data URL), affichées par `WindowShot.tsx` et rafraîchies chaque seconde |
| `widgets.rs` | Widgets (écran principal) : **une** fenêtre `widget-panel-<id>` sur la ligne du dock pour tous les widgets actifs (météo, système, batteries, minuteur), suit l'affichage du dock (`follow_dock`), place que le dock lui laisse quand elle est collée à un côté (`stuck_room`, `bars::refresh_place`), glissement horizontal (`start_widget_drag`, position dans `config.json`), version compacte selon la largeur de l'écran et le nombre de widgets, `widget_context`, `set_widget_width`, `get_widgets`, `save_widgets`, `save_weather_widget` |
| `wallpaper.rs` | Fond d'écran de l'écran d'une fenêtre (`IDesktopWallpaper`, thread STA) : image en data URL (30 Mo au plus) ou couleur du bureau, clé de changement sans le chemin ; commande `wallpaper`, utilisée par les thèmes adaptatifs |
| `system_stats.rs` | Processeur (`GetSystemTimes`, entre deux lectures) et mémoire (`GlobalMemoryStatusEx`) : commande `system_stats`, lue par le widget Système tant que le dock est affiché |
| `welcome.rs` | Fenêtre de bienvenue (label `welcome`) : au premier démarrage (`welcome_shown` de la config), puis depuis les réglages |
| `theme.rs` | Langue et thème : lit `language` / `theme` de `config.json`, les thèmes fournis (`src/themes/`, embarqués, en lecture seule) et `themes/<nom>.json` de l'utilisateur, commande `ui_settings`, événement `ui-settings` (envoyé à chaque changement de config ou de thème), barre de titre claire ou sombre (`--color-scheme`) |
| `config_issues.rs` | Problèmes de `config.json` / du thème : `report` (enregistre ou efface), commande `config_issues`, événement `config-issues` ; le dock affiche un bouton d'avertissement tant qu'il y en a |
| `updates.rs` | Mises à jour (plugin officiel `tauri-plugin-updater`, voir `docs/RELEASE.md`) : vérification automatique (versions release seulement, 1 min après le démarrage puis toutes les 6 h ; aucune tant que la clé publique de `tauri.conf.json` est le texte provisoire), commandes `update_status`, `check_for_update`, `install_update` (seulement sur clic : téléchargement signé, événement `update-progress`, puis installeur NSIS passif qui relance l'app) ; événement `update-status`. Avant de quitter pour l'installeur, `before_exit` restaure la barre native et libère les AppBars (`process::exit` saute `RunEvent::ExitRequested`) |
| `settings.rs` | Fenêtre de réglages : `open_settings` (crée ou ramène la fenêtre `settings`, sur la page demandée : `widgets`, depuis le widget météo et ses prévisions), `get_settings`, `save_settings` (fusionne les champs édités dans une lecture fraîche de `config.json`) |
| `file_dialog.rs` | Boîtes « Ouvrir » / « Enregistrer sous » de Windows (`pick_open`, `pick_save`), pour importer et exporter des thèmes |
| `shell.rs` | Démarrer (`open_start_menu`), Recherche (`open_search`), `open_target` (liste blanche : pages `ms-settings:` et page « nouveau ticket » du dépôt pré-remplie), `launch_app` |
| `bug_report.rs` | « Signaler un bug » : macro `log_error!` (écrit sur stderr comme avant et garde les 200 dernières lignes en mémoire ; `log_info!` pour les événements ; chaque ligne est aussi ajoutée à `%LOCALAPPDATA%\com.winddock.app\winddock.log`, avec rotation à 512 Ko), commande `bug_report_info` (version, Windows lu en lecture seule dans le registre, journal récent) ; dossier utilisateur, nom d'utilisateur et nom de l'ordinateur remplacés avant l'envoi au front |
| `window_tracker.rs` | Fenêtres ouvertes : `EnumWindows` + filtres (visible, sans propriétaire, pas `WS_EX_TOOLWINDOW` sauf `WS_EX_APPWINDOW`, non « cloaked », titre non vide, pas nos fenêtres), écran de chaque fenêtre (`MonitorFromWindow`), ordre stable, mises à jour par `SetWinEventHook`. Commandes `list_windows`, `activate_window` (premier plan / réduire / restaurer), `close_window` ; événement `windows-changed`. Chaque fenêtre porte `aumid` et `exe` (identité de l'app) ; « active » = dernière fenêtre au premier plan qui n'est pas la nôtre |
| `icons.rs` | Icône exe ou fenêtre → PNG → data URL, cache par clé. Commande `get_icon` |
| `config.rs` | `config.json` : par écran `enabled`, `position`, `windows_scope`, `elements`, `pinned`, `app_order`, `max_apps`. `Config::write` (utilisé par `set_apps`) (défauts selon l'orientation). `Config::read` (fichier absent = défauts, invalide = erreur) et `Config::watch` (veille du dossier avec `notify`) |

## Flux

1. Au démarrage, à chaque changement d'écran et à chaque modification de `config.json` : `reconcile` lit la config et les écrans, puis crée/replace/supprime les barres.
2. Chaque barre appelle la commande `bar_context` au chargement et écoute l'événement `bar-context` (`src/bar/useBarContext.ts`).
3. Les fenêtres : `useWindows` (liste + événement `windows-changed`), `WindowsList` (boutons de l'écran de la barre), `useIcon` (une requête `get_icon` par clé pour toute la session).
4. Le dock flotte : `useContentWidth` mesure sa largeur et appelle `set_bar_width`, `bars.rs` recentre et redimensionne la fenêtre (coins arrondis par `SetWindowRgn`).
5. `src/bar/Bar.tsx` affiche un emplacement par élément ; l'orientation (`data-orientation`) choisit les variables CSS de gabarit.

## Config par écran

Fichier : `%APPDATA%\com.winddock.app\config.json` (rechargé à chaud : toute modification du fichier met les barres à jour, sans redémarrer ; si le fichier est invalide, la dernière config valide est conservée et l'erreur part dans les logs, l'affichage traduit viendra avec l'i18n).

```json
{ "monitors": { "display2": { "enabled": true, "windows_scope": "all", "elements": ["start", "windows", "clock"] } } }
```

`display1`, `display2`… = nom d'écran Windows nettoyé. Écran absent de la config : barre activée, éléments par défaut selon l'orientation.

## Front (`src/`)

- `main.tsx` : une seule page pour toutes les fenêtres ; le label `popup` affiche `popup/Popup`, les autres `bar/Bar`.
- `bar/Bar.tsx` : les éléments de la barre, séparés par des lignes verticales. `bar/sections.tsx` : Démarrer (la recherche se fait dans le pop-up Démarrer), système (anneaux de batterie Bluetooth au-dessus des boutons Wi-Fi / Bluetooth / Volume). `bar/AppsList.tsx` + `bar/apps.ts` : regroupement des fenêtres par app, épinglées, ordre, glisser-déposer, bouton « plus ». `bar/icons.tsx` : icônes SVG. `bar/BarButton.tsx` : bouton verre.
- `popup/` : `Popup` (reçoit le contenu demandé), `AppMenu` (clic droit sur une appli), `DockMenu` (clic droit ailleurs sur le dock ou le widget : Gestionnaire des tâches, réglages), `OverflowList` (apps au-delà de `max_apps`), `StartScreen` (Démarrer plein écran : recherche, fenêtres ouvertes avec miniatures, actions), `SearchMenu` (aussi intégré à `StartScreen` ; `settingsSearch.ts` : pages `ms-settings:` trouvées par leur nom ou leurs mots traduits, listées après les applis), `VolumePanel`, `BluetoothPanel`, `NetworkPanel` (+ `Switch`, `usePolled`), `CalendarPanel` (clic sur l'horloge, `bar/useNow.ts` partagé avec elle), `ForecastPanel` (clic sur le widget météo, données de `widgets/weather.ts`).
- Ordre des apps : `bar/order.ts` (logique pure, commune au dock et au Démarrer), `ui/useSlide.ts` (animation de glissement partagée), `popup/useGridReorder.ts` (glisser-déposer des épinglées du Démarrer, sur plusieurs lignes).
- `widgets/` : `WidgetPanel` (la fenêtre : verre, glissement, une section par widget actif), `WeatherSection`, `SystemMeters` (deux anneaux, clic : Gestionnaire des tâches), `Batteries` (un anneau par batterie, mêmes commandes que le dock, clic : panneau Bluetooth), `FocusTimer` + `useFocusTimer` (séance gardée dans le `localStorage` de la page, son produit par WebAudio).
- Changement de thème rapide : `popup/ThemeSwatches.tsx` dans le menu du dock (`get_settings` puis `choose_theme`) ; les variables de chaque thème viennent de `ui/useThemeVariables.ts`, partagé avec la galerie des réglages.
- Thèmes adaptatifs : `ui/useAdaptiveLook.ts` (dock et widgets, revu toutes les 15 s) + `ui/palette.ts` (fonctions pures : couleurs tirées du fond d'écran, ou de l'heure pour « Horizon »).
- `i18n/` : `fr.json`, `en.json` (langue de Windows).

- `useUiSettings.ts` (appelé par `main.tsx` pour chaque fenêtre) : applique la langue (`i18n.changeLanguage`) et les variables CSS du thème sur la racine.
- `settings/Settings.tsx` : fenêtre de réglages avec barre latérale (Général, Apparence, un écran par page) ; `main.tsx` l'affiche pour le label `settings`.
- `settings/MiniDock.tsx` : dock miniature dessiné avec les styles du vrai dock, pour les cartes de la galerie de thèmes, l'écran de bienvenue et l'aperçu des pages d'écran (`settings/MonitorPreview.tsx`).
- `settings/BugReportSection.tsx` + `settings/bugReport.ts` (page Général) : l'utilisateur relit et modifie le rapport (titre, description, étapes, système, journal seulement s'il active l'option), puis `open_target` ouvre la page GitHub `issues/new` pré-remplie (URL < 7000 caractères : les lignes de journal les plus anciennes sont coupées d'abord). Rien n'est envoyé automatiquement. Modèle : `.github/ISSUE_TEMPLATE/bug_report.md`.
- `styles/tokens.css` : variables de design en trois niveaux ; `styles/global.css` : styles de base. `ui/` : composants communs (`Button`, `Switch`, `Slider`, `Field`, `Card`). Voir `docs/DESIGN.md`.
- `src/bar/devices.tsx` : icône par type d'appareil Bluetooth et niveau de batterie (`good|medium|low`), partagés par le dock et le pop-up Bluetooth.
- `src-tauri/src/autohide.rs` : thread qui lit le curseur (50 ms) pour les écrans dont `auto_hide` est vrai : affiche le dock au contact du bord bas, le range après 450 ms hors de la zone ; ne fait rien si `fullscreen::is_covered`. `bars.rs` garde l'état (`revealed`, `registered`) : un dock caché n'est pas une AppBar et `apply_layout` le place sans l'afficher.
- Glissement du dock : chaque séparateur du dock est une poignée (`Bar.tsx`, curseur `grab`). Au `pointerdown`, la page appelle `start_dock_drag` ; un thread de `bars.rs` (`drag_loop`) lit le curseur (`GetCursorPos`) et le bouton gauche (`GetAsyncKeyState`) toutes les 8 ms, déplace la fenêtre par `SetWindowPos` (`Drag::place`, qui met aussi à jour `targets` pour que `keep_in_place` ne s'y oppose pas) et laisse le dock glisser au centre quand il approche du milieu (`MAGNET_LOGICAL`, avec hystérésis). Au relâchement, il finit en douceur (`SETTLE_TAU`, borné à `SETTLE_MAX_MS`), puis écrit `dock_offset` dans `config.json` (`save_dock_offset`) et envoie `dock-drag-end` à la barre. `autohide.rs` ne range jamais un dock en cours de glissement (`bars::is_dragging`). Pendant le glissement, un cadre très discret marque la place du dock centré (`dock_target.rs`, fenêtre `dock-target` posée sur `dock_rect(…, 0.0)`, cachée dès que le dock s'aimante et à la fin du glissement) : il ne peut pas être dessiné par la page du dock, dont la fenêtre est découpée à sa taille.
- `native_taskbar.rs` : en plus du `SW_HIDE`, passe la barre native en « masquer automatiquement » (`ABM_SETSTATE`) pour libérer sa bande réservée ; l'état d'origine est transmis au gardien.

## Mises à jour (`src/update/`)

- `update/useUpdate.ts` : `useUpdateStatus` (commande `update_status` + événement `update-status`), `useUpdateInstall` (lance `install_update`, suit `update-progress`).
- `update/UpdateDetails.tsx` : version, date, notes, bouton « Installer et redémarrer » et progression, partagé par le pop-up `update` (`popup/UpdatePanel.tsx`, ouvert par `bar/UpdateButton.tsx`, visible sur le dock seulement quand une version attend) et la page Général des réglages (`settings/UpdatesSection.tsx`, version actuelle et « Rechercher des mises à jour »).
- Release : `.github/workflows/release.yml` (tag `v*`, `tauri-action`, brouillon) avec `src-tauri/tauri.release.conf.json` (`createUpdaterArtifacts`, cible NSIS), hors de `tauri.conf.json` pour qu'un build local marche sans clé.
