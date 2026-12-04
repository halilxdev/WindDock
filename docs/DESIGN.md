# Design system

Où vivent les couleurs, tailles et composants de l'interface, et comment les faire évoluer sans casser les thèmes. **Étape « structure » faite : le rendu est identique à avant** (vérifié : les 111 anciennes variables se résolvent aux mêmes valeurs). La refonte visuelle vient ensuite.

## Les trois niveaux de variables (`src/styles/tokens.css`)

| Niveau | Rôle | Exemples |
|---|---|---|
| 1. Primitives | Les échelles brutes | `--space-sm`, `--radius-lg`, `--font-md`, `--white-12`, `--green`, `--motion-duration` |
| 2. Rôles | À quoi sert une valeur, quel que soit le composant | `--surface-card`, `--surface-hover`, `--text-primary`, `--border-subtle`, `--status-good` |
| 3. Composants | Les réglages d'une partie de l'interface | `--bar-gap`, `--popup-row-height`, `--switch-width`, `--settings-sidebar-width` |

Chaque niveau s'appuie sur le précédent (`--settings-border: var(--border-subtle)`, qui vaut `--white-12`). Un thème peut surcharger n'importe quel niveau : un rôle ou une primitive change tous les composants qui s'y appuient, une variable de composant ne change que ce composant. Les noms des variables de composant n'ont pas changé : les thèmes existants continuent de marcher.

**Exception à garder en tête** : `--bar-height`, `--bar-height-portrait` et `--bar-radius` sont aussi lus par le Rust (`src-tauri/src/theme.rs`) pour dimensionner et découper la fenêtre. Ils restent des valeurs littérales (pas d'alias vers une primitive) et un thème doit les écrire sous ces noms exacts.

## Composants communs (`src/ui/`)

| Composant | Usage | Variantes |
|---|---|---|
| `Button` | bouton texte | `variant="primary"` (plein, action principale d'un panneau) ou `"secondary"` (contour) ; `size="small"` (carré compact : flèches, croix) |
| `Switch` | interrupteur | — |
| `Slider` | curseur | `value`, `min`, `max`, `label` (nom accessible) |
| `Field`, `Select`, `NumberInput`, `TextInput` | ligne de formulaire (libellé à gauche, contrôle à droite), liste déroulante, champ numérique, champ texte d'un panneau | `Field as="div"` quand le contrôle n'est pas un champ natif |
| `Card` | bloc bordé qui regroupe des contrôles | — |
| `cx` | assemble des noms de classe | — |

Règles : un composant ne lit que des variables (règle n° 5 d'`AGENTS.md`) ; un nouveau contrôle utilisé à plusieurs endroits va dans `src/ui/` (CSS Module à côté) plutôt que dans le CSS d'une fenêtre ; les textes passent par i18n (règle n° 4).

## Ce qui n'est pas encore unifié (à traiter avec la refonte visuelle)

- **Deux looks de champ** : `TextInput` (panneaux : verre, hauteur `--popup-input-height`) et `Select` / `NumberInput` (réglages : `--settings-field-bg`, bordure `--field-border`). Deux boutons aussi : `primary` (panneaux) et `secondary` (réglages).
- **Boutons d'icône, lignes de liste et lignes d'appareil** des pop-ups (`iconButton`, `row`, `deviceRow` dans `popup/Popup.module.css`) : pas encore des composants.
- **Plusieurs transparences de blanc proches** (0.05, 0.08, 0.10, 0.12) servent des rôles voisins : à resserrer en un jeu plus petit.
- **Tailles de police** : 12, 14, 16, 22 px seulement ; le dock portrait a ses propres variables `-portrait` plutôt qu'une échelle à deux densités.
- **Animations** : une seule durée et une seule courbe (`--motion-*`) ; le chantier animations est à part (voir `TASKS.md`).
