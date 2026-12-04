# Architecture (état réel du code)

Voir « Architecture cible » dans [`AGENTS.md`](../AGENTS.md) pour ce qui reste à venir.

## Backend Rust (`src-tauri/src/`)

| Module | Rôle |
|---|---|
| `lib.rs` | Assemble l'app : état partagé, commande `bar_context`, démarrage (`bars::reconcile`), veille des changements d'écran, gestion de la sortie |
| `monitors.rs` | `list()` : écrans (id stable `display1`, position, taille, échelle DPI, orientation). `watch_display_changes()` : fenêtre cachée qui reçoit `WM_DISPLAYCHANGE` |
| `bars.rs` | `reconcile()` : une fenêtre `bar-<id>` par écran activé (crée, replace, supprime). `BarContext` envoyé au front. `schedule_reconcile()` : anti-rebond 600 ms, exécuté sur le thread principal |
| `appbar.rs` | Réservation d'espace (`ABM_NEW`/`SETPOS`/`REMOVE`) en bas d'un écran, juste au-dessus de sa barre native (`Shell_TrayWnd` / `Shell_SecondaryTrayWnd`) ; placement par `SetWindowPos` |
| `backdrop.rs` | Effet de fond (acrylique via `SetWindowCompositionAttribute`), à appliquer APRÈS l'affichage |
| `config.rs` | `config.json` : par écran `enabled`, `position`, `elements` (défauts selon l'orientation). `Config::read` (fichier absent = défauts, invalide = erreur) et `Config::watch` (veille du dossier avec `notify`) |

## Flux

1. Au démarrage, à chaque changement d'écran et à chaque modification de `config.json` : `reconcile` lit la config et les écrans, puis crée/replace/supprime les barres.
2. Chaque barre appelle la commande `bar_context` au chargement et écoute l'événement `bar-context` (`src/bar/useBarContext.ts`).
3. `src/bar/Bar.tsx` affiche un emplacement par élément ; l'orientation (`data-orientation`) choisit les variables CSS de gabarit.

## Config par écran

Fichier : `%APPDATA%\com.winddock.app\config.json` (rechargé à chaud : toute modification du fichier met les barres à jour, sans redémarrer ; si le fichier est invalide, la dernière config valide est conservée et l'erreur part dans les logs, l'affichage traduit viendra avec l'i18n).

```json
{ "monitors": { "display2": { "enabled": true, "elements": ["start", "clock"] } } }
```

`display1`, `display2`… = nom d'écran Windows nettoyé. Écran absent de la config : barre activée, éléments par défaut selon l'orientation.
