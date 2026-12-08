# Design system

Où vivent les couleurs, tailles et composants de l'interface, et comment les faire évoluer sans casser les thèmes. **Structure faite, puis refonte visuelle (look « aurora glass », voir plus bas).** La refonte visuelle vient ensuite.

## Les trois niveaux de variables (`src/styles/tokens.css`)

| Niveau | Rôle | Exemples |
|---|---|---|
| 1. Primitives | Les échelles brutes | `--space-sm`, `--radius-lg`, `--font-md`, `--white-12`, `--green`, `--motion-duration` |
| 2. Rôles | À quoi sert une valeur, quel que soit le composant | `--surface-card`, `--surface-hover`, `--text-primary`, `--border-subtle`, `--status-good` |
| 3. Composants | Les réglages d'une partie de l'interface | `--bar-gap`, `--popup-row-height`, `--switch-width`, `--settings-sidebar-width` |

Chaque niveau s'appuie sur le précédent (`--settings-border: var(--border-subtle)`, qui vaut `--white-12`). Un thème peut surcharger n'importe quel niveau : un rôle ou une primitive change tous les composants qui s'y appuient, une variable de composant ne change que ce composant. Les noms des variables de composant n'ont pas changé : les thèmes existants continuent de marcher.

**Exception à garder en tête** : `--bar-height` et `--bar-height-portrait` sont aussi lus par le Rust (`src-tauri/src/theme.rs`) pour dimensionner la fenêtre du dock : ils restent des valeurs littérales dans `tokens.css`. `--bar-radius` n'est plus lu par le Rust (le rayon est dessiné par la page seule, voir `DECISIONS.md`).

## Composants communs (`src/ui/`)

| Composant | Usage | Variantes |
|---|---|---|
| `Button` | bouton texte | `variant="primary"` (plein, action principale d'un panneau) ou `"secondary"` (contour) ; `size="small"` (compact : carré autour d'un symbole, flèches ou croix ; marge `--settings-small-button-padding` autour d'un mot court, jamais de texte collé aux bords) |
| `Switch` | interrupteur | — |
| `Slider` | curseur | `value`, `min`, `max`, `label` (nom accessible) |
| `Field`, `Select`, `NumberInput`, `TextInput` | ligne de formulaire (libellé à gauche, contrôle à droite), liste déroulante, champ numérique, champ texte d'un panneau | `Field as="div"` quand le contrôle n'est pas un champ natif |
| `Card` | bloc bordé qui regroupe des contrôles | — |
| `cx` | assemble des noms de classe | — |

Règles : un composant ne lit que des variables (règle n° 5 d'`AGENTS.md`) ; un nouveau contrôle utilisé à plusieurs endroits va dans `src/ui/` (CSS Module à côté) plutôt que dans le CSS d'une fenêtre ; les textes passent par i18n (règle n° 4).

## Le look : verre à l'Apple (direction du 2026-12-04, remplace « aurora glass »)

Une première direction (dégradés bleu-violet, halos, lueurs) a été refusée : trop « IA 2023 ». La direction actuelle s'inspire du verre d'Apple (Liquid Glass) : calme, neutre, précis.

- **Dock et widgets : « graphite profond »** (2026-12-05) : presque opaques et sombres (`--bar-tint`, `--bar-opacity`, `--bar-sheen`, `--bar-ring`), un seul accent bleu (tuile Démarrer `--start-plate`, trait de l'app active, touche lecture `--media-primary-*`), tuile météo colorée selon le ciel (`--weather-*`). Les pop-ups partagent la même matière (rôles `--surface-glass`, `--glass-sheen`, `--ring-glass`). Ombre portée dans une marge de fenêtre `--dock-shadow-space`.
- **Matière neutre** : un film translucide graphite, sans dominante de couleur, avec une lumière douce en haut (`--glass-sheen`) et une ombre intérieure légère en bas. Pas de halo coloré, pas de lueur, pas de dégradé arc-en-ciel.
- **Verre dépoli** (2026-12-08) : le dock et les widgets laissent voir ce qui est derrière, flouté par Windows (`--bar-blur: glass`). Flou actif, la page porte `data-glass` : couleurs ravivées par le compositeur (`--bar-glass-saturation`, 1 = telles quelles), teinte plus légère (`--bar-glass-opacity`), grain visible (`--bar-glass-grain-opacity`), bords qui accrochent la lumière (`--bar-glass-edge`). Sans flou (thème `none`, effets de transparence de Windows coupés, Windows 10), l'opacité normale garde le texte lisible (`--bar-opacity`). Les pop-ups restent presque opaques (`--popup-opacity`).
- **Bord de lumière** : un anneau de 1 px (`--ring-glass`, masque CSS) qui accroche la lumière sur deux coins opposés, en haut à gauche et en bas à droite, comme le verre d'Apple.
- **Reflet de passage** : à l'apparition du dock (et des widgets) et à chaque changement de thème, une bande de lumière traverse le verre une fois (`dock-sweep`, `useLightSweep` ; `--sweep-alpha: 0` la coupe, comme pour Invisible et Brut). Aucune animation en continu ; rien avec le mouvement réduit.
- **Un accent unique, plat** : le bleu système (`--blue`, rôle `--accent`). Il marque la ligne sélectionnée d'une liste, la page courante des réglages, le bouton principal, les pastilles d'icône « actives » des pop-ups et le focus clavier. Le vert (`--switch-on`) est réservé aux interrupteurs, comme sur iOS.
- **Dock** : icônes seules sur le verre, point blanc sous une app ouverte (comme le Dock de macOS), **aucun fond sous l'app active ni au survol**, séparateurs fins.
- **Animations** (`--motion-*`, `--dock-*`, `--icon-*`) : l'icône sous la souris grandit depuis son bord bas (`--icon-hover-scale`, `--icon-lift`) ; les apps glissent vers leur nouvelle place quand on en déplace une ou qu'une fenêtre s'ouvre ou se ferme (technique FLIP, `useSlide` dans `AppsList.tsx`) ; un dock caché entre en montant et en s'opacifiant et sort en s'enfonçant (`--dock-duration`, `--dock-slide`). `prefers-reduced-motion` coupe les mouvements et garde le fondu. Aucune capsule ajoutée autour des icônes système.
- **Pop-ups** (style Centre de contrôle) : pastille d'icône **ronde**, bleue quand la chose est active ou connectée, grise sinon ; deux lignes par rang (nom, détail) ; batterie en texte coloré (vert, orange, rouge) ; barres de signal Wi-Fi ; titres de section en casse normale ; curseur fin, rempli de blanc, avec un bouton rond blanc. Un menu ou un panneau **prend la hauteur de son contenu** (la taille demandée par le dock n'est qu'un maximum) ; seuls la recherche et le Démarrer remplissent leur fenêtre.
- **Réglages** (style Réglages Système de macOS) : fond graphite uni, barre latérale avec des carrés d'icône colorés aux coins arrondis, page courante en bleu plein, groupes arrondis sans bordure ni ombre dont les lignes sont séparées par un filet, interrupteurs verts, boutons discrets sans contour.
- **Les variables existantes gardent leur nom** : un thème écrit avant les refontes continue de marcher. `--accent-fill` reste un rôle séparé de `--accent` pour qu'un thème puisse y mettre un dégradé.

## Les thèmes fournis (`src/themes/`)

**Caméléon** (verre sombre dont le liseré, le reflet, la tuile Démarrer et les accents viennent du fond d'écran de l'écran du dock, `--bar-adaptive: wallpaper`), **Horizon** (les mêmes zones, colorées selon l'heure : nuit violette, aube rose, matin bleu-vert, midi bleu et or, fin d'après-midi ambre, couchant corail ; `--bar-adaptive: daytime`). **Les osés** : **Néon** (liseré et halo magenta et cyan), **Holographique** (nacre irisée, bande qui suit la souris), **Brut** (aplat jaune, contour noir, ombre dure, sans flou), **Phosphore** (ambre sur noir, lignes de balayage, icônes monochromes, en couleur au survol). Puis, plus sages : Graphite (le look intégré, aucune variable), **Limpide** (verre presque clair à la façon de l'iPhone : teinte à peine là, flou allégé, grain, liseré brillant), **Invisible** (ni fond ni contour : les icônes sur un flou à bord fondu ; un dock caché ne floute que le bureau, pas une fenêtre), **Cristal** (verre clair), **Minuit** (indigo et violet, dock en pilule), **Aurore** (sarcelle, voile d'aurore, liseré dégradé), **Braise** (brun chaud, coins plus droits). Même format que les thèmes de l'utilisateur ; embarqués dans le binaire (`theme.rs`), en lecture seule : on crée son thème à partir d'eux.

- **Le flou d'un thème** : `--bar-glass-strength` (sous 1, le fond net transparaît : Windows fixe lui-même le rayon du flou), `--bar-glass-feather` (largeur du bord fondu, `0px` = net), `--bar-glass-over-apps: off` (un dock caché n'a pas de flou quand une fenêtre est dessous). Avec peu de fond derrière, `--bar-text-shadow` et `--bar-glyph-shadow` gardent texte et icônes lisibles.
- **Les tuiles s'arrondissent comme le dock** (Démarrer, météo, pochette) : une part de `--bar-radius` (`--tile-radius-factor`, `--cover-radius-factor`), quel que soit ce qui le règle (proportion, créateur de thèmes, portrait). Un thème peut encore imposer `--start-plate-radius`, `--widget-tile-radius` ou `--media-cover-radius`.
- **Réglages des looks osés** : `--bar-ring-width`, `--bar-font-family`, `--app-icon-filter` et `--app-icon-hover-filter` (par défaut l'ombre des glyphes), `--media-cover-filter`, `--widget-tile-filter`, `--widget-tile-shadow`, `--indicator-glow`, et la bande holographique `--holo-1` à `--holo-3`, `--holo-width` (transparente par défaut ; elle ne se voit que sous la souris). Sur un fond clair ou vif, assombrir `--status-good/warning/danger`.
- **Halo de la pochette** : la pochette elle-même, floutée et fondue sur les quatre côtés derrière le lecteur (`--media-ambient-*`, `--media-ambient-opacity: 0` pour l'enlever). Peinte une fois par morceau : rien ne s'anime pendant la lecture.
- **Survol de l'heure** : une lueur centrée sans bord (`--clock-glow`, `--clock-glow-spread-*`), pas de fond rectangulaire.
- **Un thème se change au niveau le plus bas qui suffit** : `--ink-glass` et `--accent` pour la matière et l'accent, puis les quelques variables qui écrivent leur couleur en dur (`--focus-ring`, `--glass-sheen`, `--ring-glass`, `--start-plate*`, `--settings-nav-active-*`).
- **Thème clair** : l'échelle `--white-*` est en fait la couleur des voiles et du texte. Cristal la redéfinit sombre (sauf `--white-100`, le vrai blanc des pastilles et du texte sur accent) et met `--color-scheme: light` (contrôles natifs et barre de titre).
- **Valeurs de 200 caractères au plus** : au-delà, une copie faite par l'utilisateur les perdrait (test `the_shipped_themes_load_and_can_be_copied_whole`).
- **Portée** : les variables de `tokens.css` sont aussi déclarées sur `[data-theme-scope]`, ce qui permet à une carte de la galerie de dessiner un dock avec les variables d'un autre thème.

## Les fonds d'écran fournis (`src/wallpapers/scenes/`)

Huit dessins faits pour le projet (aucune image tierce). **Au fil du jour** suit l'heure : un lac de montagne où le soleil se lève, se couche, puis la lune, les étoiles et les lampes des chalets ; il est redessiné tous les quarts d'heure. Les sept autres sont fixes, chacun associé à un look : **Relief** (graphite, courbes de niveau, une ligne bleue), **Dunes** (crépuscule), **Aurore**, **Verre** (vitres dépolies, clair), **Nuit en ville** (lumières floues), **Formes** (affiche, comme Brut), **Oscilloscope** (ambre, comme Phosphore). Ils attendent les images choisies par le mainteneur (`src/wallpapers/images/`).

- **Ce sont des œuvres, pas des composants** : leurs couleurs vivent dans le dessin, comme les pixels d'une image, et ne suivent pas le thème.
- **À toute taille** : tout se mesure en millièmes du petit côté (`unit`), et le hasard est à graine : la vignette montre exactement le rendu de l'écran.
- **Composés pour les deux orientations**, **calmes à gauche** (icônes du bureau), avec de la matière en bas, où le dock la floute. Un grain fin évite les bandes dans les dégradés.
- À juger avec le banc d'aperçu : `walls.html` (tous, en 2560×1440 et 1440×2560), `walls.html?day=1` (le fond qui suit l'heure, à huit heures du jour) et `wall=builtin:<id>` (sous le dock ; `at=19:00` pour l'heure).

## Ce qui n'est pas encore unifié

- **Deux looks de champ** : `TextInput` (panneaux, hauteur `--popup-input-height`) et `Select` / `NumberInput` (réglages). Ils partagent maintenant l'ombre intérieure et l'anneau de focus, mais pas la hauteur ni le rayon.
- **Boutons d'icône, lignes de liste et lignes d'appareil** des pop-ups (`iconButton`, `row`, `deviceRow`, `tile`, `pill`, `signal` dans `popup/Popup.module.css`) : pas encore des composants de `src/ui/`.
- **Plusieurs transparences de blanc proches** : l'échelle `--white-*` compte 14 crans, à resserrer.
- **Mode clair** : obtenu par le thème Cristal, qui redéfinit l'échelle `--white-*` ; un vrai niveau « rôles clairs » serait plus lisible (renommer l'échelle).
- **Tailles de police** : le dock portrait a ses propres variables `-portrait` plutôt qu'une échelle à deux densités.
- **Animations** : une seule durée et une seule courbe (`--motion-*`) ; le chantier animations est à part (voir `TASKS.md`).
