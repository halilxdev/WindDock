# TASKS

Source de vérité des tâches (voir `AGENTS.md`, section « Source de vérité »). On coche une étape **uniquement après validation visuelle du mainteneur**. Définition détaillée des étapes : section « Roadmap » d'`AGENTS.md`.

**Responsable** : chaque tâche indique l'agent (harness) et le modèle qui l'a prise en charge, au format `harness / modèle` (ex. `Claude Code / claude-sonnet-5-5`, `OpenCode / <modèle>`). Écris-le en démarrant la tâche ; si tu changes de modèle en cours de route, ajoute-le à la suite.

## En cours

_(rien : la prochaine étape est la 3)_

## À faire

- [ ] **3. Fenêtres ouvertes** : liste, icônes, clic, mises à jour en direct
  - Responsable : à assigner
- [ ] **4. Les bases** : bouton Démarrer, apps épinglées, horloge, i18n FR/EN
  - Responsable : à assigner
- [ ] **5. Remplacer la barre native** : masquage + raccourci d'urgence + restauration
  - Responsable : à assigner
- [ ] **6. Réglages** : fenêtre, thèmes, import/export, rechargement à chaud
  - Responsable : à assigner
- [ ] **7. Bonus** : lecteur média, plein écran, aperçus, zone de notification
  - Responsable : à assigner
- [ ] **8. Install Wizard** : assistant d'installation NSIS grand public (étape finale)
  - Responsable : à assigner

## Faites

- [x] **0. Scaffold** : Tauri 2 + React TS, validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
- [x] **1. Valider le look** : barre en verre (acrylique + couche CSS) sur l'écran principal, espace réservé par AppBar, validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
- [x] **Documentation « le repo est la source de vérité »** : `AGENTS.md`, `CLAUDE.md`, `opencode.json`, `TASKS.md`, `docs/` (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
- [x] **2. Une barre par écran** : une barre `bar-<id>` par écran, DPI et orientation par écran, branchement/débranchement à chaud, config par écran (`enabled`, `elements`), validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
