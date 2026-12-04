# TASKS

Source de vérité des tâches (voir `AGENTS.md`, section « Source de vérité »). On coche une étape **uniquement après validation visuelle du mainteneur**. Définition détaillée des étapes : section « Roadmap » d'`AGENTS.md`.

**Responsable** : chaque tâche indique l'agent (harness) et le modèle qui l'a prise en charge, au format `harness / modèle` (ex. `Claude Code / claude-sonnet-5-5`, `OpenCode / <modèle>`). Écris-le en démarrant la tâche ; si tu changes de modèle en cours de route, ajoute-le à la suite.

## En cours

- [ ] **3. Fenêtres ouvertes** : liste + icônes, clic pour mettre au premier plan ou réduire, mises à jour en direct, chaque fenêtre sur la barre de son écran
  - Responsable : Claude Code / claude-sonnet-5-5 (code en place, en attente du test visuel)
- [ ] **Refonte du dock** (demande du mainteneur, 2026-12-04) : dock flottant en 4 parties séparées par des lignes verticales
  - Responsable : Claude Code / claude-sonnet-5-5
  - [x] Verre CSS sans flou Windows (retiré, voir DECISIONS), coins arrondis (22 px), marges, dock portrait plus serré, paddings réduits
  - [x] Partie 1 : Démarrer + Recherche (icône seule en portrait)
  - [x] Partie 2 : apps (regroupées par app), clic droit épingler/détacher/fermer, glisser-déposer, 8 max puis bouton « plus » (pop-up)
  - [x] Infrastructure de pop-ups (fenêtre partagée `popup`, ancrée au-dessus du bouton, Échap / clic ailleurs pour fermer)
  - [x] Partie 3 (widgets) : bouton Claude (nouvelle conversation, ouvre claude.ai) ; **à faire** : usage Claude (voir DECISIONS)
  - [x] Partie 4 (système) : boutons Wi-Fi, Bluetooth, Volume, Réglages qui ouvrent la page Windows correspondante ; **à faire** : vrais pop-ups
  - [x] Pop-up Volume (curseur + muet, Core Audio), validé par le mainteneur : **ordre voulu : Volume, puis Bluetooth, puis Wi-Fi / Ethernet**
  - [x] Pop-up Bluetooth (interrupteur, appareils associés, batterie des appareils connectés), validé par le mainteneur
  - [x] Pop-up Wi-Fi / Ethernet (connexion active, interrupteur Wi-Fi, liste des réseaux, connexion avec mot de passe), validé par le mainteneur
  - [x] Pourcentage de batterie de chaque appareil Bluetooth connecté : affiché dans le pop-up Bluetooth ; **reste** : l'afficher aussi dans le dock (partie 4)
  - [ ] Menu Démarrer maison (liste des apps, recherche, alimentation), ouvert au-dessus du bouton (voir DECISIONS)
  - [ ] Flou arrondi du dock (Windows.UI.Composition) : à étudier plus tard, aucun flou Windows pour l'instant
  - [ ] Widget « usage Claude » et autres widgets
  - [ ] Test visuel du mainteneur : pop-ups (Échap, clic ailleurs), épinglage, glisser-déposer, bouton « plus » avec plus de 8 apps

## À faire

- [ ] **4. Les bases** : bouton Démarrer, apps épinglées, horloge, i18n FR/EN
  - Responsable : à assigner
- [ ] **5. Remplacer la barre native** : masquage + raccourci d'urgence + restauration
  - Responsable : à assigner
- [ ] **6. Réglages** : fenêtre, thèmes, import/export, rechargement à chaud
  - Responsable : à assigner
- [ ] **Design system global** (plus tard, avant ou pendant l'étape 6) : un jeu unique de variables, tailles, espacements, rayons, ombres, animations et composants (bouton, curseur, liste, pop-up) réutilisés partout, pour que le dock, les pop-ups, le menu Démarrer et les réglages restent cohérents
  - Responsable : à assigner
- [ ] **7. Bonus** : lecteur média, plein écran, aperçus, zone de notification
  - Responsable : à assigner
- [ ] **8. Install Wizard** : assistant d'installation NSIS grand public (étape finale)
  - Responsable : à assigner

## Faites

- [x] **0. Scaffold** : Tauri 2 + React TS, validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
- [x] **1. Valider le look** : barre en verre (couche CSS) sur l'écran principal, espace réservé par AppBar, validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
- [x] **Documentation « le repo est la source de vérité »** : `AGENTS.md`, `CLAUDE.md`, `opencode.json`, `TASKS.md`, `docs/` (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
- [x] **2. Une barre par écran** : une barre `bar-<id>` par écran, DPI et orientation par écran, branchement/débranchement à chaud, config par écran (`enabled`, `elements`), validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
