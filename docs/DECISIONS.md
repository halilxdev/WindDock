# Décisions

Journal append-only : date, décision, pourquoi.

## 2026-12-04 : le repo est la seule source de vérité
Instructions, contexte, tâches et docs vivent dans des `.md` du repo. Aucune mémoire d'outil, projet cloud ni instructions de compte.
**Pourquoi** : le projet utilise plusieurs modèles/agents IA ; le repo garantit un contexte identique et versionné pour tous.

## 2026-12-04 : `AGENTS.md` unique, `CLAUDE.md` en simple import
`CLAUDE.md` contient `@AGENTS.md`. **Pourquoi** : Claude Code lit `CLAUDE.md`, d'autres agents lisent `AGENTS.md` ; un seul texte évite les divergences.

## 2026-12-04 : l'étape finale est un Install Wizard grand public
Le produit se livre via un assistant d'installation NSIS le plus simple possible pour les utilisateurs de Windows 11 (un `.exe`, quelques clics, installation par utilisateur sans droits admin). Ajouté comme étape 8 de la roadmap.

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
