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

