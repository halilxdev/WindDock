# Décisions

Journal append-only : date, décision, pourquoi.

## 2026-12-04 : le repo est la seule source de vérité
Instructions, contexte, tâches et docs vivent dans des `.md` du repo. Aucune mémoire d'outil, projet cloud ni instructions de compte.
**Pourquoi** : le projet utilise plusieurs modèles/agents IA ; le repo garantit un contexte identique et versionné pour tous.

## 2026-12-04 : `AGENTS.md` unique, `CLAUDE.md` en simple import
`CLAUDE.md` contient `@AGENTS.md`. **Pourquoi** : Claude Code lit `CLAUDE.md`, d'autres agents lisent `AGENTS.md` ; un seul texte évite les divergences.

## 2026-12-04 : l'étape finale est un Install Wizard grand public
Le produit se livre via un assistant d'installation NSIS le plus simple possible pour les utilisateurs de Windows 11 (un `.exe`, quelques clics, installation par utilisateur sans droits admin). Ajouté comme étape 8 de la roadmap.

## 2026-12-04 : étape 3, choix techniques
- **Dépendance ajoutée : `png`** (encodage des icônes HICON → PNG). Base64 écrit à la main (15 lignes) pour ne pas ajouter de crate.
- **Icônes** : icône de l'exécutable en priorité, icône propre à la fenêtre pour les apps UWP (toutes hébergées par `ApplicationFrameHost.exe`). Le front demande chaque icône une seule fois (`get_icon`), la liste de fenêtres ne transporte que des clés.
- **Ordre stable** : les boutons gardent l'ordre d'apparition, ils ne se réordonnent pas quand le focus change (`EnumWindows` renvoie l'ordre Z).
- **Barres non activantes** (`WS_EX_NOACTIVATE`) : un clic sur la barre ne vole pas le focus, sinon « cliquer la fenêtre active la réduit » ne marcherait jamais.
- **Défaut portrait** : `windows` est maintenant aussi dans les éléments par défaut du portrait (sinon la fonction centrale de la barre est invisible) ; l'utilisateur le retire par écran dans `config.json`.
- **Vite** : `optimizeDeps.include` pour les modules `@tauri-apps/api/*`. Un module découvert tard faisait ré-optimiser Vite en cours de session (504 « Outdated Optimize Dep ») et les barres restaient vides.

## 2026-12-04 : le contexte d'une barre est envoyé à CETTE barre (`emit_to`)
Bug : `emit` diffuse à toutes les fenêtres, donc la dernière barre mise à jour écrasait le contexte des autres (une config `display2` n'avait aucun effet visible). Correctif : `emit_to(label, …)` côté Rust, et filtre `monitor_id` côté front. Emplacements d'éléments rendus bien visibles (fond et bordure plus contrastés) pour pouvoir tester la config sans contenu réel. Piège : l'ordre des noms d'écran Windows (`display1`, `display2`) ne suit pas forcément « principal d'abord » : l'écran principal peut être `display2`.

## 2026-12-04 : rechargement à chaud de `config.json` dès l'étape 2
À la demande du mainteneur, sans attendre l'étape 6. Le dossier de config est surveillé avec `notify` (nouvelle dépendance, déjà prévue dans la stack) : un changement relance `reconcile` (anti-rebond 600 ms). Config invalide : on garde la dernière config valide (règle du projet), l'erreur est écrite dans les logs ; l'erreur traduite à l'écran viendra avec l'i18n (étape 4/6). Le dossier de config est créé au démarrage s'il manque.

## 2026-12-04 : les barres existantes sont remises en place après un changement d'écran
Bug du test `Win+P` : une barre déjà existante remontait de 48 px (écart avec la barre native) et y restait, alors que les barres recréées étaient justes. Mesuré (échantillonnage 100 ms) : la barre est bien placée puis déplacée ~90 ms plus tard, quand l'ensemble des AppBar du shell change (une autre barre supprimée ou créée). Corrections : (1) `ABM_NEW` une seule fois à la création, ensuite seulement `ABM_SETPOS` (plus de `REMOVE`+`NEW` à chaque replacement) ; (2) `reconcile` supprime les barres en trop AVANT de replacer les autres ; (3) `keep_in_place` : sur `Moved`/`Resized`, si la fenêtre n'est pas sur son rectangle cible, on la remet (borné à 20 corrections / 2 s). Vérifié par mesure sur 4 bascules (PC seul, étendre, écran 2 seul, étendre).

## 2026-12-04 : barre configurable écran par écran (étape 2)
Orientation portrait : barre en bas, horizontale (option 1). Chaque barre a sa config : `enabled` et `elements`. Un écran portrait reçoit par défaut moins d'éléments. Une barre verticale sur le côté reste possible plus tard via `position`. L'étape 2 charge `config.json` au démarrage et à chaque changement d'écran ; le rechargement à chaud (`notify`) et l'assistant de réglages viennent à l'étape 6.

## 2026-12-04 : chaque tâche nomme son agent et son modèle
`TASKS.md` porte un champ « Responsable » (`harness / modèle`) par tâche, et `docs/STATE.md` le « Dernier agent ». **Pourquoi** : plusieurs harness et modèles interviennent (Claude Code, OpenCode, autres) ; on sait qui a fait quoi, et à qui attribuer un bug ou une régression.

## 2026-12-04 : compatibilité multi-harness (Claude Code, OpenCode, autres)
`AGENTS.md` est la référence (lu nativement par OpenCode et d'autres). `CLAUDE.md` l'importe pour Claude Code. `opencode.json` charge en plus `TASKS.md`, `docs/STATE.md` et `docs/DECISIONS.md`. Le skill `codeur-econome` est propre à Claude Code : `AGENTS.md` donne la version résumée pour les autres outils.

## 2026-12-04 : le projet s'appelle WindDock
Le nom de code provisoire « Vitre » est abandonné. **Pourquoi** : WindDock est le nom choisi à l'origine par le mainteneur.

## 2026-12-04 : barre pleine largeur, flush en bas (étape 1)
Pas de coins arrondis ni d'ombre pour l'instant : l'acrylique couvre toute la fenêtre rectangulaire, et une ombre hors fenêtre est impossible avec `shadow: false`. À réévaluer si on veut une barre flottante façon dock.

## 2026-12-04 : pas d'ABM_QUERYPOS, calage sur la barre native
On calcule le rectangle nous-mêmes (bord haut de la barre native via `ABM_GETTASKBARPOS`, sinon bas de l'écran) puis `ABM_NEW` + `ABM_SETPOS`. **Pourquoi** : `QUERYPOS` dépend d'un état caché du shell (AppBar fantômes) et décalait la barre. À l'étape 5, quand la barre native est masquée, le bas de l'écran suffira.

## 2026-12-04 : Mica par défaut (l'acrylique ne rend rien sur la machine de dev)
Mesuré par captures de pixels : `apply_acrylic` (DWM TRANSIENTWINDOW) et `apply_blur` (SWCA) = aplat gris sur Windows 11 build 26300 ; `apply_mica` = vrai effet (fond d'écran). On part sur Mica + couche CSS verre. À réévaluer : acrylique via `SetWindowCompositionAttribute` direct, ou test sur une autre build de Windows. Mica floute le fond d'écran, pas les fenêtres derrière la barre.

## 2026-12-04 : acrylique par `SetWindowCompositionAttribute`, appliquée après l'affichage (remplace la décision « Mica par défaut »)
Mica est opaque vis-à-vis des fenêtres, et `apply_acrylic`/`apply_blur` de `window-vibrancy` donnaient un aplat parce que l'effet était posé avant l'affichage. On appelle l'API directement (`backdrop.rs`) après `SetWindowPos`/affichage : transparence réelle vérifiée par captures. `window-vibrancy` reste pour Mica en option.

## Choix initiaux (cadrage du projet)
- **Tauri 2** (Rust + React/TS/Vite) : backend Win32 natif, UI web.
- **Installeur NSIS** : pas besoin de VBSCRIPT (contrairement au MSI).
- **Flou** : acrylique/Mica via `window-vibrancy` ; `backdrop-filter` CSS réservé aux menus/popups.
- **Une fenêtre Tauri par écran** (`bar-<monitor_id>`) pour gérer orientation et DPI différents.

## 2026-12-04 : dock flottant, toutes les fenêtres sur chaque barre, icônes Store
- **Dock flottant** (style macOS) : la fenêtre ne fait plus que la taille du dock (largeur = contenu mesuré par le front via `ResizeObserver` + commande `set_bar_width`, centrée sur l'écran, coins arrondis par `SetWindowRgn`). L'espace réservé aux fenêtres maximisées reste une bande pleine largeur (AppBar) : dock + marge dessous (10 px) + marge dessus (8 px). Les tailles sont dans `bars.rs` et dupliquées en variables CSS, elles viendront du thème à l'étape 6.
- **Option par écran `windows_scope`** : `"all"` (défaut : toutes les fenêtres sur chaque barre) ou `"monitor"` (seulement celles de l'écran de la barre). Remplace le filtrage par écran de l'étape 3.
- **Icônes Store** (Calculatrice, Pense-bête) : toutes tournent dans `ApplicationFrameHost.exe`. On lit l'`AppUserModelID` de la fenêtre (`SHGetPropertyStoreForWindow`) et on demande l'icône au shell (`IShellItemImageFactory`, 64 px, plus nette qu'avant). Clé d'icône = `AUMID
exe
hwnd:N`.
- Features `windows` ajoutées : `Win32_System_Com`, `Win32_System_Com_StructuredStorage`, `Win32_System_Variant`, `Win32_UI_Shell_PropertiesSystem` (pas de nouvelle crate).

## 2026-12-04 : retours sur le dock (barre de titre fantôme, coins, taille, Démarrer)
- **Barre de titre « Tauri App » derrière le dock** : les fenêtres de barre se retrouvaient avec `WS_CAPTION | WS_SYSMENU | MINIMIZEBOX | MAXIMIZEBOX` malgré `decorations(false)`, et Windows redessinait un cadre à l'activation. Correctif : `appbar::strip_frame` (retire ces bits) + `appbar::guard_frame` (hook `SetWindowSubclass` : `WM_NCPAINT` avalé, `WM_NCACTIVATE` transmis avec `lParam = -1`). Vérifié par capture, y compris après activation forcée.
- **Coins arrondis** : l'acrylique de l'API d'accent (`SetWindowCompositionAttribute`) ignore `SetWindowRgn` et remplit tout le rectangle de la fenêtre (carrés sombres autour des coins). Le flou est donc maintenant `DwmEnableBlurBehindWindow` avec une région arrondie (`backdrop::blur_region`, rappelée à chaque placement). L'ancien acrylique reste testable avec `WINDDOCK_BACKDROP=legacy`.
- **Dock agrandi** : 72 px de haut, rayon 24 px, icônes 40 px (portrait : 32 px). Valeurs dans `bars.rs` et `global.css`.
- **Bouton Démarrer** (`StartButton`, logo Windows en SVG `currentColor`) tout à gauche ; le clic envoie la touche Windows (`shell.rs`, `SendInput`). Pas encore de libellé accessible : il viendra avec l'i18n (étape 4).

## 2026-12-04 : refonte du dock (4 parties, pop-ups, apps épinglées)
- **Flou et coins** : le flou réel est l'acrylique de l'API d'accent (`SetWindowCompositionAttribute`, repris à la place de `DwmEnableBlurBehindWindow` qui ne floutait rien sur cette build : mesuré avec un motif de rayures). Il ignore `SetWindowRgn` mais suit l'arrondi natif de Windows 11 (`DWMWCP_ROUND`, 8 px). On cumule : arrondi natif (propre pour l'acrylique) + région de 22 px qui découpe le contenu. Sur le vrai fond d'écran, le coin est propre ; sur un fond à fort contraste, un très léger liseré d'acrylique reste visible entre les deux arrondis.
- **Hauteur par orientation** : 88 px en paysage, 68 px en portrait (icônes de même taille, donc plus serrées). Marges : 20 px sous le dock, 16 px au-dessus (réservées par l'AppBar : les fenêtres maximisées s'arrêtent là).
- **Les 4 parties = 4 éléments de `elements`** : `start` (Démarrer + Recherche, icône seule en portrait), `windows` (les apps), `widgets`, `system` (+ `clock`, non affichée par défaut). Un séparateur est dessiné entre deux éléments consécutifs. Défauts : paysage = start, windows, widgets, system ; portrait = sans widgets.
- **i18n** : ajout de `i18next` + `react-i18next` (déjà prévus dans la stack) ; langue = celle de Windows via `navigator.language` (fr sinon en). `config.json` ne gère pas encore `language`.
- **Apps** : une entrée par app (les fenêtres d'une même app sont regroupées). Identité = chemin de l'exe, ou AppUserModelID pour les apps du Store. Par écran dans `config.json` : `pinned` (apps épinglées), `app_order` (ordre, modifié par glisser-déposer au pointeur, sans API HTML5 de drag and drop que Tauri intercepte), `max_apps` (8 par défaut). Au-delà, un bouton « plus » ouvre la liste dans un pop-up. L'application écrit elle-même `config.json` (commande `set_apps`) ; les champs inconnus de cette version ne sont pas conservés à la réécriture.
- **Clic sur une app** : lance l'app si elle ne tourne pas, sinon met sa fenêtre au premier plan (en cyclant s'il y en a plusieurs), ou réduit l'unique fenêtre active. Comme cliquer une barre en fait la fenêtre au premier plan, « l'app active » est la dernière fenêtre au premier plan qui n'est pas la nôtre (`foreground_app`).
- **Pop-ups** : une seule fenêtre `popup`, créée cachée au démarrage, réutilisée par toutes les barres (`toggle_popup`). Contenu choisi par `kind` (`app-menu`, `apps-overflow`, d'autres suivront). Fermeture : Échap, perte du focus, ou nouveau clic sur le même bouton. Le focus est demandé 120 ms après l'ouverture, car la barre reprend le focus au relâchement du bouton de la souris.
- **Boutons système** : Wi-Fi, Bluetooth, Volume, Réglages ouvrent la page `ms-settings:` correspondante (commande `open_target`, liste blanche : `ms-settings:` et `https://claude.ai/`). Les vrais pop-ups (curseur de volume, liste Wi-Fi, appareils Bluetooth avec batterie) sont à faire, voir `TASKS.md`.
- **Usage de Claude** : pas fait. Il n'existe pas d'API publique et stable qui donne l'usage d'un abonnement claude.ai ; lire les transcripts locaux de Claude Code serait fragile et touche à des données personnelles. À décider avec le mainteneur (clé API Anthropic saisie dans les réglages, ou lien vers la page d'usage de claude.ai).
- **Menu Démarrer** : le personnaliser n'est pas possible sans modifier le registre (`TaskbarAl`, qui recentre la barre native et donc le menu), interdit par la règle n° 2. Le recréer est possible : fenêtre à nous qui liste les apps (dossier shell AppsFolder), avec recherche et boutons d'alimentation, ouverte au-dessus du bouton Démarrer. Prévu, pas encore fait. D'ici là le bouton envoie la touche Windows (menu natif, à gauche).

## 2026-12-04 : fermeture des pop-ups (menu clic droit qui ne se fermait pas)
- **Cause** : `place_window` affiche le pop-up avec `SetWindowPos(SWP_SHOWWINDOW)`, donc à l'insu de Tauri/tao. Tao croit la fenêtre toujours cachée et `hide()` ne fait alors rien : ni Échap, ni un clic sur une option, ni un clic ailleurs ne la fermaient.
- **Correction** : `popups::hide` cache la fenêtre avec un vrai `ShowWindow(SW_HIDE)` (`appbar::hide_window`). Un petit thread (`popup_guard.rs`) surveille en plus les boutons de la souris et la touche Échap tant que le pop-up est ouvert : un clic hors du pop-up ou Échap le ferme, sans dépendre du focus (la barre ne prend jamais le focus). Un compteur de génération arrête le thread dès que le pop-up se ferme ou qu'un autre s'ouvre.
- Le menu d'app ferme toujours le pop-up après l'action choisie, même si l'action échoue. Re-cliquer droit sur la même app ferme le menu (garde de 400 ms contre la réouverture), cliquer droit sur une autre l'ouvre à la place.

## 2026-12-04 : masquage des barres en plein écran (avancé depuis l'étape 7)
- Demande du mainteneur : une vidéo YouTube en plein écran laissait la barre affichée par-dessus. `fullscreen.rs` surveille la fenêtre au premier plan toutes les 250 ms. Si elle couvre entièrement l'écran d'une barre (hors bureau et barre native), cette barre (et le pop-up éventuel) est cachée, puis replacée quand la fenêtre redevient normale. Seul l'écran concerné est touché. Une fenêtre maximisée ne déclenche rien (elle s'arrête au-dessus de la barre grâce à l'AppBar). Quand une de nos fenêtres est au premier plan, on ne change rien.

## 2026-12-04 : un seul rayon de coins (8 px)
- Le flou acrylique de Windows suit l'arrondi natif de Windows 11 (8 px, non réglable) ; mon arrondi de 22 px ne découpait que le contenu, ce qui laissait deux fonds visibles dans les coins. Choix du mainteneur : un rayon unique de 8 px (`BAR_RADIUS_LOGICAL` dans `bars.rs` = `--bar-radius` dans `global.css`, et `--slot-radius` aligné). Pour des coins plus ronds il faudrait un autre rendu du flou (composition Windows.UI), pas fait.

## 2026-12-04 : rayon de 22 px conservé (annule le passage à 8 px)
- Le mainteneur trouve 8 px trop laid. Constat mesuré : le flou de Windows (flou simple, acrylique `SetWindowCompositionAttribute`, acrylique système de `window-vibrancy`) ignore `SetWindowRgn` (région bien appliquée, vérifiée par `GetWindowRgn`) et remplit tout le rectangle de la fenêtre ; il ne suit que l'arrondi natif de 8 px.
- Solution retenue : un seul rayon de 22 px (`BAR_RADIUS_LOGICAL` = `--bar-radius`) ; arrondi natif désactivé (`DWMWCP_DONOTROUND`), contenu découpé par la région ; flou simple **sans teinte** (la teinte vient du CSS). Le coin carré de flou n'est alors presque pas visible sur un fond d'écran lisse (écart mesuré 3/255 ; la zone derrière le dock est réservée par l'AppBar, donc c'est le fond d'écran). Il reste visible sur un fond très contrasté (test de rayures) ou une fenêtre non maximisée glissée derrière le dock.
- Piste pour un arrondi parfait : rendu du flou par Windows.UI.Composition (`CompositionBackdropBrush` avec découpe arrondie). Lourd et incertain avec WebView2, pas fait. `WINDDOCK_BACKDROP=native` remet l'arrondi de 8 px + acrylique pour comparer.

## 2026-12-04 : plaque de flou sous chaque barre et pop-up (`blur_plate.rs`)
- Le coin carré de flou (le flou de Windows ignore la région et remplit le rectangle) était jugé inacceptable. Solution : la fenêtre de la barre n'a plus de flou ; une fenêtre Win32 simple (la « plaque », sans webview, créée sur le thread principal) est placée juste sous elle, plus petite de 5 px (`INSET_LOGICAL`) sur chaque côté, avec l'arrondi natif de 8 px et sans bordure DWM. Ses coins restent ainsi entièrement dans la forme à 22 px de la barre : plus aucun coin carré, même sur un fond contrasté.
- Contrepartie : l'anneau de 5 px autour du dock n'est pas flouté (verre CSS seul). Sur le fond d'écran lisse l'écart mesuré est d'environ 6/255 ; sur un fond contrasté (test de rayures) l'anneau laisse voir le fond net.
- La plaque suit la barre : placée dans `appbar::place_window`, cachée par `appbar::hide_window` (plein écran, fermeture du pop-up), détruite quand la barre disparaît. Elle ne s'affiche que si sa fenêtre est visible.

## 2026-12-04 : plus aucun flou Windows (annule la plaque de flou et l'acrylique)
- Décision du mainteneur : les effets de Windows (acrylique, Mica, plaque de flou) laissaient des artefacts visibles (coins carrés, anneau non flouté) et ne sont pas réglables ; ils ne doivent pas abîmer le dock. `backdrop.rs`, `blur_plate.rs` et la dépendance `window-vibrancy` sont supprimés, ainsi que `WINDDOCK_BACKDROP`.
- Le dock et les pop-ups sont du verre translucide en CSS pur, sur des fenêtres transparentes découpées à 22 px par la région. Opacités remontées pour rester lisibles sans flou : `--bar-opacity` 0,5 (dock), `--popup-opacity` 0,88.
- À étudier plus tard : un vrai flou arrondi via Windows.UI.Composition (`CompositionBackdropBrush` + découpe arrondie), incertain avec WebView2.

## 2026-12-04 : pop-up Volume (Core Audio)
- Ordre voulu par le mainteneur : Volume, puis Bluetooth, puis Wi-Fi / Ethernet. Un « design system » global est noté dans `TASKS.md` pour plus tard (cohérence visuelle dock / pop-ups / menu Démarrer / réglages).
- `audio.rs` pilote le volume maître du périphérique de lecture par défaut (`IAudioEndpointVolume`) : `get_volume`, `set_volume` (monter le volume réactive le son), `set_muted`. Commandes synchrones, donc sur le thread principal (COM déjà initialisé par la webview). Le pop-up relit le volume toutes les 600 ms pour suivre les changements faits ailleurs, sauf pendant un glissement du curseur.
- Le bouton Volume du dock ouvre le pop-up `volume` (curseur, bouton muet, lien vers les paramètres du son). Variables CSS du curseur ajoutées (`--slider-*`, `--popup-icon-button`, `--popup-glyph-size`). Nouvelles features `windows` : `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints` (aucune nouvelle crate).

## 2026-12-04 : pop-ups Bluetooth et Wi-Fi / Ethernet
- **Bluetooth** (`bluetooth.rs`) : l'interrupteur de la radio passe par `Windows.Devices.Radios` (`radios.rs`). La liste des appareils associés, leur état connecté et leur batterie viennent de l'arbre de périphériques Windows (SetupAPI, énumérateurs `BTHENUM` classique et `BTHLE` basse énergie) : propriétés `IsConnected` et batterie `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2`, que Windows pose sur l'appareil ou sur un de ses services (les nœuds d'un même appareil partagent un `ContainerId`). Vérifié sur la machine de dev : souris et clavier connectés à 100 %, casques non connectés à 80 %. La batterie n'est affichée que pour un appareil connecté (la valeur d'un appareil absent est périmée). Se connecter ou se déconnecter d'un appareil depuis le pop-up n'est pas possible avec les API publiques : le pop-up renvoie vers les paramètres Windows.
- **Réseau** (`network.rs`) : connexion active par `NetworkInformation` (Ethernet = type IANA 6, Wi-Fi = 71), Wi-Fi par `Windows.Devices.WiFi` (analyse, connexion, déconnexion, mot de passe via `PasswordCredential`). Une connexion sans mot de passe échoue d'abord proprement, puis le pop-up demande le mot de passe. L'interrupteur Wi-Fi passe par `Windows.Devices.Radios`. Le Wi-Fi n'a pas pu être testé sur la machine de dev (carte Wi-Fi désactivée) : seul le cas Ethernet est vérifié.
- Les appels bloquants (WinRT, SetupAPI) tournent dans `winrt::blocking` (thread de travail, COM initialisé) depuis des commandes Tauri `async`, pour ne jamais geler l'interface. Features `windows` ajoutées : `Devices_Radios`, `Devices_WiFi`, `Foundation`, `Foundation_Collections`, `Networking_Connectivity`, `Security_Credentials`, `Win32_Devices_DeviceAndDriverInstallation`, `Win32_Devices_Properties` (aucune nouvelle crate).

## 2026-12-04 : menu Démarrer maison (`start_menu.rs`, `popup/StartMenu.tsx`)
- Le bouton Démarrer ouvre notre pop-up `start` (460 x 620), centré sur le dock (donc sur l'écran) comme le menu de Windows 11 centré, au lieu d'envoyer la touche Windows (menu natif à gauche). `open_start_menu` reste disponible côté Rust mais n'est plus utilisé par le dock.
- La liste des apps vient du dossier shell « AppsFolder » (216 entrées sur la machine de dev : apps classiques et du Store), lue sur un thread STA dédié (les objets shell l'exigent). Lancement par `launch_app` (`shell:AppsFolder\<AppUserModelID>`), icônes par `get_icon` avec la clé `<aumid>

`, chargées seulement quand la ligne devient visible (`LazyIcon`), car `get_icon` s'exécute sur le thread principal.
- Recherche : filtre par nom ; Entrée lance le premier résultat. Alimentation : `power_action` n'accepte qu'une liste fixe (verrouiller, veille, fermer la session, redémarrer, arrêter) et lance `rundll32` / `shutdown` sans fenêtre ; les trois actions destructrices demandent une seconde confirmation (second clic sur le même bouton).
- Pour que la recherche reçoive le clavier, le pop-up prend le focus avec `force_foreground` (partage brièvement la file d'entrée du programme au premier plan), après le `set_focus` de Tauri. Chaque ouverture remonte le contenu du pop-up (texte de recherche remis à zéro).

## 2026-12-04 : pop-ups Démarrer et Recherche distincts, touche Windows
- Demande du mainteneur : deux pop-ups. **Démarrer** (bouton du dock ou touche Windows) : l'essentiel seulement (options de WindDock, paramètres Windows, quitter WindDock, verrouiller / veille / fermer la session / redémarrer / arrêter), sans liste d'apps ni recherche. **Recherche** (bouton Recherche, ou en tapant un caractère dans Démarrer) : champ + apps ; le pop-up Recherche remplace Démarrer au même endroit, le caractère tapé devient le début de la recherche (`popup_switch`). Les deux s'ouvrent alignés sur le bord gauche du dock (et non centrés) ; tailles dans `popups.rs` (`START_SIZE`, `SEARCH_SIZE`).
- **Touche Windows** (`keyhook.rs`) : un hook clavier global de bas niveau (`WH_KEYBOARD_LL`, sans droits administrateur, sans injection dans un autre processus) détecte la touche Windows pressée puis relâchée seule (pas Win+E, Win+D...). Au relâchement, il tape brièvement une touche non assignée (code 0xE8) pour que Windows n'ouvre pas son menu, puis ouvre notre pop-up Démarrer sur la barre de l'écran où se trouve la souris (re-appuyer le ferme). Les évènements injectés par nous sont ignorés. Si WindDock ne tourne pas, la touche retrouve son comportement normal.
- Le bouton Réglages du dock est retiré (clé de langue supprimée). « Options de WindDock » ouvre le dossier de config en attendant la fenêtre de réglages (étape 6). `open_start_menu` et `open_search` (envoi de touches) sont supprimés.

## 2026-12-04 : touche Windows fiabilisée, flèches dans la recherche
- **Bug** : la première version du hook laissait passer la touche Windows et tapait ensuite une touche « vide » pour annuler le menu natif. Cette touche arrivait parfois après le relâchement, donc le menu natif s'ouvrait aussi (au premier appui par endroits, et au second appui systématiquement).
- **Correction** (`keyhook.rs`) : la touche Windows est retenue dès l'appui. Relâchée seule, on ouvre ou ferme notre pop-up et Windows n'en entend jamais parler (le menu natif ne peut plus s'ouvrir). Si une autre touche arrive pendant que Windows est maintenue (Win+E, Win+D...), on renvoie à Windows « Windows enfoncée » puis cette touche, dans cet ordre, en une seule injection : le raccourci marche comme avant.
- **Recherche** : les flèches haut / bas déplacent la sélection (la ligne suit à l'écran), Entrée lance la ligne sélectionnée, la souris déplace aussi la sélection ; chaque nouvelle recherche repart de la première ligne.

## 2026-12-04 : touche Windows, troisième version (remplace les deux précédentes)
- **Mesure** (journal temporaire, supprimé) : même quand le hook retient la touche Windows (appui et relâchement), le menu Démarrer natif s'ouvre quand même ~100 ms plus tard sur cette version de Windows (26300). Windows apprend donc l'appui avant qu'un hook clavier puisse le retenir : retenir la touche ne sert à rien. Les deux versions précédentes (touche « vide » tapée au relâchement, puis touche retenue) étaient donc fausses.
- **Version retenue** : on tape la touche non assignée (0xE8) **dès l'appui** sur Windows. Windows voit alors un raccourci et non la touche Windows seule, et n'ouvre pas son menu. Au relâchement, si aucune vraie touche n'a été pressée entre-temps, on ouvre notre pop-up Démarrer (re-appuyer le ferme). Les touches sont laissées passer telles quelles : Win+E, Win+D, etc. ne sont pas modifiées.

## 2026-12-04 : batterie Bluetooth dans le dock
- La partie « système » du dock affiche, avant les boutons, le pourcentage de batterie de chaque appareil Bluetooth connecté qui en donne un (même lecture que le pop-up Bluetooth, commande `bluetooth_state`, relue toutes les 30 s). Survol = nom de l'appareil. À 20 % ou moins le chiffre passe en couleur d'alerte. Rien n'est affiché si aucun appareil connecté ne rapporte sa batterie. Variables : `--battery-font-size`, `--battery-gap`, `--battery-low-color`.
- La touche Windows reste en suspens (le menu natif s'ouvre aussi) : voir les entrées précédentes ; décision du mainteneur : on laisse de côté pour l'instant.

## 2026-12-04 : batterie en anneaux, widget usage Claude
- **Batterie** : à la place du pourcentage en chiffres, chaque appareil Bluetooth connecté qui rapporte une batterie est une icône de son type (clavier, souris, casque, manette, téléphone, sinon Bluetooth) entourée d'un anneau qui se remplit selon le niveau (vert, rouge à 20 % ou moins). Le type vient de la « classe d'appareil » Bluetooth pour les appareils classiques (`{2BD67D8B-8BEB-48D5-87E0-6CDA3428040A} 4`) et du nom pour les appareils Low Energy, qui n'en ont pas (`kind_of` dans `bluetooth.rs`, testé). Le nom et le niveau restent dans l'infobulle.
- **Usage Claude** : un bouton jauge dans les widgets ouvre `https://claude.ai/settings/usage` dans le navigateur (le préfixe `https://claude.ai/` est déjà autorisé par `open_target`). **Pas de pourcentage dans le dock** : il n'existe pas d'API publique stable pour l'usage d'un abonnement claude.ai ; le lire en passant par la session du navigateur ou les fichiers de Claude Code serait fragile et toucherait à des données personnelles. Si une API officielle apparaît, on pourra l'afficher en texte dans le dock. Le bouton « nouvelle conversation » en doublon a été remplacé par ce bouton.

## 2026-12-04 : suppression de la partie Claude, section système empilée
- **Claude retiré en entier** (demande du mainteneur) : section « widgets » (boutons nouvelle conversation et usage), élément `widgets` de `config.json` (`BarElement::Widgets`), icônes, textes i18n, et l'autorisation de `open_target` pour `https://claude.ai/` (seules les pages `ms-settings:` restent permises). Un `config.json` qui contiendrait encore `"widgets"` dans `elements` serait refusé (config invalide : la dernière config valide est gardée) : retirer ce mot. Le dock a maintenant **3 éléments par défaut** (`start`, `windows`, `system`), pareil en paysage et en portrait. Les entrées « usage Claude » et « batterie en anneaux » plus haut restent à titre d'historique : seule la batterie en anneaux subsiste.
- **Section système en deux rangées** : les anneaux de batterie Bluetooth (rangée du haut, absente si aucun appareil connecté ne rapporte sa batterie) au-dessus des boutons Wi-Fi, Bluetooth, Volume (rangée du bas). Icônes plus petites que celles des apps (anneaux 26 px, boutons 36 px, glyphes 20 px ; 22 / 30 / 18 px en portrait), toutes en variables `--battery-*` et `--system-*` de `global.css`.

## 2026-12-04 : section système en grille d'icônes (remplace les anneaux)
- **Plus d'anneaux** : chaque appareil Bluetooth connecté qui rapporte sa batterie est une icône de son type, **colorée** selon son niveau (`--battery-good-color` vert, `--battery-medium-color` orange sous 50 %, `--battery-low-color` rouge à 20 % ou moins ; seuils `BATTERY_MEDIUM` et `BATTERY_LOW` dans `sections.tsx`). Le nom et le niveau restent dans l'infobulle ; un clic ouvre le pop-up Bluetooth.
- **Grille** : toutes les icônes ont la même taille (`--system-button-size` 34 px, `--system-glyph-size` 20 px ; 28 / 18 px en portrait) et le même écart partout (`--system-gap`). Les appareils d'abord, puis Wi-Fi, Bluetooth, Volume, répartis sur **deux rangées** de `ceil(n / 2)` icônes. Chez le mainteneur : 3 appareils + 3 boutons = 2 × 3. Avec un autre nombre, la rangée du bas peut avoir une icône de moins ; les rangées sont centrées dans la section.

## 2026-12-04 : rangées système fixes, icône Démarrer agrandie
- **Les rangées ne se mélangent plus** : rangée du haut = appareils Bluetooth connectés (si au moins un), rangée du bas = Wi-Fi, Bluetooth, Volume. Ça remplace le découpage en `ceil(n / 2)` de l'entrée précédente, qui faisait glisser un bouton dans la rangée des appareils quand leur nombre changeait. Même taille et même écart pour toutes les icônes ; chaque rangée est centrée.
- **Sans appareil connecté** : seule la rangée des trois boutons reste, centrée verticalement, avec des icônes plus grandes (`--system-solo-button-size` 48 px, `--system-solo-glyph-size` 28 px ; 40 / 24 px en portrait).
- **Icône Démarrer** : bouton de 60 px et logo de 40 px (`--start-button-size`, `--start-glyph-size` ; 48 / 32 px en portrait), la plus grande du dock.

- **Alignement** (demande du mainteneur) : quand les deux rangées n'ont pas le même nombre d'icônes, elles sont alignées sur le bord **droit** de la section (et non centrées).

## 2026-12-04 : touche Windows, état au moment du commit (limite connue)
- Le hook clavier (`keyhook.rs`) ouvre bien notre pop-up Démarrer au relâchement de la touche Windows, **mais le menu Démarrer natif s'ouvre aussi** (mesuré sur Windows 11 build 26300, avec les trois versions décrites plus haut). Retenir la touche dans le hook ne l'empêche pas, et la touche « vide » tapée à l'appui n'est pas prouvée efficace (le test de variantes était faux : le menu natif était déjà au premier plan avant chaque appui).
- Piste testée puis abandonnée : déplacer ou redimensionner le menu natif avec `SetWindowPos`. Le rectangle de la fenêtre change, l'affichage non (interface dessinée par Windows). La modification du registre est exclue (règle n° 2).
- **Décision du mainteneur** : on laisse ça de côté et on committe en l'état pour montrer l'avancement. Le bouton Démarrer du dock fonctionne normalement. À reprendre plus tard : retirer le hook, ou le remplacer par un autre raccourci (ex. `Alt+Espace`), ou chercher une autre technique.

## 2026-12-04 : horloge (étape 4)
- **Place** (demande du mainteneur, après un premier essai juste après la recherche) : tout à **droite du dock**, juste après les icônes système, comme dernière section avec son séparateur. Défauts : `start`, `windows`, `system`, `clock` (paysage et portrait). L'ordre de `elements` dans `config.json` reste libre par écran, et retirer `clock` la cache sur cet écran.
- **Contenu** : l'heure (`HH:mm`) et dessous la date courte (« ven. 4 déc. »), via `Intl.DateTimeFormat` dans la langue de l'interface (langue de Windows, FR ou EN). Sur un écran portrait : l'heure seule, plus petite, pour gagner de la place. Mise à jour pile à chaque changement de minute (`Clock.tsx`), sans minuteur à la seconde.
- Variables : `--clock-time-size`, `--clock-date-size` (et `--clock-time-size-portrait`).
- Un `config.json` qui liste explicitement `elements` sans `clock` ne montrera pas l'horloge : l'ajouter à la liste.

- **Espace vertical des deux rangées système réduit** (demande du mainteneur) : les boutons font 26 px de haut (24 px en portrait) quand il y a deux rangées, avec 2 px entre les rangées (`--system-row-height`, `--system-row-gap`), pour que les deux lignes d'icônes soient proches et le bloc centré verticalement. L'écart horizontal reste `--system-gap`. Seule rangée (sans appareil) : boutons inchangés.

- **Espace autour de l'horloge** (demande du mainteneur) : l'horloge n'a plus de marge à gauche, et sa marge à droite est calculée (`--section-gap + --bar-gap - --bar-padding`) pour que l'espace entre le texte et le bord du dock soit le même qu'entre le séparateur et le texte.

## 2026-12-04 : règle n° 2 assouplie (registre limité à `HKCU`)
- **Décision du mainteneur** : « pas de modification du registre » devient « registre autorisé dans `HKCU` seulement, jamais `HKLM` ». Restent interdits : l'injection dans `explorer.exe` (antivirus, plantages du bureau, casse à chaque mise à jour de Windows) et les droits administrateur (confirmation à l'installation, impossible sur un PC verrouillé, une app élevée gère mal les fenêtres normales).
- **Conditions pour écrire une valeur** : (1) documentée ici (clé, valeur, pourquoi), (2) annulable (restaurée à la fermeture de l'app ; pour l'option de démarrage, retirée à la désinstallation), (3) nécessaire, sans autre solution sans registre.
- **Pourquoi** : le but est un produit grand public, un double-clic, sans droits administrateur. L'étape 8 prévoit déjà l'option « lancer au démarrage de Windows », qui est une valeur `Run` dans `HKCU` : l'ancienne règle la contredisait. L'assouplissement ne change rien d'autre à l'existant.
- **Pistes que cela ouvre (rien n'est fait)** : l'option de démarrage (étape 8) ; masquer la barre native proprement (étape 5, avec restauration) ; peut-être régler le menu natif ou la touche Windows (à tester, par exemple une stratégie `NoWinKeys` qui désactive aussi Win+E, Win+D…, donc à n'utiliser qu'avec un remplacement de ces raccourcis). Chaque valeur utilisée devra être listée ici avant d'être écrite.
- **Valeurs écrites à ce jour** : aucune.

## 2026-12-04 : balayage de l'i18n (étape 4)
- **Contrôle automatique** (clés de `fr.json` et `en.json` comparées, clés utilisées dans `src/**/*.ts*` relevées) : les deux fichiers ont exactement les mêmes clés, aucune clé utilisée n'est absente, aucun texte en dur dans les composants (JSX, `aria-label`, `title`, `placeholder`). Les clés dynamiques du menu Démarrer (`start.lock`, `sleep`, `signout`, `restart`, `shutdown`) existent dans les deux langues. Les textes identiques en FR et EN (`Bluetooth`, `Volume`, `Wi-Fi`, `Ethernet`) sont des noms propres ou des mots communs aux deux langues.
- **Corrigé** : quatre clés inutilisées supprimées des deux fichiers (`bar.apps.none`, `bluetooth.on`, `network.rescan`, `network.title`) ; `<html lang>` suit maintenant la langue de l'interface (il était figé sur `en`) ; les fenêtres de barre et de pop-up s'appellent « WindDock » au lieu de « Tauri App » (pas de texte en dur pour l'utilisateur, c'est le nom de produit).
- **Pas encore fait, reporté à l'étape 6** : l'option `language` de `config.json` (la langue vient seulement de Windows : français si Windows est en français, anglais sinon) et l'affichage traduit de l'erreur d'une config invalide (aujourd'hui journalisée dans le terminal seulement, alors que `AGENTS.md` demande une erreur traduite). Les dates et l'heure suivent déjà la langue (`Intl.DateTimeFormat`).
- Les messages d'erreur renvoyés par le Rust au front ne sont jamais affichés tels quels : le front affiche ses propres textes traduits (`network.failed`, `network.wrongPassword`).

## 2026-12-04 : étape 5, filet de sécurité et masquage de la barre native
- **Masquer = `ShowWindow(SW_HIDE)`** sur les fenêtres `Shell_TrayWnd` (écran principal) et `Shell_SecondaryTrayWnd` (autres écrans). Pas de registre, pas d'injection. Restaurer = `SW_SHOWNA` (sans prendre le focus), idempotent, appelable de n'importe quel thread.
- **Règle n° 1 respectée avant de masquer quoi que ce soit** (`native_taskbar.rs`) : (a) raccourci global `Ctrl+Alt+Shift+F12` (`RegisterHotKey`, sans nouvelle dépendance) qui restaure puis quitte ; (b) restauration à la sortie de l'app (`RunEvent::ExitRequested` avec un code) et dans un panic hook (qui s'exécute même avec `panic = "abort"` du profil release) ; (c) **un processus « gardien »** : ce même exécutable lancé détaché avec `--restore-taskbar-after <pid>`, qui attend la mort de l'app et restaure. Il couvre ce que les points précédents ne peuvent pas : l'app tuée (Ctrl+C de `tauri dev`, Gestionnaire des tâches) ou plantée. En dev, chaque recompilation relance donc un gardien (visible dans la liste des processus sous le nom `winddock`).
- **Masquage opt-in** : `"hide_native_taskbar": true` à la racine de `config.json` (faux par défaut, donc comportement inchangé tant qu'on ne l'active pas), pris en compte au démarrage et au rechargement à chaud. Il passera à vrai par défaut une fois validé par le mainteneur. Un thread vérifie toutes les 500 ms que Windows n'a pas réaffiché la barre (redémarrage de l'explorateur, nouvel écran, touche Windows) et la re-masque.
- **Placement des docks** : barre native masquée, les docks se posent en bas de l'écran (`appbar::native_taskbar_top` renvoie `None`). **À vérifier** : l'espace que la barre native avait réservé (zone de travail) peut rester réservé même masquée, auquel cas les fenêtres maximisées s'arrêtent trop haut ; voir `TASKS.md`.
- **Secours si tout échoue** : redémarrer l'explorateur (Gestionnaire des tâches, « Explorateur Windows », Redémarrer) ou fermer la session.

## 2026-12-04 : barre native masquée par défaut (étape 5 validée)
- **Validé par le mainteneur** : masquage, raccourci d'urgence, fin brutale de l'app, docks et fenêtres maximisées, sans problème d'espace réservé.
- **Décision** : `hide_native_taskbar` vaut **vrai par défaut** (sans quoi WinDock n'a pas d'intérêt). `"hide_native_taskbar": false` à la racine de `config.json` ramène la barre native. Une config illisible (fichier à moitié édité) ne change rien : la barre reste comme elle est. Test unitaire `the_native_taskbar_is_hidden_unless_the_user_says_otherwise`.
- Conséquence : tout lancement de WinDock (y compris `tauri dev`) masque la barre native ; le gardien et `Ctrl+Alt+Shift+F12` restent le filet.

## 2026-12-04 : étape 6a, langue et thèmes
- **`config.json`** : `language` (`auto` = langue de Windows, `fr`, `en`) et `theme` (nom d'un fichier de `themes/`, `default` = le look de `global.css`). Les deux sont relus à chaud.
- **Thème** : fichier `%APPDATA%/com.winddock.app/themes/<nom>.json` de la forme `{ "variables": { "--bar-tint": "rgb(30 20 60)", "--bar-opacity": "0.4" } }`. Seules les clés qui commencent par `--` sont appliquées (variables CSS, sur la racine de chaque page, par-dessus les valeurs par défaut). Nom de thème = nom de fichier simple (lettres, chiffres, `-`, `_`, espace) : pas de `..` ni de séparateur. Un thème ou une config invalide garde le look précédent.
- **Rechargement** : le watcher de `config.json` surveille désormais aussi le dossier `themes/` (récursif). À chaque changement, l'événement global `ui-settings` est envoyé à toutes les fenêtres (réglages communs à toutes, contrairement au contexte de chaque barre, qui reste envoyé à une barre précise). Le frontend demande aussi les réglages au démarrage (`ui_settings`).
- **Limite** : `--bar-height` et `--bar-radius` sont aussi codés dans `bars.rs` (la fenêtre doit avoir la bonne hauteur) : un thème qui les change ne suffit pas, tâche 6a bis. Les variables des écrans portrait (`--…-portrait`) fonctionnent comme les autres.
- **Exemple** (à essayer) : `config.json` : `"theme": "night"`, et `themes/night.json` : `{ "variables": { "--bar-tint": "rgb(20 10 50)", "--bar-opacity": "0.35", "--battery-good-color": "rgb(120 200 255)" } }`.

## 2026-12-04 : étape 6a bis, hauteur et rayon du dock pilotés par le thème
- Le Rust lit désormais trois variables du thème (`theme::look`) : `--bar-height` (dock paysage, 88 px par défaut), `--bar-height-portrait` (68 px) et `--bar-radius` (22 px), en pixels logiques (`96px` ou `96`). Valeurs bornées pour qu'un thème ne rende pas le dock inutilisable : hauteur de 40 à 200 px, rayon de 0 à 60 px ; une valeur illisible donne la valeur par défaut. Les constantes de `bars.rs` sont supprimées. Les marges (20 px sous le dock, 16 px au-dessus, 24 px sur les côtés) restent fixes.
- **Ordre au rechargement** : `theme::broadcast` met à jour ces tailles **avant** que les barres soient replacées (le watcher appelle `broadcast`, puis `schedule_reconcile`). Au démarrage, `theme::load_look` les lit avant le premier placement.
- La limite notée à l'étape 6a (la hauteur et le rayon ne suivaient pas le thème) est levée. Un seul rayon sert au CSS (`--bar-radius`) et à la découpe de la fenêtre, donc les deux restent d'accord.

## 2026-12-04 : étape 6b, erreur de configuration visible et traduite
- **Où** : un bouton d'avertissement (triangle, couleur `--warning-color`) apparaît à la fin de **chaque** dock tant que `config.json` ou le thème en cours a un problème, précédé d'un séparateur. Il disparaît tout seul quand le fichier est corrigé. Un clic ouvre un pop-up (`config-issues`) : titre, phrase qui explique que WindDock garde la dernière configuration valide, une ligne par problème (« config.json » ou « Thème », puis le détail technique du lecteur JSON, ligne et colonne, non traduit car il vient de la bibliothèque), et un bouton « Ouvrir le dossier de configuration ».
- **Comment** : `config_issues.rs` garde la liste des problèmes (une entrée par source) ; `bars::reconcile` signale ou efface celui de `config`, `theme::current` celui de `theme`. À chaque changement de la liste, l'événement global `config-issues` est envoyé ; le frontend la demande aussi au démarrage (`config_issues`). Hook `useConfigIssues`.
- Ce que `AGENTS.md` demandait (« garder la dernière config valide et afficher une erreur traduite ») est donc rempli. Le détail technique reste en anglais : seul le cadre (titres, explication) est traduit.

## 2026-12-04 : le produit final comprend mises à jour, désinstallation et signalement de bugs
- **Demande du mainteneur** : en plus de l'assistant d'installation (étape 8), le produit doit avoir (a) un système de **mises à jour automatiques**, (b) une **désinstallation** propre, (c) un système pour **signaler un bug**. Ajouté comme étape 9 dans `AGENTS.md` et `TASKS.md`, à livrer avec la 8.
- **Pistes** (rien n'est fait) : mises à jour par les Releases GitHub avec le plugin officiel de mise à jour de Tauri (signature obligatoire ; la clé privée n'entre jamais dans le dépôt) ; désinstallation par NSIS qui restaure la barre native, retire la valeur `Run` de `HKCU` et demande si on garde la config et les thèmes ; signalement de bug = ticket GitHub pré-rempli (versions, extrait de journal) que l'utilisateur relit et envoie lui-même, sans rien collecter ni envoyer automatiquement.
- Chaque nouvelle dépendance (plugin de mise à jour, etc.) sera signalée dans le récap, comme le demande la règle n° 7.

## 2026-12-04 : le gardien de la barre native n'est plus un enfant de l'app
- **Problème signalé** : quand Tauri plante pendant le développement, seule la barre native de l'écran portrait réapparaissait.
- **Cause probable (non prouvée)** : le gardien était un processus enfant de l'app. Un arrêt de tout l'arbre de processus (outil de dev, `taskkill /T`, console qui se ferme) le tuait avec elle, et plus personne ne restaurait les barres.
- **Correction** : le gardien est créé avec le shell (`explorer.exe`) comme parent (`PROC_THREAD_ATTRIBUTE_PARENT_PROCESS`, droit `PROCESS_CREATE_PROCESS` sur un processus du même utilisateur, sans droits administrateur), donc il n'est plus dans l'arbre de l'app. Repli sur l'ancien enfant détaché si la création échoue. Il restaure maintenant deux fois, à 600 ms d'intervalle. Nouvelle feature Windows : `Win32_Security`, aucune nouvelle crate. Vérifié : le parent du gardien est bien `explorer.exe`.
- **Reste à vérifier par le mainteneur** : tuer l'arbre de l'app (fermer la console de `tauri dev` brutalement) ramène les deux barres natives. Raccourci d'urgence `Ctrl+Alt+Shift+F12` et explorateur redémarré restent les secours.

## 2026-12-04 : étape 6b, la fenêtre de réglages
- **Fenêtre** : une vraie fenêtre Windows (label `settings`, avec bordure, 760x680, redimensionnable), créée à la demande par `open_settings` (commande asynchrone : créer une fenêtre depuis une commande synchrone peut bloquer sous Windows) et réutilisée si elle existe déjà. Ouverte par « Options de WindDock » du menu Démarrer. Elle n'apparaît pas sur le dock (nos propres fenêtres sont exclues de la liste). Capacité Tauri : le label `settings` s'ajoute à `capabilities/default.json`.
- **Contenu** : Général (langue `auto`/`fr`/`en`, thème parmi `default` et le dossier `themes`, masquer la barre native, ouvrir le dossier de config), puis une carte par écran (barre active, fenêtres affichées : toutes ou celles de l'écran, apps visibles avant « plus », éléments avec montée, descente, retrait et ajout). Un changement s'enregistre tout de suite ; le dock suit par le rechargement à chaud.
- **Enregistrement sans écraser** : la fenêtre n'envoie que les champs qu'elle édite (`SettingsPatch`), fusionnés dans une lecture **fraîche** de `config.json` (`settings::merge`). Les apps épinglées et leur ordre, enregistrés par la barre au même moment, ne sont donc jamais écrasés. Les éléments sont dédoublonnés et `max_apps` borné de 1 à 30. Si `config.json` est invalide, l'enregistrement est refusé avec un message (corriger le fichier d'abord).
- **Limites** : le thème se choisit mais ne s'édite pas encore ; pas d'import/export (6c). Les champs inconnus de cette version restent perdus à la réécriture, comme noté pour `set_apps`. Le look de la fenêtre est volontairement sobre : il passera par le design system.

## 2026-12-04 : réglages, barre latérale, « différent de l'écran 1 » et défilement discret
- **Barre latérale** : la fenêtre de réglages a un menu à gauche (Général, Apparence, puis une entrée par écran) et la page à droite. Prévue pour accueillir d'autres pages (thèmes, import/export, mises à jour, signalement de bug).
- **Défilement** : barre fine façon macOS (12 px dont 3 px de marge, pouce arrondi), transparente tant que la souris n'est pas sur la page ; variables `--scrollbar-*` dans `global.css`. Uniquement les pseudo-éléments `::-webkit-scrollbar` (WebView2 = Chromium) : `scrollbar-width` et `scrollbar-color` les désactiveraient.
- **Écran principal** : celui qui est à l'origine du bureau (0, 0), sinon le premier ; il est toujours « Écran 1 » dans les réglages (`monitors::primary_id`). Les autres suivent par ordre d'identifiant.
- **« Je veux qu'il soit différent de l'écran 1 »** : option `same_as_primary` par écran. Quand la barre suit l'écran 1, elle en copie les **éléments, la portée des fenêtres et le nombre d'apps visibles** (`Config::monitor_for`). Restent propres à chaque écran : barre active ou non, apps épinglées et leur ordre. Valeur absente du fichier : un écran qui a ses propres `elements` reste personnalisé (aucun changement pour les configs existantes), tous les autres suivent l'écran 1. Les valeurs propres d'une barre qui suit sont gardées dans le fichier, au cas où on décoche. Un écran qui n'a pas d'entrée suit donc l'écran 1 par défaut.

## 2026-12-04 : bouton « Create my own theme » (plus tard)
- Demande du mainteneur : un bouton « Create my own theme » (« Créer mon propre thème ») dans la page Apparence des réglages, pour créer et modifier un thème sans éditer le JSON. À faire avec l'import/export (6c) et le design system ; pas commencé.

## 2026-12-04 : étape 6c, import et export de thèmes
- **Où** : page Apparence des réglages. « Importer un thème… » ouvre la boîte « Ouvrir » standard de Windows, vérifie le fichier, l'ajoute au dossier `themes` et l'active. « Exporter ce thème… » ouvre « Enregistrer sous » et y copie le fichier du thème en cours (désactivé pour `default`, qui est intégré et n'a pas de fichier).
- **Boîtes de dialogue sans nouvelle crate** : appels Win32 `GetOpenFileNameW` / `GetSaveFileNameW` dans `file_dialog.rs` (`unsafe` confiné, `// SAFETY:`), appelés depuis des commandes **asynchrones** (la boîte bloque jusqu'à la réponse). Les textes (titre, filtre) viennent du frontend, donc traduits. Features Windows ajoutées : `Win32_UI_Controls` et `Win32_UI_Controls_Dialogs`. L'alternative était `tauri-plugin-dialog` (une dépendance de plus, rejetée).
- **Un fichier importé vient de l'extérieur, donc il est filtré** : 256 Ko au plus, JSON valide, seules les variables qui commencent par `--` sont gardées, valeurs de 200 caractères au plus, et toute valeur qui contient `url(` ou `@import` est écartée (rien ne charge de ressource distante). Au moins une variable utilisable, 400 au plus. Le fichier est réécrit proprement (`{ "variables": { … } }`), les autres champs sont perdus.
- **Nom** : celui du fichier, réduit aux lettres, chiffres, `-`, `_` et espace (40 caractères au plus) ; jamais `default` (devient `imported`) ; si le nom existe déjà, on ajoute ` 2`, ` 3`… sans jamais écraser un thème.
- Reste de la 6c : le design system et le bouton « Create my own theme ».

## 2026-12-04 : design system, étape 1 « structure », rendu inchangé
- **Choix du mainteneur** : structure d'abord, look inchangé, puis refonte visuelle sur une base saine.
- **Audit** : les CSS respectaient déjà la règle n° 5 (aucune couleur ni dimension en dur hors deux ombres), mais les 111 variables formaient une liste plate et chaque fenêtre avait ses propres boutons, champs, interrupteurs et curseurs.
- **Fait** : `src/styles/tokens.css` (primitives, rôles, composants ; `global.css` ne garde que les styles de base) et `src/ui/` (`Button`, `Switch`, `Slider`, `Field`, `Select`, `NumberInput`, `TextInput`, `Card`). Le CSS déplacé est repris tel quel : `Switch` et `Slider` quittent `popup/Popup.module.css`, le bouton plein et le champ de mot de passe de `NetworkPanel`, les boutons et champs des réglages passent par `Button` / `Field`. Documenté dans `docs/DESIGN.md`.
- **Garantie de non-régression** : un script a résolu toutes les chaînes `var()` du nouveau fichier et vérifié que chacune des 111 anciennes variables garde exactement sa valeur ; aucune variable utilisée n'est indéfinie ; `tsc` et le build de Vite passent ; le dock rendu est identique à l'œil. Les pop-ups et les réglages restent à vérifier par le mainteneur.
- **Piège gardé** : `--bar-height`, `--bar-height-portrait` et `--bar-radius` restent littéraux, car le Rust les lit par ces noms dans les thèmes.

## 2026-12-04 : refonte visuelle « aurora glass » (REMPLACÉE par l'entrée « verre à l'Apple » plus bas)
- **Demande du mainteneur** : « quelque chose de super beau et de moderne, ça doit principalement séduire par son visuel », faite en autonomie.
- **Décision** : refaire les valeurs des trois niveaux de `src/styles/tokens.css` sans renommer aucune variable existante (les thèmes déjà écrits continuent de marcher). Nouveaux rôles : `--accent-*`, `--glass-sheen`, `--glass-bloom`, `--ring-glass`, `--focus-ring`, ombres `--shadow-*`, `--settings-backdrop`.
- **Anneau du verre** : un masque CSS (`mask-composite: exclude`) dessine un contour de 1 px en dégradé, ce qui remplace la ligne de reflet du haut. C'est du CSS pur, sans flou Windows, donc compatible avec le rayon de 22 px.
- **Pop-ups** : pastille d'icône, ligne de détail, pastille de batterie, barres de signal Wi-Fi. Les types d'appareil Bluetooth sont partagés entre le dock et le pop-up (`src/bar/devices.tsx`). Nouvelle clé `network.open` (FR/EN) pour un réseau sans mot de passe.
- **Outil de travail** : pour voir le rendu sans cliquer sur l'écran du mainteneur, j'ai utilisé une page de prévisualisation jetable (fausse API Tauri, capture avec Edge sans fenêtre). Elle n'est pas versionnée (`.git/info/exclude`).
- **Piège de dev** : après l'écriture d'un `.module.css` par un script, Vite peut garder une version vide en cache. Un `touch` du fichier la recharge.

## 2026-12-04 : nouvelle direction artistique, verre à l'Apple (remplace « aurora glass »)
- **Pourquoi** : le mainteneur a refusé « aurora glass » (« beaucoup trop AI Slop 2023 ») : dégradé bleu-violet partout, halos, lueurs, petites capitales espacées. Il demande de s'inspirer du glassmorphism d'Apple.
- **Décision** : matière graphite neutre, un seul accent plat (bleu système), interrupteurs verts à l'iOS, pastilles d'icône rondes de style Centre de contrôle, réglages à la macOS (icônes colorées dans la barre latérale, groupes à filets). Détail dans `docs/DESIGN.md`. Aucun nom de variable n'est supprimé ; les valeurs changent.
- **Limites** : sans flou du bureau, le verre reste un film translucide ; le « vrai » Liquid Glass (réfraction, flou) n'est pas reproductible dans une fenêtre Windows arrondie (voir l'entrée sur le flou). Une variante claire reste à faire.

## 2026-12-04 : « Dock caché » (réglage par écran)
- **Demande du mainteneur** : le dock n'apparaît que lorsque la souris touche le bas de l'écran, à sa place habituelle, au-dessus des applications, et jamais pendant une vidéo en plein écran.
- **Décision** : champ `auto_hide` dans la config de chaque écran (jamais copié depuis l'écran 1, interrupteur « Dock caché » dans la page de l'écran). Un dock caché ne réserve **aucun espace** (il se désenregistre de l'AppBar) : les fenêtres prennent tout l'écran ; il est placé comme d'habitude mais caché, et `autohide.rs` l'affiche quand le curseur touche les 2 derniers pixels du bas de l'écran. Il se range 450 ms après que la souris l'a quitté (marge de 24 px autour, ou tant que son pop-up est ouvert).
- **Garde-fous** : pas de déclenchement bouton gauche enfoncé (fenêtre poussée contre le bord) ; jamais quand une fenêtre couvre tout l'écran (`fullscreen::is_covered`) : il se range alors s'il était visible, et reste caché après la vidéo jusqu'au prochain contact du bord. Le raccourci d'urgence et la restauration de la barre native ne changent pas.

## 2026-12-04 : contour du dock sans escalier, animations, dock caché qui se met à jour
- **Contour en escalier** : la fenêtre du dock était découpée par une région Windows (`SetWindowRgn`), dont le bord n'est pas lissé : le contour CSS anti-aliasé était coupé en marches d'escalier. Maintenant que le flou Windows est retiré, la région ne sert plus : elle est supprimée (`SetWindowRgn(None)`) et le rayon est dessiné par la page seule (la fenêtre est transparente). Conséquences : `Placement.radius`, `bars::radius_physical` et `Look.radius` n'existent plus ; `--bar-radius` n'est plus lu par le Rust.
- **Apps** : plus aucun fond sous l'app active, au survol ou pendant le glisser. L'app active se reconnaît à son point lumineux. L'icône grandit au survol (`--icon-hover-scale` 1.22, soulevée de 4 px, depuis son bord bas) ; les boutons système grandissent aussi.
- **Glisser-déposer** : les autres apps glissent vers leur place (FLIP, 260 ms). La même animation joue quand une fenêtre s'ouvre (la nouvelle app grandit depuis 60 %) ou se ferme.
- **Dock caché animé** : la page joue l'entrée (fondu + montée + léger agrandissement, 320 ms) et la sortie (plus rapide, sans rebond). Le Rust affiche la fenêtre, attend 40 ms que la page peigne l'état caché, puis envoie l'événement `dock-visible` ; à la sortie il envoie l'événement, attend l'animation (320 ms) puis cache la fenêtre, sauf si le dock a été ré-affiché entre-temps. En plein écran, la sortie est immédiate.
- **Bug corrigé** : quand on activait « Dock caché » dans les réglages, le dock restait affiché tant que la souris ne l'avait pas survolé, car `apply_layout` déplaçait la fenêtre sans la cacher. Un dock caché encore visible sort maintenant tout de suite, avec son animation. Le contexte de la barre porte `auto_hide` pour que la page sache dans quel état démarrer.

## 2026-12-04 : dock caché hérité de l'écran 1, pop-ups plus compacts, contour plus discret
- **Dock caché et « différent de l'écran 1 »** : corrige l'entrée « Dock caché » plus haut (qui disait « jamais copié depuis l'écran 1 »). Un écran qui suit l'écran 1 copie aussi `auto_hide` (`Config::monitor_for`). Dans les réglages, l'interrupteur « Dock caché » n'existe que sur les écrans qui ont leur propre configuration (l'écran 1 et les écrans « différents ») ; un écran qui suit voit seulement la phrase « suit l'écran 1 ».
- **Pop-ups plus compacts** (le mainteneur : « laid et beaucoup trop gros ») : tailles demandées réduites (Volume 280×134, Bluetooth 300×300, Wi-Fi 300×330, Démarrer 280×276, Recherche 400×500, menu d'app 220 de large), lignes de 36 px au lieu de 44, texte de 13 px (`--popup-font-size`), pastilles d'icône de 26 px, curseur plus fin. Tout est dans la section « Popups » de `tokens.css`.
- **Contour** : l'anneau de verre (`--ring-glass`) passe de 0,70 / 0,45 à 0,30 / 0,18 d'opacité aux deux coins qui accrochent la lumière.

## 2026-12-04 : dock coupé sur son côté droit (largeur mesurée avec la transformation)
- **Bug** : la largeur de la fenêtre du dock était mesurée avec `getBoundingClientRect()`, qui inclut les transformations CSS. Si la mesure tombait pendant l'animation d'un dock caché (échelle 0,94) ou un agrandissement, la fenêtre était 6 % trop étroite et ne se corrigeait jamais (l'observateur ne se déclenche pas pour une simple transformation) : horloge et bord droit coupés.
- **Correction** : `useContentWidth` lit la largeur de mise en page (`borderBoxSize` de l'observateur, sinon `offsetWidth`), indépendante des transformations.

## 2026-12-04 : barre native en « masquer automatiquement » (règle n° 2, valeur validée par le mainteneur)
- **Problème** : `ShowWindow(SW_HIDE)` cache la barre native mais elle réserve toujours sa bande (48 px). Mesuré : zones de travail 1392/1440 et 1872/1920 même avec les docks cachés, donc les fenêtres maximisées s'arrêtaient au-dessus d'un vide.
- **Décision** (choix du mainteneur, après question) : tant que WindDock masque la barre native, il la passe en « masquer automatiquement » avec l'API officielle `SHAppBarMessage(ABM_SETSTATE, ABS_AUTOHIDE)`, qui libère la bande sur tous les écrans. Mesuré après : 1440 et 1920.
- **Registre (règle n° 2)** : on n'écrit pas le registre nous-mêmes, mais Explorer enregistre ce réglage dans `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3`. Documenté ici ; **annulable** (voir plus bas) ; **nécessaire** (aucune autre façon de libérer la bande sur l'écran portrait : `SPI_SETWORKAREA` ne marche que pour l'écran principal).
- **Restauration** : l'état d'origine est lu avant tout changement ; s'il était déjà en masquage automatique, on n'y touche pas. Sinon il est remis à la fermeture, par le panic hook, par le raccourci d'urgence et par le processus gardien (nouvel argument : `--restore-taskbar-after <pid> <1 si déjà en masquage automatique, sinon 0>`). Le watcher qui garde la barre masquée passe de 500 à 120 ms, car une barre en masquage automatique glisse quand la souris touche le bord bas.
- **Valeurs écrites à ce jour** : celle-ci (`ABS_AUTOHIDE`, par Explorer), et la clé `Run` prévue à l'étape 8.

## 2026-12-04 : pop-ups quasi opaques, finitions du design system
- **Demande du mainteneur** : les pop-ups (Démarrer, Recherche, Wi-Fi...) étaient « beaucoup trop transparents ». Sans flou du bureau, un pop-up translucide laisse lire ce qu'il y a derrière et gêne la lecture.
- **Décision** : les pop-ups ont leur propre teinte (`--popup-tint`, un graphite un peu plus clair que le dock) et une opacité de 0,95 (`--popup-opacity`, 0,84 avant). Le dock reste léger (0,40). Autres finitions dans `tokens.css` : police en variable (`--font-family`), lissage du texte, filets plus discrets (`--line`), anneau de focus de 2 px, léger éclairage du haut sur la fenêtre de réglages.

## 2026-12-04 : bouton Recherche retiré du dock, fonds plus opaques
- **Demande du mainteneur** : supprimer le bouton Recherche du dock et rendre le fond plus opaque.
- **Décision** : le dock n'a plus que le bouton Démarrer dans sa première partie (la clé `bar.search` est supprimée). La recherche reste accessible en tapant un caractère dans le pop-up Démarrer, qui bascule sur la Recherche (flèches du clavier incluses). L'élément de barre `start` s'appelle « Démarrer » dans les réglages. Opacités : dock 0,40 → 0,62 (`--bar-opacity`), pop-ups 0,95 → 0,97 (`--popup-opacity`).

## 2026-12-04 : touche Windows, cause trouvée et corrigée (remplace les entrées précédentes sur la touche Windows)
- **Méthode** : banc de test hors du dépôt : un processus installe un hook clavier bas niveau dans un mode donné, un autre simule la touche Windows (`SendInput`, marqueur dans `dwExtraInfo`) et regarde si le menu natif passe au premier plan (sur cette build, 26H2, il est hébergé par `SearchHost`). Agent : Claude Code / claude-opus-5-5.
- **Mesures (hook dans un processus à part)** : avaler l'appui et le relâchement : pas de menu natif. Laisser passer l'appui, avaler le relâchement puis, depuis la boucle de messages du hook, envoyer une touche non attribuée (0xE8) et le relâchement : pas de menu natif. Envoyer 0xE8 à l'appui depuis la boucle : pas de menu natif. **Envoyer 0xE8 depuis l'intérieur de la fonction du hook** (ce que faisait la version précédente) : **le menu natif s'ouvre**.
- **Cause des échecs restants** : un hook installé par le processus de l'app **ne reçoit pas du tout les touches quand une fenêtre de ce même processus est au premier plan** (mesuré : journal vide pendant l'appui, menu natif ouvert). D'où le symptôme du mainteneur : 1er appui OK (notre pop-up prend le focus), 2e appui = menu natif. Avec un hook d'un autre processus présent dans la chaîne, le problème disparaît, ce qui confirme qu'il est lié au processus.
- **Décision** : le hook tourne dans un **processus auxiliaire** (même exécutable, `--key-helper <pid de l'app>`, détaché, sans fenêtre donc jamais au premier plan). Il laisse passer l'appui de la touche Windows (tous les raccourcis restent natifs, Win+L compris) ; au relâchement sans autre touche, il avale le relâchement, puis depuis sa boucle envoie 0xE8 + le relâchement (marqués pour qu'il les laisse passer) et prévient l'app par l'événement nommé `Local\WindDock.WindowsKey.<pid>`. Il quitte quand l'app se termine (attente sur son processus). Les touches injectées par d'autres logiciels (clavier visuel, logiciel du fabricant du clavier) comptent comme de vraies touches.
- **Vérifié (touches simulées)** : 0 ouverture du menu natif sur 20 appuis de durées variées, avec l'app au premier plan ou non ; le pop-up s'ouvre et se ferme à chaque appui ; Win+R ouvre toujours « Exécuter » ; un dock caché remonte sous le pop-up ouvert au clavier (ajouté dans `popups::open_start_from_keyboard`, sauf au-dessus d'une fenêtre en plein écran). **Non vérifié** : le vrai clavier du mainteneur (un logiciel de clavier qui réinjecte les touches pourrait changer le comportement) et Win+L (impossible à simuler).
- **Hors périmètre** : `Ctrl+Échap` ouvre toujours le menu natif.

## 2026-12-04 : pistes notées (Démarrer plein écran, organiseur multi-écrans, zone de notification)
- **Demande** : le menu Démarrer devient une vue plein écran au centre, avec un fond flou et un aperçu de toutes les fenêtres ouvertes ; la recherche devient une fonction avancée de cette vue. Rien n'est codé.
- **Piste pour le flou** : le problème des flous de Windows était leurs coins carrés sur une fenêtre arrondie. Une fenêtre plein écran est un rectangle, donc l'acrylique de Windows (`DwmSetWindowAttribute`, sans nouvelle dépendance) convient. À vérifier sur l'écran portrait et le paysage avant de s'y fier. Capturer l'écran pour le flouter reste interdit (voir « Le style verre » dans `AGENTS.md`).
- **Piste pour les aperçus** : miniatures vivantes via `DwmRegisterThumbnail` (étape 7 de la roadmap), ou à défaut une capture de chaque fenêtre à l'ouverture.
- **Organiseur intelligent d'applications multi-écrans** : idée du mainteneur, **plus tard, pas implémentée** ; on n'en est pas là.
- **Zone de notification** : les icônes de la barre native sont aujourd'hui absentes du dock. Proposition : un seul bouton sur le dock qui ouvre un pop-up listant ces icônes. Technique non tranchée (lire la zone de la barre native cachée, ou une alternative) ; à étudier à l'étape 7 sans toucher à `explorer.exe` (règle n° 2).

## 2026-12-04 : zone de notification, une flèche qui déplace le panneau de Windows
- **Mesuré sur la machine de dev** : la barre native, même masquée, répond à UI Automation. On y lit les boutons de la zone de notification, et on peut « appuyer » sur la flèche des icônes cachées (`InvokePattern`). Windows ouvre alors son panneau (`TopLevelWindowForOverflowXamlIsland`, 7 icônes lues avec leur nom et leur position), et `SetWindowPos` **le déplace** (de `2233,1278` à `1933,878`, confirmé par la position lue ensuite).
- **Décision** : plutôt que de redessiner les icônes (aucune API ne donne leurs images, et il faudrait relayer les clics), on **réutilise le panneau natif** : les vraies icônes, le clic gauche, le clic droit et les infobulles restent ceux de Windows. Le dock a une flèche dans sa section système ; elle ouvre le panneau et le pose au-dessus du dock, centré sur le bouton.
- **Trouver la flèche** : par ce qu'elle est, pas par son nom (traduit) : le bouton `SystemTray.NormalButton` le plus à gauche dont le nom tient sur une seule ligne (les boutons langue et réseau ont un nom sur plusieurs lignes).
- **Limites connues** : le panneau apparaît une fraction de seconde à sa place d'origine avant d'être déplacé ; un second clic sur la flèche rouvre le panneau au lieu de le fermer ; l'ouverture n'est pas testée de bout en bout sur la machine de dev.
- **Règles** : aucune clé de registre, aucune injection dans `explorer.exe`, aucun droit administrateur (règle n° 2).
- **Correction (retour du mainteneur : « ça ne marche pas si la barre native est cachée »)** : **cause mesurée** : une fenêtre cachée (`SW_HIDE`) n'existe plus pour UI Automation, donc `Shell_TrayWnd` est introuvable et il n'y a aucune flèche à presser (mon premier test avait réussi parce que la barre native était alors visible). La première hypothèse (le garde recache la barre et ferme le panneau) était un second problème, réel mais secondaire.
- **Solution** : pendant l'ouverture, `native_taskbar::hold_visible(true)` suspend le garde **et** remet la barre native visible (`SW_SHOWNA`) ; elle est en « masquer automatiquement », donc elle reste sous le bord de l'écran tant que la souris n'y est pas. `tray.rs` attend qu'elle soit publiée, appuie sur la flèche, déplace le panneau, puis surveille sa fermeture ; ensuite le garde recache la barre.
- **Vérifié sur la machine de dev** (vrai clic sur le bouton du dock, barre native cachée) : le panneau s'ouvre au-dessus du dock (`1311,1208`, 234×114), reste ouvert au moins 3 s, et après `Échap` la barre native est de nouveau cachée. Non vérifié : l'aspect visuel (clics sur les icônes, éclair éventuel de la barre native en bas de l'écran).
- **Retour du mainteneur : « on a l'ombre de la taskbar native qui s'ouvre »** (2026-12-04, Claude Code / claude-opus-5-5).
  - **Mesuré** : réaffichée, la barre native ne montre pas son contenu (elle est en masquage automatique) mais dessine son **bord supérieur**, une ligne de 2 px sur toute la largeur de l'écran (2 232 points changés à gauche et à droite du dock, `y=1392..1393`, là où la barre est restée figée quand on l'a cachée).
  - **Solution** : `hold_visible(true)` rend d'abord la barre native **quasi transparente** (`WS_EX_LAYERED`, alpha 1 sur 255, invisible à l'œil, appel de fenêtre ordinaire, sans injection ni registre), puis l'affiche ; à la fermeture du panneau, elle est recachée puis remise opaque. `restore()` (fermeture, panic, raccourci d'urgence, processus gardien) la remet aussi opaque, sans état : il ne défait que cet alpha précis, donc seulement ce que nous avons fait.
  - **Vérifié** (vrai clic sur la flèche du dock) : 0 point changé à 250 ms et 900 ms, panneau ouvert, et après fermeture la barre native est cachée avec son style d'origine (`0x88`).
  - **Second bug trouvé en route** : la barre native est publiée pour UI Automation avant ses boutons ; `tray.rs` attend désormais la flèche elle-même (jusqu'à 1,5 s), sinon l'ouverture échouait selon le timing.
  - **Reste** : le panneau apparaît environ 60 à 120 ms à sa place d'origine (en bas à droite) avant d'être déplacé (mesuré image par image). Piste : l'attraper à sa création (`SetWinEventHook`, `EVENT_OBJECT_SHOW`) pour le déplacer plus tôt.
  - **Retour du mainteneur : « la flèche n'ouvre pas le panneau du tout »** : **mesuré**, à alpha 0 Windows ne publie plus les boutons de la barre native à UI Automation (4 éléments au lieu de 22), donc la flèche reste introuvable. Mon test précédent avait réussi uniquement parce que ces boutons étaient encore en cache d'un essai opaque juste avant. Avec alpha 1 : panneau ouvert 5 fois sur 5 (en 90 à 115 ms), et 0 point changé à gauche du dock sur 4 essais image par image (le bord de la barre native reste invisible).
- **Conclusion : flèche retirée** (décision du mainteneur, 2026-12-04, « au pire on enlève la flèche »). Après le passage à alpha 1, une nouvelle série a échoué 11 fois sur 11, sur les deux écrans : réaffichée en quasi-transparence, la barre native ne publie de nouveau que 4 éléments à UI Automation, donc pas de flèche à presser. Les succès précédents tenaient à un état favorable de Windows (boutons encore publiés d'un affichage opaque récent). On ne peut donc pas, à ce stade, à la fois cacher la barre native sans trace et ouvrir son panneau de façon fiable. Le code (`tray.rs`, le bouton, `hold_visible`) a été retiré sans être committé ; la barre native se comporte comme avant.
- **Pistes pour plus tard (étape 7)** : vérifier si c'est bien la transparence qui bloque la publication (la remettre opaque pendant l'ouverture, au prix de l'ombre) ; ou garder la barre native affichée mais hors écran ; ou un raccourci clavier de Windows qui ouvre ce panneau ; ou une vraie zone de notification à nous (API non documentée, plus lourde). Rien n'est garanti.

## 2026-12-04 : le Démarrer devient un écran plein écran (Claude Code / claude-opus-5-5)
- **Demande du mainteneur** : un Démarrer plein écran au milieu de l'écran, fond flou, avec un aperçu de toutes les fenêtres ouvertes ; la recherche en devient une fonction avancée.
- **Fenêtre** : on réutilise la fenêtre `popup` partagée (même fermeture par `Échap`, même bascule par la touche Windows et le bouton Démarrer), placée sur **tout l'écran du dock** d'où on l'ouvre (`show(..., full_screen)` dans `popups.rs`).
- **Flou** : retour du flou Windows (`backdrop.rs`, API `SetWindowCompositionAttribute`, acrylique), **uniquement pour l'écran Démarrer** : il avait été retiré du dock à cause de ses coins carrés sur une fenêtre arrondie, ce qui ne gêne pas une fenêtre rectangulaire plein écran. Tout autre pop-up remet le flou à zéro avant de s'afficher. Une teinte CSS (`--start-overlay`) assombrit par-dessus.
- **Aperçus** : miniatures vivantes de Windows (`DwmRegisterThumbnail`, `previews.rs`). La page réserve une case par fenêtre et envoie ses coordonnées (`set_previews`) ; Windows dessine la miniature dedans, proportions gardées. Conséquences : la grille ne défile pas et les tuiles ne bougent pas au survol (une miniature ne suivrait pas). Une fenêtre réduite n'a pas d'image : son icône la remplace. Les miniatures sont retirées à chaque fermeture ou changement de pop-up.
- **Recherche** : le composant de recherche existant est intégré en haut (`SearchMenu` avec `embedded`) ; dès qu'on tape, les résultats remplacent la grille des fenêtres. Le petit menu Démarrer (`StartMenu.tsx`) est supprimé, ses actions (options, paramètres Windows, quitter, alimentation avec confirmation) sont dans la barre du bas.
- **Vérifié sur la machine de dev** (touche Windows simulée, captures réduites) : flou derrière, 5 fenêtres avec miniatures vivantes, recherche qui filtre et masque les miniatures, `Échap` ferme. Non vérifié : l'écran portrait, un clic sur une tuile, beaucoup de fenêtres (au-delà de ce qui tient, la grille est coupée).

## 2026-12-04 : le dock se déplace horizontalement (poignée sur les séparateurs)

- **Demande du mainteneur** : attraper le dock par les barres verticales entre les parties, le faire glisser, avec un curseur de glissement ; s'il approche du milieu il s'aimante au centre avec une petite animation, et relâcher pendant ou après l'animation le centre ; sinon il reste où on le dépose.
- **Le déplacement est fait en Rust**, pas par la page : la fenêtre glisse sous le curseur, donc les coordonnées du pointeur dans la webview dérivent. Un thread (`bars::drag_loop`) lit `GetCursorPos` et `GetAsyncKeyState(VK_LBUTTON)` toutes les 8 ms et déplace la fenêtre par `SetWindowPos`, en mettant aussi à jour la cible connue (`targets`) pour que `keep_in_place` ne ramène pas le dock à son ancienne place.
- **Aimantation** : zone de 40 px logiques de part et d'autre du centre (`MAGNET_LOGICAL`), avec hystérésis (il faut s'éloigner de 80 px pour se décoller), donc pas de va-et-vient. Suivi lissé (constante de temps 45 ms pendant le glissement, 30 ms pour la fin de course, bornée à 400 ms) : une position fractionnaire est conservée en interne, sinon l'arrondi au pixel empêcherait la convergence.
- **Position mémorisée par écran** : nouveau champ `dock_offset` dans la config de l'écran (pixels logiques depuis le centre, positif vers la droite), écrit par l'application à la fin du glissement. Il est omis du fichier quand il vaut 0 (dock centré, le cas normal) et n'est pas copié par « différent de l'écran 1 » : chaque écran garde la sienne. Le dock est borné à la marge latérale (`BAR_SIDE_MARGIN_LOGICAL`, 24 px logiques) de son écran.
- **Détails** : la zone de préhension est plus large que le trait (`--separator-grab-width`, 16 px) pour être facile à attraper, et le trait s'éclaircit au survol (`--separator-hover-color`). La page affiche le curseur `grabbing` jusqu'à l'événement `dock-drag-end` envoyé par le Rust, sinon il reviendrait à `grab` dès le premier pixel. `autohide.rs` ne range jamais un dock en cours de glissement (`bars::is_dragging`), sinon un glissement rapide (le dock suit avec un léger retard) le ferait disparaître.
- **Aucune nouvelle dépendance** (features `windows` déjà présentes pour `GetCursorPos` et `GetAsyncKeyState`).

## 2026-12-04 : cadre discret au centre pendant le glissement du dock

- **Demande du mainteneur** : pendant qu'on déplace le dock, montrer très discrètement la place du centre, pour qu'on voie qu'on peut l'y remettre.
- **Fenêtre à part** (`dock_target.rs`, label `dock-target`) : le cadre ne peut pas être dessiné par la page du dock, dont la fenêtre est découpée à la taille du dock (tout ce qui dépasse est rogné). C'est donc une petite fenêtre transparente de plus, créée cachée au démarrage comme le pop-up, posée sur le rectangle que prendrait le dock centré (`dock_rect(…, 0.0)`), sans cadre DWM, non activante (`make_non_activating`) : elle ne vole jamais le focus. Elle ne sert qu'au glissement, et son contenu est une page d'une ligne (`src/bar/DockTarget.tsx`).
- **Apparition** : le cadre est affiché tant que le dock est hors de la zone d'aimantation, et caché dès que le dock s'y colle (le dock prend alors sa place). Il est retiré à la fin du glissement, y compris si un autre glissement le remplace.
- **Ordre d'affichage** : une fenêtre qu'on vient d'afficher passe au-dessus des autres fenêtres « toujours au premier plan » ; le dock est donc replacé juste après (`drag.place`), sinon le cadre resterait dessiné par-dessus.
- **Style** : trait de 1 px en pointillés à 18 % de blanc, remplissage à 3 %, même rayon que le dock (`--bar-radius`, donc il suit le thème). Variables `--dock-target-border` et `--dock-target-fill`. Le label `dock-target` est ajouté à `capabilities/default.json` (la page appelle `ui_settings` pour recevoir le thème).
- **Coût** : une webview de plus, cachée en dehors des glissements (aucune nouvelle dépendance). C'était le prix d'un rendu propre et anti-aliasé : une fenêtre Win32 dessinée en GDI aurait donné un trait moins net que le reste du dock.

## 2026-12-04 · Écran Démarrer en trois parties, et comptage des applis utilisées

- **Décision** : le Démarrer a trois parties : la recherche en haut, les fenêtres ouvertes au milieu, les applis épinglées (celles de l'écran) et les plus utilisées en bas. Les tuiles des fenêtres sont calculées pour toutes tenir sans défilement, le plus grand possible (`useFitGrid`) : les aperçus sont dessinés par Windows à des places fixes, un défilement les décalerait.
- **Les plus utilisées : comptées par WindDock** (`usage.rs`, `usage.json`). Une appli compte une ouverture quand elle obtient sa première fenêtre, quel que soit le moyen de lancement.
- **Pourquoi pas les données de Windows** : le compteur de Windows (clé `UserAssist` de HKCU) n'est pas documenté et ses noms sont chiffrés en ROT13. Notre comptage part de zéro, mais il est fiable, documenté et ne touche pas au registre.
- **Confidentialité** : `usage.json` ne contient que l'identité des applis (chemin de l'exe ou AppUserModelID), un nombre et une date. Il reste sur le PC, comme `config.json`.

## 2026-12-04 · Aperçu au survol, lecteur média, clic droit natif

- **Aperçu au survol dans une fenêtre à part** (`hover-preview`, `hover_preview.rs`) et non dans le popup partagé : le popup prend le focus et se ferme au clic extérieur ou sur Échap, ce qui est faux pour un survol. La fenêtre d'aperçu est non activante (comme le cadre du dock) et un fil surveille le curseur : elle se ferme quand la souris quitte le bouton et l'aperçu (délai de 220 ms pour traverser l'espace entre les deux), ou dès qu'un bouton de souris est pressé ailleurs. Les miniatures sont celles de `previews.rs` (DWM), qui accepte maintenant une fenêtre cible.
- **Délais** : 450 ms de repos avant l'ouverture, 90 ms si on passe d'une appli à la suivante dans les 600 ms. Tailles et nombre de colonnes dans le thème (`--hover-*`), pas dans le code.
- **Miniatures : un trou dans le verre.** Windows dessine les miniatures sur la fenêtre elle-même, SOUS la page web : un fond opaque les cache (premier essai : aperçus noirs). Chaque fenêtre est donc une carte de verre dont le centre est découpé par un masque CSS (`.tile::before`), la miniature se voit à travers ; une fenêtre réduite (pas de miniature) a un verre plein avec son icône.
- **Lecteur média** : élément `media` du dock, par défaut en 3e position (Démarrer, apps, lecteur, système, horloge) et visible seulement tant qu'un média existe (le dock retire alors aussi son séparateur), branché sur les sessions média de Windows, les mêmes que le volet de volume. Aucune nouvelle dépendance (fonctionnalités `Media_Control` et `Storage_Streams` du crate `windows`). La pochette est lue seulement quand la piste change, et encodée en base64 par un petit encodeur maison.
- **Clic droit natif désactivé** dans toutes les fenêtres (`main.tsx`) : WindDock dessine ses propres menus. Le copier-coller au clavier marche toujours.
- **Piège : une nouvelle fenêtre doit être déclarée dans `src-tauri/capabilities/default.json`** (liste `windows`). Sans ça, sa page ne peut ni appeler les commandes ni écouter les événements : elle s'affiche vide, sans erreur visible. C'était la vraie cause des aperçus « noirs » (le panneau s'affichait mais restait vide) ; le « trou dans le verre » ci-dessus reste nécessaire pour que les miniatures (dessinées sous la page) se voient.
- **Le lecteur média entre et sort du dock en s'animant** : sa section passe de `0fr` à `1fr` (largeur), avec fondu et léger zoom, son séparateur dedans ; le dock suit puisque sa fenêtre est redimensionnée à chaque changement de largeur du contenu. À la sortie, la section garde le dernier titre pendant qu'elle se ferme. Courbe sans rebond (`--collapse-ease`), `prefers-reduced-motion` respecté.
- **Miniatures en « cover »** (`previews.rs`, `cover_source`) : une fenêtre qui n'a pas le ratio de sa case est recadrée par Windows (`DWM_TNP_RECTSOURCE`) au lieu d'être réduite avec des bandes vides : toute la hauteur et le milieu quand elle est plus large que la case, toute la largeur et le haut quand elle est plus haute. Vaut pour l'aperçu au survol et pour le Démarrer (même code). Testé sur 3 cas.
- **Les miniatures DWM sont dessinées AU-DESSUS de la page** (testé : un fond rouge plein sur la case reste invisible). Corrige la note plus haut sur « sous la page » : le trou dans le verre n'est donc pas nécessaire, il est juste inoffensif. Conséquence : la page **ne peut pas arrondir les coins** d'une miniature (ni par masque, ni en les recouvrant). Les miniatures ont donc des coins carrés, entourés du cadre de verre arrondi. Pistes si on veut des coins ronds : une fenêtre calque par-dessus qui dessine les 4 coins, ou capturer la fenêtre en image au lieu d'une miniature DWM (plus lourd).
- **Zoom des aperçus** : `--preview-zoom` (1,12 par défaut) recadre la fenêtre plus serré (milieu et haut conservés), appliqué dans `previews.rs`.
- **Les miniatures débordent de 2 px sous le cadre de verre** (`BLEED_PX` dans `previews.rs`) : la page et Windows n'arrondissent pas les positions pareil, ce qui laissait 1 à 2 px de verre vide entre la miniature et le cadre. Le zoom par défaut est revenu à 1 (`--preview-zoom`).


## 2026-12-05 : démarrage automatique avec Windows

- **Décision** : une fois installé chez l'utilisateur, WindDock s'ouvre automatiquement au démarrage de Windows. Activé par défaut à l'installation (étape 8), décochable dans l'assistant et dans les réglages.
- **Registre** : valeur `Run` dans `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (déjà autorisée par la règle n° 2, sans droits administrateur), retirée à la désinstallation. Rien n'est écrit tant que l'étape 8 n'est pas faite.

## 2026-12-05 : miniatures = images capturées, plus de miniatures DWM

- **Pourquoi** : une miniature DWM est toujours un rectangle dessiné au-dessus de la page : impossible de l'arrondir, et un écart de 1 à 2 px subsistait avec le cadre (arrondis de position différents entre la page et Windows). Le débord `BLEED_PX` n'était qu'un pansement.
- **Maintenant** : `shots.rs` (`capture_window`) dessine la fenêtre dans un bitmap avec `PrintWindow` (`PW_RENDERFULLCONTENT`), la réduit (moyenne des pixels) et renvoie un PNG en data URL ; `WindowShot.tsx` l'affiche en `<img>` (`object-fit: cover`, haut conservé, zoom `--preview-zoom`) dans un cadre aux coins concentriques à ceux de la carte (`rayon de la carte - cadre de verre`). Rafraîchi chaque seconde, sans clignoter (l'ancienne image reste jusqu'à la suivante). `previews.rs` et les commandes `set_previews` / `clear_previews` sont supprimés ; le verre n'a plus de « trou ».
- **Vitesse** (1 à 2 s au premier affichage, signalé par le mainteneur) : réduction faite par GDI (`StretchBlt` en `HALFTONE`) au lieu d'une boucle Rust, PNG en compression rapide, crates `png` et `fdeflate` optimisés même en build dev (`Cargo.toml`), et dernière image de chaque fenêtre gardée en mémoire par la page pour une réouverture immédiate.
- **Limites** : ce n'est plus du temps réel pur (1 image/s) ; une fenêtre qui refuse `PrintWindow` (certains jeux, contenu protégé) donne une case vide. Nouvelle fonctionnalité du crate `windows` : `Win32_Storage_Xps` (aucun nouveau crate).

## 2026-12-05 : widgets, premier widget Météo

- **Forme** : un widget est une petite fenêtre de verre à part (`widget-weather-<id>`, `widgets.rs`, `src/widgets/`), **sur la ligne du dock** : même hauteur, même bas, donc dans la bande déjà réservée (il ne recouvre jamais une fenêtre maximisée). Même verre (classe `.bar` du dock composée), mêmes variables du thème (`--widget-*` en plus). Il s'affiche et se cache avec le dock de son écran (dock caché, plein écran : `widgets::follow_dock`).
- **Déplacement** : glissé horizontalement comme le dock (fil Rust qui suit la souris, `start_widget_drag`), borné aux marges de l'écran, position écrite par écran dans `config.json` (`monitors.<id>.widgets.weather.x`, pixels logiques depuis la gauche de l'écran ; absent = à gauche). Pas d'aimantation ni d'évitement du dock pour l'instant.
- **Par écran, mais écran principal seulement pour l'instant** (demande du mainteneur : c'est l'écran paysage). La config est déjà par écran, il suffira d'élargir `widgets::reconcile`.
- **Météo** : Open-Meteo (gratuit, sans clé, sans nouvelle dépendance : `fetch` depuis la page, CSP non restreinte), rafraîchie toutes les 15 min, nouvel essai chaque minute en cas d'échec. **Position : ville saisie par l'utilisateur** (choix du mainteneur) dans les réglages (page de l'écran principal, recherche par le géocodage Open-Meteo) ; aucune localisation automatique, ni Windows ni IP. Seules les coordonnées de la ville choisie partent sur Internet ; un texte le dit dans les réglages.

## 2026-12-05 : lecteur média, les clips courts ne prennent plus la main

- **Constat mesuré** (musique sur YouTube Music + vidéo sur X dans Brave) : un navigateur Chromium n'a **qu'une session média Windows pour tous ses onglets**, et elle bascule sur la dernière vidéo lancée. La vidéo X y arrive avec un titre, un « artiste » (l'auteur) et le type « Musique » : seule la **durée** la distingue (43 s contre 277 s pour le morceau).
- **Règle** (`media.rs`) : une session de moins de 150 s **sans album** est un clip de fil d'actualité et ne prend jamais le lecteur. Une durée inconnue (direct, lecteur muet) compte comme un vrai média. Parmi les vraies sessions : celle qui joue d'abord (la session courante de Windows en priorité), sinon une en pause.
- **Pendant le clip** : le lecteur garde le dernier vrai média (titre, pochette, état de lecture), **sans boutons**, puisqu'ils agiraient sur le clip (la session du navigateur pointe sur lui). Il l'oublie quand l'appli n'a plus de session. Limite : tant que Brave reste sur le clip (même en pause), on ne peut pas piloter la musique depuis le dock ; elle revient dès que le navigateur rend sa session à la musique (changement de morceau, lecture relancée).

## 2026-12-05 : widgets aimantés au dock, page de réglages dédiée

- **Ancrage** (`WidgetAnchor` dans `config.rs`) : `right` (par défaut, collé à 10 px à droite du dock), `left`, ou `free` (à `x`). Un widget collé suit le dock quand il grandit, rétrécit ou glisse (`Drag::place` appelle `widgets::follow_dock`). En glissant, il s'aimante à un côté du dock à moins de 40 px logiques (hystérésis comme le dock).
- **Réglages** : page « Widgets » dans la barre latérale (et non plus dans « Écran 1 »), qui règle les widgets de l'écran principal. La ville n'est plus affichée sur le widget (dans l'infobulle seulement).

## 2026-12-05 : collage animé des widgets, jamais sur le dock, miniatures de taille fixe

- **Mouvement du widget** : un ressort (`widgets.rs`) : sans rebond quand il suit la souris (`FOLLOW_OMEGA`), plus lent avec un léger rebond quand il se colle au dock (`STICK_OMEGA`, `STICK_DAMPING`), effet « aimant ». Fin du mouvement bornée à 700 ms.
- **Jamais sur le dock** (`choose`) : une position qui chevaucherait le dock pousse le widget vers le côté le plus proche ; même chose au placement si le dock a grandi sous un widget libre. Écart widget-dock porté à 22 px logiques.
- **Miniatures** : l'image d'une fenêtre est en position absolue dans sa case (`WindowShot.module.css`) : la case garde la taille et les proportions de la tuile, quelle que soit la forme de la fenêtre (avant, l'image imposait sa hauteur et les tuiles différaient).

## 2026-12-05 : fenêtres du Démarrer côte à côte d'abord

- `useFitGrid` (`StartScreen.tsx`) prend le plus de colonnes possible tant que les tuiles restent à 85 % au moins de la plus grande taille possible (`SIDE_BY_SIDE_TOLERANCE`). Avant, à égalité (souvent : toutes atteignent `--start-tile-max`), une seule colonne gagnait et les fenêtres s'empilaient.

## 2026-12-05 : collage du widget plus sobre

- Le rebond était trop fort quand le widget passait d'un côté du dock à l'autre (long trajet avec le ressort à rebond). Désormais un trajet de plus de deux fois l'aimant glisse sans rebond (`FOLLOW_OMEGA`, amortissement critique) ; le rebond ne reste que pour les derniers pixels d'un collage, et il est plus discret (`STICK_DAMPING` 0,5 -> 0,7).

## 2026-12-05 : look « graphite profond » pour le dock et les widgets

- **Choix du mainteneur** parmi trois directions maquettées (verre givré, graphite profond, îlots) : **graphite profond**. Matière presque opaque et sombre (`--bar-tint` 16/17/22 à 86 %), reflet discret sur la moitié haute (`--bar-sheen`), liseré plus clair en haut (`--bar-ring`), ombre intérieure douce. Un seul accent bleu : tuile bleue du bouton Démarrer (`--start-plate`), trait bleu sous l'app active (`--indicator-*`), touche lecture/pause ronde et bleue (`data-primary`, `--media-primary-*`). Boutons système sur de petites pastilles (`--system-plate`).
- **Widget Météo** : tuile colorée selon le temps (`--weather-<ciel>`, nuit à part), libellé du ciel au-dessus, température en grand avec le min/max à côté.
- **Pas encore fait** : l'ombre portée de la maquette (la fenêtre du dock est coupée à sa taille : il faudrait l'agrandir de quelques pixels tout autour). Les pop-ups gardent leur look actuel.

## 2026-12-05 : ombre portée, dock plus bas, pop-ups en graphite

- **Ombre portée** : les fenêtres du dock et des widgets sont agrandies de `--dock-shadow-space` (16 px logiques, lu par `theme.rs`, borné 0 à 20) sur chaque côté ; la page dessine le dock à l'intérieur (`.bar` en retrait) avec `--bar-drop-shadow`. Côté Rust, `dock_metrics` / `dock_rect_at` travaillent sur la fenêtre, et `bars::geometry` renvoie le dock **visible** (sans la marge) : pop-ups, aperçus, dock caché, cadre du centre et widgets se calent donc sur le dock réel. Les widgets calculent en coordonnées visibles et ajoutent la marge au placement (`widgets::show_at`).
- **Plus bas** : dock 72 px (portrait 60), boutons 48, icônes 36, Démarrer 44 ; widget avec tuile de 40 px.
- **Pastilles des boutons système retirées** (demande du mainteneur). **Espace à gauche de la tuile Démarrer** (`--start-plate-gap`, 6 px).
- **Pop-ups** : même matière graphite que le dock (rôles `--surface-glass`, `--glass-sheen`, `--ring-glass` changés ; le dock y renvoie).

## 2026-12-05 : marges égales, arrondi proportionnel, réglages en graphite

- **Marges** : le côté du dock a la même marge que le dessus et le dessous de la tuile Démarrer (`--bar-padding` = (hauteur - tuile) / 2, en portrait aussi) ; idem pour le widget autour de sa tuile météo. L'espace séparé avant la tuile Démarrer est retiré (la marge égale le remplace).
- **Arrondi différent entre les écrans** : ce n'était pas la résolution (le DPI agrandit tout le dock, arrondi compris, dans la même proportion), mais le dock portrait plus bas (60 px contre 72) avec le même rayon fixe : il paraissait plus rond. Le rayon est maintenant proportionnel à la hauteur (`--bar-radius-ratio`, 0,33 ; `--bar-radius-portrait`).
- **Réglages** : fond graphite profond (`--ink-window`), cartes avec le liseré du dock (`--settings-card-ring`), page courante en plaque bleue douce avec liseré bleu au lieu d'un bleu plein, tuiles de la barre latérale éclairées comme la tuile Démarrer.

## 2026-12-05 : apps épinglées et ordre identiques sur tous les docks

- **Exception voulue par le mainteneur** à la règle « tout réglage de barre est par écran » : les apps épinglées et leur ordre sont **les mêmes sur chaque dock**. Ils sont rangés avec l'écran principal (`monitors.<principal>.pinned` et `app_order`) ; `Config::monitor_for` les donne à tous les écrans, et `set_apps` écrit toujours dans l'écran principal puis met à jour toutes les barres. Ce qui avait été épinglé sur un autre écran est ignoré.
- **Réglages** : marges des cartes égales (6 px en haut et en bas en plus de la hauteur des lignes, 14 px sur les côtés et sous le dernier bloc), rangées de boutons sous un filet comme les lignes.

## 2026-12-05 : le widget suit la position réelle du dock

- **Bug** (signalé par le mainteneur) : après un changement de thème, le widget restait plus haut que le dock. Il se calait sur la place *demandée* au dock (`targets`), qui peut différer de sa place réelle quand le dock est déplacé par un autre chemin (le shell après un changement de hauteur, `keep_in_place`).
- **Correction** : `widgets::dock_rect` lit la fenêtre du dock elle-même (position et taille réelles, moins la marge d'ombre), et chaque `Moved` / `Resized` d'un dock replace ses widgets (`widgets::dock_moved`, depuis `lib.rs`).

## 2026-12-05 : widgets animés comme le dock, liste de cohérence

- **Animation** : avec le dock caché, le widget apparaissait et disparaissait sans animation. `bars::reveal` / `conceal` envoient maintenant `dock-visible` aussi aux widgets du dock (`widgets::emit_visible`), et la page du widget joue la même animation (`useDockVisible`, `.bar[data-hidden]` composé). `WidgetContext.auto_hide` donne l'état de départ.
- **Liste de cohérence** ajoutée à `AGENTS.md` (demande du mainteneur) : ce que l'agent vérifie seul, en suivant le code, avant de rendre (dock ⇄ widgets, deux écrans, chemins qui déplacent une fenêtre, thème, composants partagés, FR/EN).
- **Trouvé en appliquant la liste** : avec le dock caché, aller vers le widget faisait disparaître le dock (et le widget), car seule la zone du dock le retenait. `autohide.rs` garde maintenant le dock tant que la souris est sur un de ses widgets ou qu'un widget est glissé (`widgets::holds_dock`).

## 2026-12-05 : une fenêtre maximisée n'est pas du plein écran

- **Bug** (signalé par le mainteneur) : avec la barre native et le dock cachés, une fenêtre maximisée (Brave) couvre tout l'écran, et `fullscreen.rs` la prenait pour du plein écran : le dock ne remontait plus au bord bas.
- **Correction** : une fenêtre maximisée (`IsZoomed`) n'est jamais du plein écran. Le vrai plein écran (F11, vidéo, jeu) n'est pas « maximisé » : Chromium restaure la fenêtre avant de passer en plein écran. Les widgets suivent (ils dépendent du dock).

## 2026-12-05 : la première release publique inclut le cycle de vie

- **Décision du mainteneur** : pas de deadline, la qualité d'abord. Pas de bêta minimale : la première release publique (v1.0) comprend l'installeur (étape 8) **et** les mises à jour automatiques, la désinstallation propre et le signalement de bugs (étape 9). La liste du jalon est en tête de `TASKS.md`.

## 2026-12-05 : « Signaler un bug » (étape 9c), licence MIT, README

- **Journal** : l'app n'avait que des `eprintln!` (rien de gardé). Ajout de `bug_report.rs` : la macro `log_error!` remplace ces `eprintln!`, écrit toujours sur stderr et garde les 200 dernières lignes dans un tampon circulaire en mémoire. Pas de fichier de log, pas de nouvelle dépendance (`tracing` n'est pas utilisé).
- **Données perso** : retirées par défaut côté Rust avant d'arriver dans la page (dossier `%USERPROFILE%` sous ses trois écritures, nom d'utilisateur et nom de l'ordinateur en mots entiers). Le journal n'est joint que si l'utilisateur active l'option, et tout reste modifiable.
- **Envoi** : rien ne part tout seul. Le bouton ouvre le navigateur sur `https://github.com/halilxdev/WindDock/issues/new` avec titre et corps pré-remplis, via `open_target` dont la liste blanche accepte maintenant ce préfixe exact. URL gardée sous 7000 caractères : on coupe d'abord les lignes de journal les plus anciennes, puis les textes. Les titres de sections du ticket sont en anglais (format du dépôt, comme `.github/ISSUE_TEMPLATE/bug_report.md`), ce n'est pas du texte d'interface.
- **Version de Windows** : lue dans `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` en **lecture seule** (règle n° 2 respectée : rien n'est écrit). Build ≥ 22000 = Windows 11 (le registre dit encore « Windows 10 »).
- **Licence** : MIT (`LICENSE`, `package.json`, `Cargo.toml`).
- **`WINDDOCK_BACKDROP`** : déjà retirée du code (voir l'entrée sur la suppression du flou du dock) ; il n'en reste qu'une mention périmée dans `docs/STATE.md`.

## 2026-12-05 : mises à jour automatiques proposées, jamais imposées (étape 9a)

- **Choix du mainteneur** : l'app **propose** la mise à jour. Un bouton discret apparaît sur le dock (même principe que l'avertissement de config) ; son pop-up montre la version, la date et les notes, et rien n'est téléchargé avant le clic sur « Installer et redémarrer ». Réglages → Général : version actuelle et « Rechercher des mises à jour ».
- **Plugin officiel** `tauri-plugin-updater` (nouvelle dépendance), piloté par des commandes Rust (`updates.rs`) : pas de paquet npm en plus, et le front n'a aucun droit direct sur l'installation. Signature obligatoire (minisign) : la clé publique est dans `tauri.conf.json`, la clé privée seulement dans les secrets GitHub (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`), jamais dans le dépôt.
- **Adresse** : `https://github.com/halilxdev/WindDock/releases/latest/download/latest.json` ; seule la dernière release **publiée** compte, le workflow crée un brouillon que le mainteneur relit et publie. Notes de version = message du tag annoté.
- **Clé provisoire** : tant que `pubkey` contient `WINDDOCK_UPDATER_PUBKEY_PLACEHOLDER`, aucune vérification n'a lieu (pas d'erreur affichée) et le workflow de release refuse de construire.
- **Quand** : versions release seulement (`cfg!(debug_assertions)` faux), 1 min après le démarrage puis toutes les 6 h. Le bouton manuel marche aussi en dev, pour tester l'affichage.
- **`createUpdaterArtifacts` hors de `tauri.conf.json`** (dans `tauri.release.conf.json`, passé par `--config` dans le workflow) : avec lui, un build exige la clé privée ; sans lui, `npm run tauri build` en local continue de marcher.
- **Installation** : mode `passive` (petite fenêtre de progression, sans questions), l'installeur relance WindDock. Le plugin termine le processus par `std::process::exit`, ce qui saute le chemin de sortie normal : le hook `on_before_exit` restaure donc la barre native et libère les AppBars (règle n° 1) ; le gardien (`--restore-taskbar-after`) reste un filet de plus.

## 2026-12-05 : étapes 8 et 9b, installeur NSIS et désinstallation propre (Claude Code / claude-opus-5-5)

- **Installeur** : `tauri.conf.json` ne produit plus que l'installeur NSIS (`targets: ["nsis"]`), installation **par utilisateur** (`installMode: "currentUser"`, dans `%LOCALAPPDATA%\WindDock`, sans droits administrateur), anglais et français avec choix de la langue, raccourci dans le menu Démarrer (fourni par le modèle de Tauri). Pas de `createUpdaterArtifacts` ici : les mises à jour (9a) ont leur propre fichier de config.
- **Démarrage avec Windows (règle n° 2)** : clé `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, valeur `WindDock` = chemin de l'exe entre guillemets. **Documentée** ici ; **annulable** (décochable dans Réglages > Général, et retirée à la désinstallation, par notre hook et par le modèle de Tauri) ; **nécessaire** (c'est le mécanisme standard de Windows pour lancer une appli à l'ouverture de session). Réglage racine `start_with_windows` de `config.json`, **activé par défaut**. `autostart.rs` l'applique au démarrage et à chaque changement de `config.json`, **seulement en build release** : `tauri dev` n'inscrit jamais l'exe de développement. Il n'écrit que si la valeur diffère. L'installeur n'a pas de case à cocher dédiée (il faudrait un modèle NSIS personnalisé) : c'est l'appli, lancée à la fin de l'installation, qui inscrit la valeur.
- **Fermer l'appli sans laisser la barre native cachée** : tuer les processus `WindDock.exe` (ce que fait le modèle de Tauri) tuerait aussi le gardien, qui porte le même nom d'exe. Nouvel argument `--quit` (`lifecycle.rs`) : il active l'événement nommé `Local\WindDock.Quit`, l'appli en cours quitte par le chemin normal (`app.exit(0)`, qui restaure la barre native), puis il attend sa fin (6 s max), laisse 1,5 s au gardien et réaffiche lui-même les barres natives en dernier filet. Les hooks NSIS (`src-tauri/windows/hooks.nsh`) l'appellent avant l'installation par-dessus et avant la désinstallation, avant la vérification « appli en cours » du modèle. Limite connue : une appli figée qui ne répond pas sera tuée avec son gardien ; si la barre native reste en « masquer automatiquement », la remettre dans les paramètres de Windows (ou `Ctrl+Alt+Shift+F12` avant).
- **Désinstallation depuis « Applications installées »** : le hook retire la valeur `Run`, puis demande (oui / non, non par défaut, en français ou en anglais selon la langue de l'installeur) s'il faut supprimer aussi les réglages et les thèmes (`%APPDATA%\com.winddock.app`) ; « oui » coche la case « supprimer les données de l'appli » du modèle de Tauri, qui fait la suppression. Pas de question si cette case est déjà cochée, en mode silencieux ou passif, ni pendant une mise à jour. Le hook est inclus avant les fichiers de langue de NSIS : pas de `LangString` possible, le texte est choisi à l'exécution selon `$LANGUAGE`.
- **Désinstallation depuis l'appli** : bouton « Désinstaller WindDock… » dans Réglages > Général (`LifecycleSection.tsx`), avec confirmation ; il lance `uninstall.exe` à côté de l'exe puis quitte proprement. Désactivé, avec une note, en build de développement ou sans désinstalleur.
- **Reste à tester par le mainteneur** : installer, vérifier la valeur `Run` et le démarrage à l'ouverture de session, installer par-dessus l'appli lancée, désinstaller depuis Windows et depuis l'appli (la barre native doit revenir dans tous les cas).

## 2026-12-05 : README principal en anglais

- **Décision du mainteneur** : `README.md` est en anglais (dépôt public, portfolio), avec en première ligne un lien vers `README.fr.md`. Les réponses ouvertes des agents sont tranchées : le README promet la restauration de la barre native en cas de plantage (panic hook + processus de garde), les titres de section des tickets de bug restent en anglais, `preview-mock.js` et `preview.html` (restes de dev non suivis) sont supprimés.

## 2026-12-05 : icône du programme

- **Choix du mainteneur** : piste A « le dock » (tuile graphite, petit dock en verre, touche Démarrer bleue), parmi trois propositions. La source est `src-tauri/icons/source/icon.svg` (rendu 1024 px : `icon-1024.png`) ; toutes les tailles Windows sont générées par `npx tauri icon src-tauri/icons/source/icon-1024.png` (dossiers Android et iOS supprimés, inutiles).

## 2026-12-05 : démarrage avec Windows par une tâche planifiée

- **Constat du mainteneur** : WindDock apparaissait 15 à 20 s après la saisie du mot de passe. Mesuré : Explorer lancé à 17:36:09, WindDock à 17:36:30. C'est Windows qui retarde volontairement les programmes de la clé `Run`.
- **Choix du mainteneur** (parmi : tâche planifiée, `StartupDelayInMSec=0` qui accélère tous les programmes de démarrage du PC, garder `Run`) : une **tâche planifiée** `WindDock`, déclenchée à l'ouverture de session de l'utilisateur, droits normaux, priorité normale (4, au lieu de 7 par défaut), sans limite de durée (72 h par défaut). Créée par `schtasks.exe /Create /XML` : pas de droits administrateur (vérifié avec une tâche d'essai depuis une session non élevée), et nous n'écrivons rien dans le registre. L'ancienne valeur `Run` est supprimée si elle existe (sinon une seconde copie démarrerait en retard). Le hook NSIS supprime la tâche à la désinstallation, ainsi que la valeur `Run` laissée par les anciennes versions.
- **Explorer pas encore prêt** : lancée plus tôt, l'appli peut précéder la barre d'Explorer contre laquelle elle place les docks. `appbar::wait_for_shell` attend `Shell_TrayWnd` (60 s au plus), puis 1,5 s pour les barres des autres écrans.
- **Focus au premier appui sur la touche Windows** : le Démarrer de WindDock s'ouvrait, mais le texte tapé partait dans le Pense-bête : Windows refusait de donner le premier plan (son verrou anti-vol de focus). Deux filets ajoutés : le processus du hook clavier, qui vient de recevoir la touche, appelle `AllowSetForegroundWindow` pour l'appli ; et `force_foreground`, si Windows refuse encore, maintient Alt enfoncé pendant la demande (méthode connue qui lève le verrou ; Alt est relâché une fois notre fenêtre devant, l'autre appli ne voit pas d'Alt seul).
- **Abandonné le jour même** : Microsoft Defender a mis l'appli installée en quarantaine (`Behavior:Win32/Execution.A!ml`, gravité « grave ») dès sa création de la tâche : un exe non signé qui écrit un XML dans `%TEMP%` et lance `schtasks /Create` pour se relancer à chaque session ressemble trop à la persistance d'un malware. **Retour à la valeur `Run` de `HKCU`** (jamais signalée) : on accepte le délai de Windows. On ne reprendra la piste de la tâche planifiée (API COM du Planificateur plutôt que `schtasks.exe`) qu'avec un exe signé. Restent en place : l'attente de la barre d'Explorer (sans effet quand elle est déjà là) et le correctif du focus.

## 2026-12-05 : une seule instance de WindDock

- **Bug trouvé par le mainteneur** : relancer WindDock depuis le menu Démarrer pendant qu'il tourne ouvrait une seconde copie complète (docks en double, barre native gérée deux fois).
- **Décision** : mutex nommé `Local\WindDock.Instance` pris au lancement (`lifecycle::run_if_second_instance`, avant Tauri, après les modes auxiliaires `--quit`, `--key-helper` et le processus de garde, qui sont le même exe). Un second lancement ne démarre rien : il signale l'événement `Local\WindDock.Show`, l'appli en cours ouvre ses réglages (geste attendu d'un utilisateur qui « relance » l'appli), et il quitte. Fait avec la crate `windows` déjà présente, sans le plugin `single-instance` de Tauri (pas de nouvelle dépendance). En développement, les noms contiennent `.Dev.` : `tauri dev` n'est pas bloqué par une copie installée.

## 2026-12-05 : WindDock figé, journal sur disque et garde anti-blocage

- **Constat** (machine du mainteneur) : deux WindDock complets tournaient, la seconde lancée par la première (lancement de « WindDock » depuis son propre Démarrer, avant le correctif de l'instance unique), chacune avec son gardien et son hook clavier ; les deux étaient « ne répond pas ». Aucune trace : le journal n'existait qu'en mémoire.
- **Cause la plus probable** (déduite du code, non reproduite) : `appbar::force_foreground` partage la file de saisie de la fenêtre au premier plan (`AttachThreadInput`). À un appui sur la touche Windows, les deux instances ouvraient leur Démarrer et s'attachaient chacune à l'autre ; partager la file d'un fil bloqué bloque aussi le sien. Autres appels qui attendent un programme figé sans limite : `ShowWindow` sur la fenêtre d'une autre appli (clic dans le dock, commande exécutée sur le fil principal) et `PrintWindow` (miniatures, un fil de plus bloqué chaque seconde).
- **Corrections** : instance unique (entrée précédente) ; `force_foreground` ne s'attache jamais à une fenêtre figée (`IsHungAppWindow`) ; clic du dock en `ShowWindowAsync` ; pas de capture d'une fenêtre figée.
- **Filets** : `hang_guard.rs` : un fil demande chaque seconde un signe de vie au fil principal ; après 10 s sans réponse, la barre native est réaffichée (règle n° 1 : une appli figée n'est pas morte, le gardien n'agissait pas) et l'événement est écrit au journal ; au retour, le réglage de `config.json` est réappliqué. `Ctrl+Alt+Shift+F12` termine le processus 3 s après sa demande de fermeture si celle-ci n'aboutit pas.
- **Journal sur disque** : chaque ligne de journal (erreurs, démarrage, fermeture, panic, second lancement, blocage) est aussi ajoutée, avec l'heure UTC et le pid, à `%LOCALAPPDATA%\com.winddock.app\winddock.log`, renommé en `winddock.old.log` au-delà de 512 Ko. Le fichier ne quitte jamais l'ordinateur ; le signalement de bug continue d'utiliser les lignes en mémoire, nettoyées des données perso.

## 2026-12-07 : épingler depuis la recherche, une même app reconnue sous deux identités
- **Problème** : un résultat de recherche est connu par son identifiant du menu Démarrer, ses fenêtres par leur exécutable. Comparer les clés seules donnerait deux boutons dans le dock.
- **Décision** : `isSameApp` (`src/bar/apps.ts`) compare la clé, puis l'AppUserModelID, puis le fichier exe quand l'identifiant est un chemin. Utilisée par le dock, le Démarrer et (via `refersTo`) l'aperçu au survol.
- **Limite** : une app dont l'identifiant du menu Démarrer n'a aucun lien avec sa fenêtre apparaîtrait deux fois.

## 2026-12-07 : le dock reste visible au-dessus du Démarrer
- **Demande du mainteneur** : voir le dock même dans le Démarrer, y compris en « Dock caché ».
- **Décision** : le Démarrer reste plein écran (flou partout), le dock et ses widgets passent au-dessus (`bars::show_over_start`), le contenu du Démarrer réserve leur hauteur. Un clic sur le dock ferme le Démarrer. Vaut aussi au-dessus d'une fenêtre en plein écran.

## 2026-12-07 : gel à l'ouverture du Démarrer (interblocage)
- **Bug** (signalé par le mainteneur) : WindDock gelait à l'ouverture du Démarrer. `widgets::holds_dock`, appelé par un fil de surveillance, interrogeait les fenêtres (ce qui attend le fil principal) en gardant le verrou des widgets, que le fil principal prenait au même moment pour remonter le dock.
- **Règle** : ne jamais garder un verrou pendant un appel à une fenêtre Tauri ; copier ce qu'il faut, relâcher, puis appeler.

## 2026-12-07 : le menu Démarrer natif revient avec la touche Windows (en cours)
- **Signalé par le mainteneur.** Le processus auxiliaire tournait ; cause non établie.
- **Défaut trouvé à la lecture et corrigé** : un relâchement jamais vu (`Win+L`) laissait la touche « enfoncée » avec un raccourci en cours, et l'appui suivant ouvrait le menu natif. Un appui de plus de 1,5 s après le précédent est désormais un nouvel appui. Non reproduit : rien ne prouve que c'est le cas signalé.
- **Diagnostic temporaire** (`trace_lone_key` dans `keyhook.rs`) : le journal note ce que devient chaque touche Windows (jamais les autres touches). **À retirer** une fois la cause établie.

## 2026-12-07 : un seul ordre pour les épinglées, dans le Démarrer et les docks
- **Demande du mainteneur** : réordonner les apps épinglées dans le Démarrer comme sur le dock.
- **Décision** : le Démarrer affiche les épinglées dans l'ordre du dock (`app_order`) et les glisser change cet ordre ; les apps ouvertes non épinglées gardent leur place. Les « plus utilisées » restent triées par usage.

## 2026-12-07 : un banc d'aperçu versionné (`tools/preview/`)
- **Pourquoi** : un agent ne voit pas l'écran. La page de prévisualisation d'une session passée était jetable et a été perdue.
- **Décision** : les vraies pages React, une fausse API Tauri (données inventées, aucune marque, aucun réseau, horloge fixe) et des captures par Edge ou Chrome sans fenêtre, pilotés par le protocole DevTools. Aucune dépendance ajoutée. Rien n'entre dans l'application.
- **Usage** : `node node_modules/vite/bin/vite.js build --config tools/preview/vite.config.mjs` puis `node tools/preview/shot.mjs <dossier> [préfixe...]` ; la liste des vues est dans `tools/preview/shots.mjs`.
- **Limites** : pas de vraie fenêtre Windows (flou du Démarrer simulé, DPI réels et branchement à chaud non testés). Vite ne gère pas les chemins réseau (`\\wsl.localhost`) : depuis WSL, construire à partir d'une copie sur un disque Windows.

## 2026-12-08 : « graphite vivant » : vague, reflet sur le verre, rebond au lancement
- **Choix du mainteneur** parmi trois directions (finitions seulement, nouvelle identité) : garder « graphite profond » et le rendre vivant. Principe : **calme au repos, vivant sous la souris** ; aucun halo ni mouvement permanent.
- **Vague** (`useDockWave`) : chaque bouton d'app reçoit `--wave` (0 à 1) selon sa distance au pointeur ; seuls des `transform` changent, donc ni mise en page ni fenêtre redimensionnée. Réglages de thème : `--icon-hover-scale` (1,5), `--icon-wave-radius` (2,2 emplacements ; 0 = seule l'icône survolée). Aux valeurs par défaut les voisines ne se chevauchent pas et débordent de quelques pixels au-dessus du dock, dans la marge d'ombre de la fenêtre ; avec de grandes icônes, la vague est réduite pour ne jamais être coupée.
- **Reflet** (`usePointerLight`) : `--light-x/y` suivent le pointeur sur le dock et les widgets, `--light-strength` (déclarée avec `@property`) fait le fondu. Du CSS seul, aucune capture d'écran. `--light-rim-alpha: 0` l'éteint.
- **Autres** : l'app lancée rebondit jusqu'à l'apparition de sa fenêtre (8 s au plus), le dock s'assemble au démarrage, les boutons d'apps prennent toute la hauteur du dock (cible plus facile).
- **Animations réduites** (réglage Windows) : ni vague, ni reflet, ni rebond ; un éclaircissement et un battement discret les remplacent.

## 2026-12-08 : animations d'ouverture, et pop-ups démontés à la fermeture
- **Animations** : un pop-up et un aperçu montent depuis leur bouton, le Démarrer s'assemble (recherche, tuiles une à une, applis, actions), une page de réglages glisse en place, un nouveau morceau fait entrer pochette et titre. Toutes coupées avec les animations réduites. Pas d'animation de fermeture : la fenêtre est cachée tout de suite, la retarder coûterait de la réactivité.
- **Bug de performance corrigé** : la fenêtre des pop-ups et celle de l'aperçu gardaient leur contenu une fois cachées. Le Démarrer et l'aperçu continuaient à **photographier chaque fenêtre une fois par seconde**, et les panneaux à interroger le son, le Bluetooth et le réseau, jusqu'au pop-up suivant. Le backend émet maintenant `popup-closed` et `hover-closed`, et la page démonte tout.
- **Format des textes** : le pourcentage et la ponctuation suivent la langue (`i18n/format.ts`) au lieu de la typographie française partout.

## 2026-12-08 : pop-ups et aperçus recentrés sur leur bouton
- **Bug** (trouvé à la lecture) : depuis l'ombre portée du dock, la page mesure l'ancre depuis le bord de **sa fenêtre** (marge d'ombre comprise) alors que le backend l'ajoute au bord du **dock visible** : tout s'ouvrait 16 px à droite du bouton, et la zone « souris encore sur le bouton » de l'aperçu était décalée d'autant.
- **Correction** : `bars::dock_x` convertit l'ancre dans `toggle_popup` et `show_hover_preview`. Les ancres calculées par le backend (Démarrer, Recherche) ne changent pas.

## 2026-12-08 : le dock tient toujours sur son écran
- **Défaut** (vu au banc d'aperçu) : la fenêtre est bornée à la largeur de l'écran moins les marges, mais la page l'ignorait. Écran portrait étroit ou grande échelle : le dock était **coupé** des deux côtés (horloge comprise).
- **Choix** : le backend envoie `max_width` dans `BarContext` ; la page ne montre que les applis qui tiennent et met les autres derrière « ⋯ », sous le plafond `max_apps` de l'écran. Pas de réduction des icônes : leur taille est un choix du thème.
- **Limite** : avec un widget à côté d'un dock déjà au maximum, ils peuvent encore se chevaucher.

## 2026-12-08 : croix et nombre d'onglets sur l'aperçu des fenêtres
- **Avant** : croix et pastille « 12 onglets » dans le pied de la tuile, car les anciennes miniatures DWM passaient au-dessus de la page. Elles coupaient les titres (« Mou… »).
- **Maintenant** que les aperçus sont des images (`shots.rs`), la croix est en haut à droite de l'aperçu (au survol, comme la vue des tâches de Windows) et la pastille en bas à droite. Même règle dans le Démarrer et l'aperçu au survol (`PreviewCard.module.css`).
- **Dernière rangée centrée** : les tuiles passent d'une grille à des rangées centrées, de largeur fixée par `useFitGrid`.

## 2026-12-08 : galerie de thèmes et thèmes fournis
- **Choix** : quatre thèmes en plus de Graphite (Cristal clair, Minuit, Aurore, Braise), au même format JSON que ceux de l'utilisateur, dans `src/themes/` et embarqués par `include_str!` : ils ne s'écrivent pas sur le disque et ne se modifient pas (« créer mon thème » en fait une copie complète, y compris ce que l'éditeur ne montre pas). Un fichier de l'utilisateur de même nom les remplace.
- **Galerie** : une carte par thème avec un vrai mini dock (mêmes classes CSS que le dock, icônes des applis ouvertes) : les variables de `tokens.css` sont déclarées aussi sur `[data-theme-scope]` pour que chaque carte calcule les siennes. La carte « créer » est la sixième.
- **Ajustements nécessaires** : `--popup-radius` borne l'arrondi des pop-ups (Minuit est en pilule) ; `--on-danger` pour le texte sur fond rouge (l'accent d'Aurore a un texte sombre) ; `--color-scheme` règle les contrôles natifs et la barre de titre (avant : elle suivait le réglage de Windows).
- **Limite** : sur Cristal, le flou plein écran du Démarrer garde la teinte sombre de `backdrop.rs` sous le voile clair du thème (rendu non vérifié sur Windows).

## 2026-12-08 : écran de bienvenue au premier démarrage
- **Choix** : une fenêtre en trois étapes (ce que fait WindDock, avec les deux orientations ; choix du thème, appliqué en direct ; gestes à connaître, dont le raccourci d'urgence). Elle n'apparaît qu'une fois : `welcome_shown` dans `config.json`, posé dès l'ouverture, et Réglages > Général la rouvre.
- **Effet à connaître** : toute config existante n'a pas ce champ, la fenêtre s'ouvre donc une fois après la mise à jour.
- **Pas d'option « lancer au démarrage »** ici : elle est dans l'installeur et les réglages.

## 2026-12-08 : le widget a toujours sa place à côté du dock
- **Défaut** (vu au banc d'aperçu, écran de 1280 px logiques, soit 1080p à 150 %) : le widget météo, activé par défaut, n'avait plus de place à droite d'un dock centré et était repoussé **par-dessus** (`rect_at` le garde dans l'écran).
- **Choix**, sans toucher au code qui déplace les fenêtres : le dock principal réserve la largeur du widget des deux côtés (`max_width`, les applis en trop passent dans « ⋯ »), mis à jour quand le widget change de largeur (`bars::make_room`) ; sous 1440 px logiques le widget est compact (icône et température). Un widget laissé libre (déplacé loin du dock) ne réserve rien.
- **Limite** : un dock poussé hors du centre par l'utilisateur peut encore laisser le widget sans place d'un côté.

## 2026-12-08 : images du README faites au banc d'aperçu
- **Choix** : `docs/images/` (`hero`, `themes`, `start`) est produit par `tools/preview/` (`compose.html` assemble plusieurs écrans) : la vraie interface, des applis et des fenêtres de démonstration, un fond d'écran dessiné. Reproductible, et sans aucune donnée personnelle (dépôt public). La légende le dit.
- **Refaire** : lancer les prises `readme-*` de `tools/preview/shots.mjs`, puis recopier les PNG dans `docs/images/`.
- **Limite** : le flou de Windows derrière le Démarrer est imité.

## 2026-12-08 : les pop-ups prennent la hauteur de leur contenu
- **Choix** : la taille demandée par le dock devient un maximum ; le panneau de verre est collé en bas de sa fenêtre et prend la hauteur de son contenu, le reste de la fenêtre est transparent. Rien ne redimensionne la fenêtre après coup (pas de saut ni de clignotement).
- **Conséquence** : la surveillance du clic à côté (`popup_guard.rs`) ne voit pas les clics dans la zone transparente ; la page les reçoit et ferme le pop-up. Le clic n'est pas transmis à la fenêtre derrière.
- **Exceptions** : la recherche garde toute sa hauteur (son champ ne doit pas bouger quand les résultats changent) et le Démarrer est plein écran.
- **Menu des applis** : « Nouvelle fenêtre » lance de nouveau le programme (`launch_app`) ; une appli à fenêtre unique revient simplement au premier plan. Pas de liste des fenêtres dans le menu : l'aperçu au survol la donne déjà.

## 2026-12-08 : un calendrier sur l'horloge
- **Pourquoi** : dans Windows, cliquer sur l'heure montre le calendrier ; l'horloge du dock ne faisait rien.
- **Choix** : le pop-up partagé (`calendar`), six semaines toujours affichées pour que ses flèches ne bougent pas, premier jour de la semaine de la région Windows (`Intl.Locale`, lundi à défaut), langue de l'interface pour les noms. Lecture seule : ni événements ni notifications.

## 2026-12-08 : un menu au clic droit sur le dock et le widget
- **Pourquoi** : WindDock remplace la barre des tâches, où le clic droit ouvre le Gestionnaire des tâches ; le dock ne répondait pas au clic droit hors des applis.
- **Choix** : le pop-up partagé (`dock-menu`) avec « Gestionnaire des tâches » (celui du dossier Windows, `open_task_manager`) et « Réglages de WindDock ». Le widget a le même menu (règle dock ⇄ widgets) : les pop-ups peuvent s'ancrer à un widget, et gardent alors son dock affiché.
- **Écarté** : « Afficher le bureau » (il faudrait simuler `Win+D`, avec le risque d'interférer avec la capture de la touche Windows).

## 2026-12-08 : les prévisions au clic sur le widget météo
- **Pourquoi** : une fois la ville choisie, un clic sur le widget ne faisait rien, alors qu'on attend d'y voir la suite.
- **Choix** : le pop-up partagé (`forecast`), aujourd'hui et cinq jours, minimales et maximales sur une même échelle, chance de pluie à partir de 30 %. Mêmes données et même confidentialité que le widget (Open-Meteo, seules les coordonnées de la ville), demandées au clic, avec la mention de la source.
- **Clic ou glisser** : un clic ne compte que si la souris n'a presque pas bougé entre l'appui et le relâchement, puisque la fin d'un glisser envoie aussi un clic.

## 2026-12-08 : un installeur aux couleurs de WindDock
- **Pourquoi** : l'installeur est le premier écran d'un nouvel utilisateur ; il montrait les images et l'icône par défaut de NSIS.
- **Choix** : `installerIcon` (l'icône de l'app), `sidebarImage` et `headerImage` dessinées au banc d'aperçu puis converties en BMP 24 bits sans dépendance (`tools/installer/to-bmp.mjs`). Aux tailles recommandées par NSIS : sur un écran à 150 % ou plus, Windows les agrandit (léger flou).

## 2026-12-08 : « dock » dans l'interface
Les textes disaient tantôt « barre » (bar), tantôt « dock » pour la même chose. Ils disent « dock » ; « barre des tâches » (taskbar) reste réservé à celle de Windows. Les noms dans le code et la config (`bar-<id>`, `elements`) ne changent pas.

## 2026-12-08 : la recherche trouve les pages des Paramètres Windows
- **Pourquoi** : un remplaçant du Démarrer doit répondre à « écran », « son » ou « mise à jour » comme la recherche de Windows.
- **Choix** : une liste fixe d'adresses `ms-settings:` (documentées par Microsoft), cherchées par le début des mots de leur nom et de mots-clés traduits, à partir de deux lettres, au plus cinq, après les applis. Ouvertes par `open_target`, déjà limitée à `ms-settings:` : aucune nouvelle commande, aucun accès au registre.

## 2026-12-08 : le centre de notifications depuis l'horloge
- **Pourquoi** : son bouton est dans la barre des tâches de Windows, masquée par WindDock ; seul le raccourci Win+N restait.
- **Choix** : une entrée dans le calendrier qui envoie Win+N (`SendInput`, marqué comme touche de WindDock pour que le hook de la touche Windows le laisse passer). Pas d'adresse `ms-actioncenter:`, dont le comportement sous Windows 11 n'est pas documenté. À vérifier sur la machine : si Windows ne l'ouvre pas quand sa barre est masquée, retirer l'entrée.

## 2026-12-08 : une animation du dock dans le README
- **Pourquoi** : la vague et le reflet sont ce qui donne envie, et une image fixe ne les montre pas.
- **Choix** : un PNG animé (`docs/images/wave.png`, ~1,6 Mo), que GitHub affiche, enregistré au banc d'aperçu (prise `readme-wave` : la souris balaie le dock, curseur dessiné) et encodé par `tools/preview/png.mjs` sans dépendance (seuls les changements visibles sont stockés). Pas de GIF : 256 couleurs dégraderaient le verre.

## 2026-12-08 : la visite propose le démarrage avec Windows
- **Pourquoi** : la roadmap veut l'option décochable dans l'assistant, mais l'installeur n'a pas de case (il faudrait un modèle NSIS personnalisé), et elle est activée par défaut : le nouvel utilisateur doit le savoir.
- **Choix** : à la dernière étape de la visite de bienvenue, le même interrupteur que dans les réglages (`StartupSetting`), sans nouvelle écriture dans le registre.

## 2026-12-08 : montrer les applis qui réclament l'attention
- **Pourquoi** : une fois la barre de Windows masquée, son clignotement orange (message reçu, fin de transfert, fenêtre qui n'a pas pu prendre le focus) disparaît avec elle.
- **Choix** : un hook shell (`RegisterShellHookWindow`, message `HSHELL_FLASH`), seul moyen d'entendre ce clignotement sans injection ; vérifié sur Windows 11 par un test manuel. Microsoft le dit « not intended for general use » : s'il disparaissait, le dock n'afficherait simplement rien (échec journalisé).
- **Limites** : l'état dure jusqu'au passage au premier plan (un `FLASHW_STOP` de l'appli n'est pas distinguable) ; le dock caché ne sort pas tout seul.

## 2026-12-08 : le nom d'une appli au survol, dans la fenêtre d'aperçu
- **Pourquoi** : l'infobulle grise de Windows jurait avec le verre ; le dock ne peut pas dessiner hors de sa fenêtre.
- **Choix** : la fenêtre d'aperçu au survol, à la taille du nom (mesuré dans la police du thème), avec le même délai et la même fermeture que les aperçus. Les autres boutons du dock gardent l'infobulle native.

## 2026-12-08 : la batterie des portables dans le dock
- **Pourquoi** : la barre de Windows la montrait ; masquée, un utilisateur de portable la perdait.
- **Choix** : `GetSystemPowerStatus` (fonctionnalité `Win32_System_Power` de la crate `windows`, pas de nouvelle dépendance), relu toutes les 10 s ; dans l'élément `system`, donc réglable par écran, et seulement s'il y a une batterie.

## 2026-12-08 : le dock s'arrête avant de recouvrir un widget collé
- **Défaut** (vu par le mainteneur) : le dock glissé vers le bord continuait après que le widget collé à ce côté eut touché la marge de l'écran, et passait dessus. C'était la limite notée plus haut (dock poussé hors du centre).
- **Choix** : les limites du dock comprennent la place des widgets collés (`widgets::stuck_room`), sur tous les chemins qui le placent (glissement, mise en place, réglages). Quand un widget apparaît, change de largeur ou disparaît, le dock se décale ou reprend sa place (`bars::refresh_place`, jamais pendant un glissement ni sous une fenêtre plein écran). Un côté sans place n'est plus proposé au widget : au lieu de revenir sur le dock, il va de l'autre côté.
- **Un widget libre ne bloque pas le dock** : poussé contre le bord, il passe de l'autre côté du dock.

## 2026-12-08 : un vrai flou arrondi derrière le dock (remplace « plus aucun flou Windows » pour le dock et les widgets)
- **Demande du mainteneur** : un fond « transparent mais granuleux et flou », un peu le verre d'Apple.
- **Choix** : le flou de Windows par `Windows.UI.Composition` (`Compositor::CreateHostBackdropBrush` sur une `DesktopWindowTarget` placée sous la page), ouvert aux fenêtres Win32 par l'attribut documenté `DWMWA_USE_HOSTBACKDROPBRUSH` (Windows 11). Découpé en rectangle arrondi à la forme que la page dessine et lui envoie ; teinte, contour et grain restent en CSS. Aucune capture d'écran, aucune API non documentée, pas de registre.
- **Mesuré avant de coder** (programme d'essai hors dépôt, mêmes tao et wry que l'app) : flou réel derrière une fenêtre transparente jamais activée, avec la page WebView2 au-dessus ; coins découpés et lissés, rien en dehors ; suit en direct ce que dessinent les applications modernes (par le compositeur). Un fond peint à l'ancienne (GDI) ne rafraîchit le flou qu'au prochain mouvement d'une fenêtre ; sous le dock il n'y a presque toujours que le fond d'écran.
- **Limites** : la force du flou est fixée par Windows. Coupé quand les « effets de transparence » de Windows sont désactivés ; absent avant Windows 11. Un thème peut le couper (`--bar-blur: none`).
- **Dépendance** : `windows-numerics` (les vecteurs de l'API de composition), déjà présente via la crate `windows` ; nouvelles features `System`, `UI_Composition*`, `UI_ViewManagement`, `Win32_System_WinRT*`.
- **Couleurs ravivées** (même jour) : le verre d'Apple sature ce qui est derrière ; un effet Direct2D (matrice de couleurs) s'applique au flou, décrit au compositeur par les interfaces `IGraphicsEffect` implémentées dans `glass.rs`. Mesuré : (180,110,110) devient (224,98,98), le gris ne bouge pas, en direct. Dépendance directe `windows-core` (macro `implement`), déjà présente via `windows`.

## 2026-12-08 : thèmes « Limpide » et « Invisible », tuiles et heure (demandes du mainteneur)
- **Invisible** : ni teinte, ni contour, ni ombre, seulement le flou. Pour que le flou n'ait pas de contour lui non plus, bord **fondu** : le compositeur n'adoucit pas une découpe, on empile 12 copies du flou de plus en plus petites dont les opacités se cumulent en courbe douce (`glass.rs`). Mesuré à l'écran : la couverture suit le calcul à 0,02 près. Couleurs non ravivées dans ce thème (sinon un rectangle apparaît sur un fond uni).
- **Dock caché + Invisible** : lecture retenue de la demande : pas de flou si une fenêtre d'application est sous le dock quand il sort, flou s'il n'y a que le bureau. Un dock toujours visible garde son flou. Réglable par thème (`--bar-glass-over-apps`).
- **Limpide** : Windows impose le rayon de son flou ; pour un flou « léger », les copies sont à 74 % (`--bar-glass-strength`) et le fond net transparaît.
- **Tuiles** : leur arrondi est une part de celui du dock, au lieu de valeurs fixes (la tuile météo ne suivait pas). Le widget reçoit aussi l'orientation de son écran, pour avoir les arrondis du dock portrait.
- **Heure au survol** : lueur centrée sans bord, à la place du fond rectangulaire.

## 2026-12-08 : nouveaux widgets dans la même fenêtre (demande du mainteneur : « ajoute des choses wow, un nouveau widget »)
- **Choix** : les widgets sont des sections d'une seule petite barre à côté du dock, pas une fenêtre chacun. **Pourquoi** : le placement, l'aimantation, le dock caché et le plein écran restent ceux, éprouvés, du widget météo ; deux fenêtres collées au même côté auraient demandé une logique d'empilement. La place reste mémorisée sous `widgets.weather` (configs existantes). Nouveaux widgets **désactivés par défaut**.
- **Système** : `GetSystemTimes` et `GlobalMemoryStatusEx` (documentées, sans droits particuliers, rien ne sort de l'ordinateur) ; nouvelle feature `Win32_System_SystemInformation` de la crate `windows`, aucune dépendance ajoutée.
- **Minuteur** : tout côté page (aucun Rust) ; la séance survit à un rechargement, pas à un redémarrage de Windows ; son de fin désactivable.
- **Place du dock** : elle comptait la largeur des widgets des deux côtés ; elle ne la compte plus qu'une fois, le dock se décalant déjà quand il le faut (plus d'applis visibles).

## 2026-12-08 : thème « Caméléon », couleurs tirées du fond d'écran de chaque écran
- **Choix** : l'API documentée `IDesktopWallpaper` donne l'image de **chaque** écran ; la page la réduit à 48×27 et en tire deux teintes. Chaque dock suit ainsi son propre fond d'écran, ce qui sert le but du projet (un dock par écran).
- **Vie privée** : lecture seule, rien ne sort de l'ordinateur, le chemin du fichier ne quitte pas `wallpaper.rs` (la page ne reçoit qu'une clé hachée et l'image).
- **Limites** : les pop-ups et le Démarrer gardent le verre neutre. Un fond animé par un autre logiciel donne son image fixe de repli.

## 2026-12-08 : choisir un fond d'écran depuis les réglages (demande du mainteneur)
- **Demande** : des fonds fournis (choisis par le mainteneur plus tard), adaptés à la résolution de chaque écran ; son image ; ou garder les siens.
- **Choix** : la page dessine le fond **à la taille exacte de chaque écran** (portrait compris), puis `IDesktopWallpaper::SetWallpaper` l'applique **à cet écran**. En attendant les images du mainteneur : sept dessins faits par code, sans droits tiers. Rien ne change sans un clic.
- **Pourquoi dessiner côté page** : un même fond se recompose selon la forme de l'écran au lieu d'être étiré, et aucune dépendance de traitement d'image n'est ajoutée.
- **Retour en arrière, obligatoire** : avant le premier changement, le fond de **chaque** écran est **copié** dans le dossier de l'app ; si celui de l'écran visé ne peut pas l'être, rien ne change. « Remettre » (Réglages) et la désinstallation (`--restore-wallpaper`, hook NSIS) le rendent. Un fond que l'utilisateur a changé depuis dans Windows n'est jamais écrasé. Fond uni avant : retour à la couleur unie.
- **Fermer WindDock ne retire pas le fond** : c'est un choix de l'utilisateur, comme s'il l'avait fait dans Windows.
- **Registre (règle n° 2)** : WindDock n'y écrit rien lui-même ; Windows enregistre le fond choisi dans `HKCU`, comme depuis ses propres paramètres. Annulable (« Remettre », désinstallation).
- **Limites** : un **diaporama** ou **Windows à la une** s'arrête quand on choisit un fond, et « Remettre » redonne l'image, pas le mode (à réactiver dans Windows ; la page le dit et y mène). La mise en page « Étendre » ou « Mosaïque » passe à « Remplir » le temps d'avoir un fond par écran, puis est rétablie. Un écran sans dock n'est pas redessiné après un changement de résolution (Windows recadre l'image).

## 2026-12-08 : un fond d'écran qui suit l'heure

- **« Au fil du jour »** (ajout « wow », pendant que le mainteneur laissait itérer) : le même paysage, dessiné par code, à la lumière du moment. C'est un fond comme les autres : il se choisit, s'enlève et se « remet » pareil.
- **Redessiné tous les quarts d'heure** par le dock de l'écran (un contrôle par minute). Un dessin coûte quelques dizaines de millisecondes ; un seul fichier par écran est gardé, et un essai refusé par Windows ne laisse rien sur le disque.
- **Rien sous un plein écran** (jeu, vidéo) : le fond attend sa fin.
- **Écran sans dock** : le premier dock s'en occupe (sans quoi le fond y resterait figé) ; il attend aussi qu'aucun écran ne soit en plein écran.
- Comme tout fond choisi dans WindDock, il reste tel quel quand l'app est fermée : il ne bouge plus jusqu'au prochain lancement.
- À vérifier sur un vrai bureau : le fondu de Windows à chaque changement, et la liste « images récentes » des réglages de Windows (elle ne doit pas se remplir de nos dessins).

## 2026-12-08 : widgets séparés ou groupés, sur chaque écran (demande du mainteneur)

- **Demande** : « des docks séparés pour chaque widget + transposables entre chaque écran […] Faut que les deux soient possibles. » Et le dock des widgets ne se déplaçait plus.
- **Cause du glissement cassé** : le placement cherchait une place collée au dock en prenant le dock **où il était** ; une fois le widget d'un côté, l'autre côté n'avait plus la place (le dock ne s'y était pas encore poussé) et n'était plus proposé, et le widget restait bloqué. Le choix se fait maintenant avec la place qu'aurait le dock **après** s'être poussé (`bars::DockLine::rect`), et chaque étape est couverte par un test.
- **Modèle** : par écran, `widgets.shown` (liste ordonnée), `grouped` (un seul dock, par défaut) et les places (`group`, ou `places` par widget : côté, rang dans la pile, ou position libre). Une config ancienne (interrupteurs par widget, sur l'écran principal) se lit telle quelle.
- **Fenêtres numérotées** (`widget-1`, `widget-2`…) et non nommées d'après l'écran : un dock de widgets glissé sur l'autre écran garde sa fenêtre (son verre, sa page, son minuteur en cours).
- **Passage d'un écran à l'autre** : seulement vers un écran qui a un dock (la ligne du dock est la seule place d'un widget). Les widgets y emportent leurs réglages (ville, minuteur). Lâché sur un écran dont les widgets sont groupés, un widget rejoint leur dock.
- **Réglages** : la page Widgets a un onglet par écran (composant commun `ui/Segmented`, aussi utilisé par Fonds d'écran).
- **Batteries en double** (demande du mainteneur) : un écran qui affiche le widget Batteries ne les montre plus dans son dock (`BarContext.batteries_widget`). Par écran : le dock de l'autre écran, sans le widget, les garde.

## 2026-12-08 : widget Système personnalisable (demande du mainteneur : « GPU, SSD %, etc. »)

- **Mesures** : processeur, mémoire, carte graphique, espace d'un disque, débit réseau reçu ; quatre au plus, par écran, dans l'ordre choisi (`widgets.system_meters`, `system_disk`). Un nom inconnu dans `config.json` est ignoré au lieu de rendre la config invalide.
- **Un seul fil de lecture** pour tous les widgets, qui ne tourne que si l'un d'eux demande (dock affiché) et s'arrête 10 s après : les compteurs du GPU coûtent quelques millisecondes et ne doivent rien coûter quand personne ne regarde. Les commandes ne font que rendre la dernière lecture.
- **GPU** : les compteurs du Gestionnaire des tâches (PDH, « GPU Engine »), par leur **nom anglais** : Windows traduit les noms, et un nom français ne marcherait pas sur un Windows anglais (et inversement). Le chiffre est celui du moteur le plus occupé, comme le Gestionnaire des tâches. Absents (machine virtuelle, bureau à distance) : « — » et « non disponible ».
- **Disque** : seulement les disques fixes (un disque réseau ou amovible peut bloquer la lecture), relu toutes les 30 s. La santé ou la température d'un SSD demandent des droits administrateur : hors de portée (règle n° 2). Pareil pour la température du processeur.
- **Réseau** : `GetIfTable2`, cartes physiques en service seulement (les filtres que Windows empile dessus compteraient deux fois les mêmes octets). L'anneau compare le débit à la vitesse de la liaison.
- **Dépendances** : aucune crate ajoutée ; trois features de la crate `windows` déjà utilisée : `Win32_System_Performance` (PDH), `Win32_NetworkManagement_IpHelper` et `Win32_NetworkManagement_Ndis` (table des cartes réseau).

## 2026-12-08 : plein écran depuis un navigateur agrandi (bug signalé par le mainteneur)

- **Symptôme** : le dock (non caché) restait par-dessus une vidéo YouTube ou X en plein écran.
- **Cause** : `fullscreen.rs` ignorait toute fenêtre « agrandie », en supposant que les navigateurs la restaurent avant le plein écran. C'est faux : Chrome, Edge et Firefox gardent l'état agrandi et retirent seulement la barre de titre et le cadre.
- **Correction** : une fenêtre agrandie **avec** sa barre de titre (navigateur qui remplit l'écran, dock caché) n'est toujours pas du plein écran ; **sans** barre de titre, elle l'est. Couvert par deux tests.

## 2026-12-08 : le menu Démarrer suit les thèmes (demande du mainteneur)

- **Constat** : le Démarrer gardait son verre graphite quel que soit le thème ; les thèmes qui ne changent que le dock (Brut, Néon, Phosphore, Invisible, Caméléon, Horizon) n'y arrivaient pas.
- **Choix** : une seule matière, celle du dock (`src/ui/Glass.module.css`), qui lit directement les variables `--bar-*` (teinte, reflet, contour et son épaisseur, grain, ombre, police). Lues sur place et non recopiées à la racine : une couleur adaptative posée sur un élément n'est suivie que par ce qui la lit dessous.
- **Couleurs adaptatives** : `useAdaptiveLook` s'applique aussi à la fenêtre des pop-ups et garde la dernière palette en mémoire : le pop-up, reconstruit à chaque ouverture, la reprend avant d'être dessiné (pas de flash). La palette donne aussi l'accent, l'anneau de focus et la teinte des pop-ups.
- **Disposition** : actions en haut (le dock reste la seule barre du bas), « Quitter WindDock » en retrait, la confirmation d'une action d'alimentation s'écrit dans son bouton (plus de texte qui fait sauter la barre). Les rangées de fenêtres préfèrent une dernière rangée pleine.
- **Pas encore** : le vrai flou de `glass.rs` derrière le Démarrer (risque d'écran vide à vérifier sur Windows) ; il garde l'acrylique de `backdrop.rs`.

## 2026-12-08 : barre latérale sur les écrans paysage (demande du mainteneur)

- **Demande** : « une sidebar fine sur les écrans en paysage pour y rajouter certaines choses ».
- **Ce qu'elle contient** : les widgets de l'écran, à la place de la ligne du dock (un troisième rangement après « un seul dock » et « un dock par widget »). Un widget n'a donc qu'une place : pas de minuteur en double qui sonnerait deux fois, et les futurs widgets y vont d'office. Désactivée par défaut, réglage par écran (`widgets.sidebar` : `enabled`, `side` auto/gauche/droite), ignoré sur un écran portrait (trop étroit) : les widgets y reviennent à côté du dock.
- **Forme** : le dock tourné d'un quart : aussi épaisse que le dock est haut (`--bar-height`, lu par `theme::look`), haute comme son contenu, centrée entre le haut de l'écran et la bande du dock, mêmes marges que le dock (20 côté bord, 16 côté intérieur). Chaque mesure sous son image ; les noms et secondes lignes disparaissent (dans l'infobulle ou au clic). Elle entre en glissant depuis son bord et ne se déplace pas à la souris.
- **Bord « auto »** : le bord extérieur (droite, sauf si un autre écran touche ce bord et aucun le gauche) : une barre entre deux écrans gênerait la souris qui passe de l'un à l'autre.
- **Espace réservé** : une AppBar de plus, sur le bord gauche ou droit, sur toute la hauteur. Le shell ne raccourcit une AppBar de côté que par d'autres AppBars de côté ; celle du dock (bas) est rognée en largeur par le shell, sans effet puisque `reserve_bottom` ignore le rectangle accordé. Rendue au bureau quand on la désactive, à la fermeture (`bars::unregister_all`, les deux chemins de sortie) ; un arrêt brutal la libère comme celle du dock (Windows oublie l'AppBar d'une fenêtre détruite).
- **Pop-ups** : à côté de la colonne, côté intérieur, le bas au niveau du sien (la page colle son panneau en bas de sa fenêtre).
- **Pas fait** : masquage automatique (un déclencheur au bord intérieur se déclencherait en passant d'un écran à l'autre), glissement, Démarrer par-dessus (il la couvre, comme les autres fenêtres).
