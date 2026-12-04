# État courant

_Dernière mise à jour : 2026-12-04 · Dernier agent : Claude Code / claude-sonnet-5-5_

- **Étapes validées** : 0 (scaffold) et 1 (look verre). **Prochaine étape : 2** (une barre par écran).
- **Ce qui existe** : une fenêtre `bar-primary` (sans bordure, transparente, toujours au-dessus) collée en bas de l'écran principal, juste au-dessus de la barre native, 48 px logiques de haut. Acrylique réelle (`src-tauri/src/backdrop.rs`), couche verre en CSS (`src/bar/Bar.module.css`, variables dans `src/styles/global.css`), espace réservé par AppBar (`src-tauri/src/appbar.rs`), libéré sur `ExitRequested`. `cargo clippy -D warnings` et `tsc` passent.
- **Limites connues** : une seule barre (écran principal) ; la barre native reste visible ; pas encore de contenu dans la barre ; pas de coins arrondis ni d'ombre (voir `docs/DECISIONS.md`) ; la hauteur est dupliquée entre `lib.rs` (`BAR_HEIGHT_LOGICAL`) et `--bar-height` (à unifier via le thème à l'étape 6) ; le callback AppBar n'est pas traité ; `WINDDOCK_BACKDROP` (dev, temporaire) choisit l'effet de fond.
- **Pièges rencontrés** (détails dans `docs/DECISIONS.md`) : placer la fenêtre avec `SetWindowPos` et non `set_position` de Tauri (décalage de 48 px) ; ne pas utiliser `ABM_QUERYPOS` (état caché du shell, AppBar fantômes après un arrêt brutal de `tauri dev`) ; appliquer l'effet de fond APRÈS l'affichage. Un AppBar fantôme se purge en redémarrant l'explorateur.
- **Notes** : `panic = "abort"` dans le profil release ; à revoir à l'étape 5 (panic hook de restauration).
