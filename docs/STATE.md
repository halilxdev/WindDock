# État courant

_Dernière mise à jour : 2026-12-04 · Dernier agent : Claude Code / claude-sonnet-5-5_

- **Étapes validées** : 0 (scaffold), 1 (look verre), 2 (une barre par écran). **Étape 2 (une barre par écran) : validée.**
- **Ce qui existe** : une barre `bar-<id>` par écran activé, chacune collée en bas de son écran juste au-dessus de la barre native de cet écran, 48 px logiques (selon le DPI de l'écran). Config par écran (`enabled`, `elements`) ; un écran portrait reçoit par défaut moins d'éléments. Branchement/débranchement à chaud via `WM_DISPLAYCHANGE`. Les éléments sont des emplacements neutres (contenu réel aux étapes 3 et 4). Détails : `docs/ARCHITECTURE.md`.
- **Test du mainteneur (2026-12-04)** : 2 barres, éléments par écran, fenêtres maximisées : OK. Bug trouvé au `Win+P` (écart sur la barre existante après un changement d'écran) : corrigé et vérifié par mesure sur 4 bascules. `Win+P` dans tous les sens et `config.json` re-testés par le mainteneur : OK.
- **Mesuré sur la machine de dev** : barre paysage à y=1344–1392 (barre native à 1392), barre portrait à y=1627–1675 (barre native secondaire à 1675). Non vérifié : échelles DPI différentes (le test visuel du mainteneur le dira), branchement à chaud.
- **Limites connues** : la barre native reste visible ; position `bottom` uniquement ; config lue au démarrage et à chaque changement d'écran (pas de rechargement à chaud avant l'étape 6) ; hauteur dupliquée entre `bars.rs` (`BAR_HEIGHT_LOGICAL`) et `--bar-height` (thème, étape 6) ; callback AppBar non traité ; `WINDDOCK_BACKDROP` (dev, temporaire) choisit l'effet de fond ; `ExitRequested` sans code est bloqué (l'app ne quitte pas quand la dernière barre disparaît).
- **Pièges rencontrés** (détails dans `docs/DECISIONS.md`) : placer avec `SetWindowPos` et non `set_position` de Tauri ; pas d'`ABM_QUERYPOS` ; effet de fond appliqué APRÈS l'affichage. Un AppBar fantôme (arrêt brutal de `tauri dev`) se purge en redémarrant l'explorateur.
- **Prochaine action** : étape 3 (fenêtres ouvertes).
- **Notes** : `panic = "abort"` dans le profil release ; à revoir à l'étape 5 (panic hook de restauration).
