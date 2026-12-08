# WindDock — barre des tâches Windows en Rust

> Nom du projet : **WindDock**. Ce fichier sert d'instructions à l'agent de code.
> Réponds au mainteneur en **français**. Le code, les noms, les commentaires et les commits sont en **anglais** (repo public, portfolio).

## Le projet

- Remplaçant de la barre des tâches Windows 11, style **verre façon Apple** (glassmorphism), **ultra personnalisable**, interface en **français et anglais**.
- **Problème à résoudre** : setup à 2 écrans d'orientations différentes (un paysage, un portrait), mal géré par les outils existants et par Windows (une seule position pour tous les écrans). Il faut **une barre par écran**, dont la disposition s'adapte à l'orientation et au DPI de chaque écran.
- **Objectifs** : un projet portfolio propre et une porte d'entrée vers Rust.
- Le mainteneur débute en Rust. Quand tu introduis une notion Rust nouvelle (ownership, `Arc<Mutex>`, `unsafe`, FFI…), explique-la en **une phrase**, pas plus.
- Le mainteneur teste lui-même le rendu visuel et envoie des captures d'écran. Sois économe en tokens (voir « Façon de travailler »).

**Écrans de test** : un écran paysage et un écran portrait, avec des échelles DPI différentes. Les détails de la machine de dev restent hors du dépôt.

## Source de vérité : le repo

Tout ce qui est durable (instructions, contexte, décisions, tâches, docs) vit dans des fichiers `.md` **versionnés dans ce repo**. Rien ne doit dépendre d'une mémoire d'outil, d'un projet cloud ou d'instructions de compte : un agent (Claude, Codex, autre) qui arrive à froid doit tout retrouver ici.

- **N'utilise pas** la mémoire persistante de ton outil (ex. dossier `memory/` de Claude Code) pour ce projet. Si une info mérite d'être retenue, écris-la dans le fichier adéquat ci-dessous.
- **Début de session** : lire `AGENTS.md`, puis `docs/STATE.md` et `TASKS.md`.
- **Responsable des tâches** : en démarrant une tâche, écris dans `TASKS.md` ton harness et ton modèle (`harness / modèle`, ex. `OpenCode / <modèle>`), tels que tu les connais, sans les deviner. Mets aussi ton nom en tête de `docs/STATE.md` (« Dernier agent »).
- **Fin de session** : mettre à jour `TASKS.md`, `docs/STATE.md` (et `docs/DECISIONS.md` si une décision a été prise) **dans le même commit que le code**.

| Fichier | Contenu |
|---|---|
| `AGENTS.md` | Instructions stables et règles (`CLAUDE.md` l'importe, pas de doublon) |
| `TASKS.md` | Tâches : en cours / à faire / faites, liées aux étapes de la roadmap |
| `docs/STATE.md` | État courant : étape en cours, ce qui marche, blocages, prochaine action (court, réécrit à chaque session) |
| `docs/DECISIONS.md` | Journal des décisions (date, décision, pourquoi), on n'efface pas, on ajoute |
| `docs/ARCHITECTURE.md` | Architecture réelle du code, une fois qu'il existe |
| `docs/DESIGN.md` | Design system : variables en trois niveaux, composants communs, ce qui reste à unifier |
| `docs/ARRANGEMENT.md` | Prochain grand projet (rangement intelligent des fenêtres) : règles données, réponses du mainteneur, questions ouvertes |

Ces fichiers sont publics : mêmes règles de confidentialité que ci-dessous.

## Prérequis (machine de dev)

Tout se fait sous **Windows 11 natif** (pas WSL) : les API Win32 ne se testent que là.

| Outil | Installation / vérification |
|---|---|
| Visual Studio Build Tools 2022 | Charge de travail **« Développement Desktop en C++ »** (MSVC + Windows SDK) |
| Rust (rustup) | `rustup default stable-msvc` puis `rustc -V`, `cargo -V` |
| WebView2 | Déjà inclus dans Windows 11 |
| Node.js LTS + npm | `node -v`, `npm -v` |
| Git for Windows | `git --version` (fournit aussi Git Bash à Claude Code) |
| Claude Code | Installation native Windows, lancé depuis la racine du projet |

**Objectif final : un Install Wizard simple pour le grand public** (étape 8). On vise l'installeur **NSIS**, donc pas besoin d'activer VBSCRIPT (nécessaire seulement pour les MSI).

## Stack

- **Tauri 2** : backend Rust dans `src-tauri/`, frontend **React + TypeScript + Vite** dans `src/`.
- **Crates Rust** : `windows` (bindings Win32 officiels de Microsoft), `serde` + `serde_json` (config), `notify` (rechargement à chaud de la config), `anyhow` (erreurs), `png` (icônes et captures), `tauri-plugin-updater` (mises à jour). La langue de Windows est lue côté front (`navigator.language`) et le journal passe par les macros de `bug_report.rs`.
- **Frontend** : `react-i18next`, CSS Modules + variables CSS. Pas de bibliothèque de composants UI.
- **Gestionnaire de paquets** : npm.

## Commandes

```
npm install                                         # dépendances front
npm run tauri dev                                   # lancer l'app en dev (c'est le mainteneur qui le lance, dans son terminal)
cd src-tauri && cargo check --message-format short  # vérif Rust rapide
cd src-tauri && cargo fmt                           # formatage Rust (à lancer avant chaque commit)
cd src-tauri && cargo clippy --message-format short -- -D warnings
cd src-tauri && cargo test -q
npx tsc --noEmit --pretty false                     # vérif TypeScript
npm run tauri build                                 # build release + installeur NSIS
```

**Ne lance pas `npm run tauri dev` toi-même** : c'est long et ça bloque le terminal. Le mainteneur le garde ouvert, le front se recharge à chaud et le Rust se recompile tout seul. Toi, tu vérifies avec `cargo check` et `tsc`.

## Architecture cible

```
src-tauri/src/
  lib.rs              setup Tauri, création d'une fenêtre-barre par écran
  monitors.rs         énumération des écrans, orientation, DPI, branchement à chaud (WM_DISPLAYCHANGE)
  bars.rs             une fenêtre-barre par écran activé : création, placement, retrait, contexte envoyé au front
  backdrop.rs         effet de fond Windows (acrylique) appliqué APRÈS l'affichage de la fenêtre
  appbar.rs           réservation d'espace par écran (SHAppBarMessage : ABM_NEW / ABM_SETPOS / ABM_REMOVE)
  window_tracker.rs   fenêtres ouvertes (EnumWindows + filtres) et événements (SetWinEventHook)
  icons.rs            icônes HICON -> PNG -> data URL, avec cache par chemin d'exe
  shell.rs            masquer/restaurer la barre native, message « TaskbarCreated », bouton Démarrer (SendInput VK_LWIN)
  config.rs           config JSON + rechargement à chaud
  locale.rs           détection de la langue de Windows
src/
  bar/                composant de la barre
  settings/           fenêtre de réglages
  i18n/               fr.json, en.json
  themes/             thèmes par défaut (JSON)
  styles/             variables CSS globales
  types.ts            types TS miroirs des structs Rust échangées
```

- **Communication** : front -> back avec les commandes Tauri (`invoke`), back -> front avec les événements (`emit` : liste des fenêtres, changements de config, changements d'écrans). Les payloads sont des structs `serde`, avec leurs types TS dans `src/types.ts`.
- **Une fenêtre Tauri par écran**, avec le label `bar-<monitor_id>` : sans bordure, `transparent: true`, `skipTaskbar: true`, `alwaysOnTop: true`, `resizable: false`, `shadow: false`.
- **Filtrage des fenêtres** : visibles, sans propriétaire, sans `WS_EX_TOOLWINDOW`, non « cloaked » (`DwmGetWindowAttribute` + `DWMWA_CLOAKED`). Exclure nos propres fenêtres-barres. Rattacher chaque fenêtre à son écran avec `MonitorFromWindow`.
- **DPI** : l'app doit être « Per-Monitor DPI Aware v2 ». Vérifie ce que Tauri déclare déjà avant d'ajouter quoi que ce soit.

## Le style verre

- **Flou derrière le dock et les widgets** : celui de Windows, par `Windows.UI.Composition` (`glass.rs`), découpé à la forme dessinée par la page (voir `docs/DECISIONS.md`). Les anciens flous (acrylique, Mica) ignoraient les coins arrondis : ne pas y revenir. Il faut `html, body { background: transparent }` ; la teinte, le contour et le grain restent en CSS.
- **Attention** : en CSS, `backdrop-filter` ne floute PAS le bureau, seulement le contenu de notre fenêtre. On s'en sert uniquement pour les menus et popups au-dessus de la barre.
- **La couche « Apple » en CSS** : teinte rgba, bordure 1 px en dégradé blanc, reflet lumineux en haut, léger grain, ombre douce, coins arrondis, animations « ressort ». Respecter `prefers-reduced-motion`.
- **Interdit** : capturer l'écran pour simuler la réfraction façon Liquid Glass (trop lourd pour une barre toujours affichée).

## Thèmes et configuration

- Le fichier de config se trouve dans le dossier de config de l'app (`%APPDATA%\<identifier>\config.json`). Exemple :

```json
{
  "language": "auto",
  "theme": "default",
  "monitors": { "<monitor_id>": { "enabled": true, "position": "bottom", "elements": ["start", "windows", "clock"] } }
}
```

- **Principe : ultra personnalisable, écran par écran.** L'utilisateur choisit sur quels écrans une barre apparaît (`enabled`) et, pour chaque barre, quels éléments afficher (`elements`, dans l'ordre : `start`, `windows`, `clock`, d'autres viendront). Un écran portrait a moins de place : ses éléments par défaut sont donc plus réduits. Sans entrée de config pour un écran, on applique des valeurs par défaut selon son orientation. Un `<monitor_id>` est le nom d'écran Windows nettoyé (ex. `display1`). Tout nouvel élément ou réglage de barre doit être **par écran**, jamais global. Exception voulue : les apps épinglées et leur ordre sont communs à tous les docks (voir `docs/DECISIONS.md`). Le futur assistant de réglages (étape 6) éditera ce même fichier.

- Un thème est un JSON qui définit des variables CSS : `--bar-tint`, `--bar-opacity`, `--bar-radius`, `--bar-height`, `--bar-border`, `--icon-size`, plus le flou (`--bar-blur` : `glass` | `none`).
- **Rechargement à chaud** avec `notify`. Si la config est invalide, garder la dernière config valide et afficher une erreur traduite.
- Import et export de thèmes (étape 6).

## Règles non négociables

1. **Sécurité de la barre native** : ne jamais masquer la barre native sans **(a)** un raccourci global d'urgence (`Ctrl+Alt+Shift+F12`) qui la restaure et quitte l'app, et **(b)** une restauration automatique à la fermeture ET en cas de panic (panic hook). Avant l'étape 5, on ne la masque pas du tout.
2. **Pas d'**injection dans `explorer.exe`, **pas de** droits administrateur, **pas de** modification de `HKLM`. Le registre n'est touché que dans `HKCU` (la partie de l'utilisateur), et seulement si les trois conditions sont réunies : la valeur est **documentée** dans `docs/DECISIONS.md` (clé, valeur, pourquoi), **annulable** (restaurée à la fermeture de l'app, ou à la désinstallation pour l'option de démarrage), et **nécessaire** (aucune autre solution sans registre). Valeur autorisée d'office : l'option « lancer au démarrage de Windows » (étape 8, clé `Run` de `HKCU`). Toute autre valeur : le signaler au mainteneur avant de l'écrire.
3. **`unsafe`** : seulement dans les modules Win32, et chaque bloc a un commentaire `// SAFETY:` qui justifie pourquoi c'est sûr.
4. **Aucun texte affiché en dur** : tout passe par i18n, avec des clés du type `bar.start` ou `settings.theme.blur`. Chaque nouvelle clé s'ajoute **dans `fr.json` et `en.json` en même temps**.
5. **Aucune couleur ni dimension en dur** dans les composants : tout passe par les variables CSS du thème.
6. **Erreurs** : `anyhow::Result` et `?`. Pas de `unwrap()` hors des tests. `expect("raison")` est toléré au démarrage.
7. **Nouvelle dépendance** : la signaler dans le récap (nom + pourquoi). Préférer ce qui est déjà dans le projet.

## Roadmap

Coche une étape uniquement quand le mainteneur l'a validée visuellement. **L'état à jour (cases cochées, tâches en cours) vit dans [`TASKS.md`](TASKS.md)** : c'est là qu'on coche. Cette liste donne la définition de chaque étape.

- [x] **0. Scaffold** : Tauri 2 + React TS. ⚠️ `create-tauri-app` peut vider un dossier non vide : scaffolder dans `_tmp/` (`npm create tauri-app@latest _tmp -- --template react-ts --manager npm -y`), déplacer le contenu à la racine **sans écraser `AGENTS.md`**, puis supprimer `_tmp/`. Initialiser git.
- [x] **1. Valider le look** : une barre en verre sur l'écran principal (acrylique + couche CSS), avec réservation de l'espace (AppBar).
- [x] **2. Une barre par écran** : orientation portrait/paysage, DPI par écran, branchement et débranchement à chaud.
- [ ] **3. Fenêtres ouvertes** : liste + icônes, clic pour mettre au premier plan ou réduire, mises à jour en direct, chaque fenêtre sur la barre de son écran.
- [ ] **4. Les bases** : bouton Démarrer, apps épinglées, horloge (`Intl.DateTimeFormat`), i18n FR/EN complète.
- [ ] **5. Remplacer la barre native** : masquage + raccourci d'urgence + restauration automatique (règle n° 1).
- [ ] **6. Réglages** : fenêtre de réglages, thèmes, import/export, rechargement à chaud.
- [ ] **7. Bonus** : lecteur média, masquage auto en plein écran (jeux, fait : `fullscreen.rs`, à valider), aperçus au survol (`DwmRegisterThumbnail`), zone de notification en dernier.
- [ ] **8. Install Wizard (étape finale du produit)** : assistant d'installation Windows 11 (NSIS) pensé pour le grand public, le plus simple possible : un seul `.exe` à télécharger, un double-clic, quelques écrans (langue FR/EN, dossier, option « lancer au démarrage de Windows »), raccourci créé, désinstallation propre, lancement à la fin. Sans droits administrateur (installation par utilisateur), registre limité à `HKCU` (règle n° 2). **Une fois installé chez l'utilisateur, WindDock doit s'ouvrir automatiquement au démarrage de Windows** (valeur `Run` de `HKCU`, **activée par défaut**, décochable dans l'assistant et dans les réglages, retirée à la désinstallation). Publié dans les Releases GitHub. **Le produit final ne se limite pas à l'installation : il comprend aussi l'étape 9 (mises à jour automatiques, désinstallation, signalement de bugs).**
- [ ] **9. Cycle de vie du produit** (avec l'étape 8) : **(a) mises à jour automatiques** : l'app vérifie les Releases GitHub, propose la mise à jour (ou l'applique au prochain lancement), vérifie la signature ; la clé de signature reste **hors du dépôt** (règle de confidentialité) ; **(b) désinstallation propre** : depuis « Applications installées » de Windows et depuis l'app, elle restaure la barre native, retire l'option de démarrage (`HKCU`) et propose de garder ou supprimer la config et les thèmes ; **(c) signaler un bug** : un bouton dans les réglages ouvre un ticket GitHub pré-rempli (version de WindDock et de Windows, extrait de journal), **que l'utilisateur relit avant d'envoyer** ; aucune donnée perso (chemins, nom d'utilisateur, noms d'appareils) n'est ajoutée sans son accord, et rien n'est envoyé automatiquement.
- [ ] **10. Rangement intelligent des fenêtres** (prochain grand projet, après les étapes en cours) : les fenêtres se placent seules selon les écrans (ex. lecture et code sur l'écran vertical, jeux sur un écran paysage), sur demande (bouton du dock, raccourci) et avec un « remettre comme avant ». Des règles et des algorithmes, **pas d'IA**. Plusieurs questions restent à reprendre avec le mainteneur avant de coder les règles : voir [`docs/ARRANGEMENT.md`](docs/ARRANGEMENT.md).

## Façon de travailler (économie de tokens)

Pour toute tâche de code, applique le skill **`codeur-econome`** s'il est disponible. Sinon, voici l'essentiel :

- **Une étape de la roadmap par session.** Si ça touche plus de 2 fichiers, commence par un plan de 8 lignes maximum, puis code.
- **Cherche avant de lire** (Grep/Glob), puis lis seulement des plages de lignes. Ne lis jamais `target/`, `node_modules/`, `dist/` ni les lockfiles.
- **Modifs ciblées** : ne réécris pas un fichier entier pour changer quelques lignes.
- **Vérifie** avec `cargo check --message-format short` et `tsc`, puis demande au mainteneur de tester visuellement.
- Si une décision est ambiguë, pose **une** question au lieu de deviner.
- **Récap final en 5 lignes maximum** : ce qui a changé, comment tester, prochaine étape, et un message de commit proposé.

## Cohérence : à vérifier soi-même avant de rendre

Le mainteneur ne doit pas avoir à signaler ces oublis. Avant de rendre une modif, passe cette liste **en lisant le code** de chaque chemin touché (l'agent ne voit pas l'écran : il suit le code), et dis dans le récap ce qui a été vérifié ainsi et ce qui reste à voir à l'écran.

- **Dock ⇄ widgets** : les widgets sont « des petits docks ». Tout ce que le dock fait, ils le font aussi, et inversement : animations d'entrée et de sortie (dock caché), masquage en plein écran, thème (couleurs, tailles, hauteur), ombre et marge de fenêtre, DPI, glissement, position après un changement de thème ou d'écran.
- **Les deux écrans** : paysage et portrait (valeurs `-portrait`), DPI différents, branchement à chaud. Un réglage « par écran » se vérifie sur l'écran 2 aussi.
- **Tous les chemins qui déplacent ou montrent une fenêtre** : `apply_layout`, glissement, `keep_in_place`, dock caché (`reveal` / `conceal`), plein écran, rechargement de la config ou du thème. Ce qui suit une fenêtre (widgets, pop-ups, aperçus) doit suivre dans chacun.
- **Thème** : aucune valeur en dur ; un thème perso qui change une variable doit garder un rendu correct (portrait compris).
- **Pages qui partagent un composant** (`.bar` composé par les widgets, `PreviewCard` du Démarrer et de l'aperçu au survol, cartes des réglages) : une modif de l'un se vérifie sur les autres.
- **FR et EN** : chaque texte affiché a ses deux traductions.

## Dépôt public : règles de confidentialité

Ce dépôt est **public**. Ne jamais y écrire ni committer :
- secrets, tokens, clés API, mots de passe, fichiers `.env`
- clés de signature (Tauri updater, certificats `.pfx`/`.pem`/`.key`)
- chemins locaux, nom d'utilisateur Windows, noms de machine, adresses IP
- informations personnelles (identité, emails, forfaits, finances, santé), captures d'écran qui en montrent
- données de la config utilisateur réelle (`%APPDATA%`)

Avant chaque commit : relire `git diff --staged` et vérifier le `.gitignore`. Les captures d'écran du README sont recadrées et sans données perso.
