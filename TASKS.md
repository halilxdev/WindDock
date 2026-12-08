# TASKS

Source de vérité des tâches (voir `AGENTS.md`, section « Source de vérité »). On coche une étape **uniquement après validation visuelle du mainteneur**. Définition détaillée des étapes : section « Roadmap » d'`AGENTS.md`.

**Responsable** : chaque tâche indique l'agent (harness) et le modèle qui l'a prise en charge, au format `harness / modèle` (ex. `Claude Code / claude-sonnet-5-5`, `OpenCode / <modèle>`). Écris-le en démarrant la tâche ; si tu changes de modèle en cours de route, ajoute-le à la suite.

## Jalon : première release publique (v1.0)

Décision du mainteneur (2026-12-05) : **pas de deadline, la qualité d'abord.** La première release publique n'est pas une bêta minimale : elle comprend l'installeur **et** le cycle de vie complet. Elle est prête quand tout ceci est coché :

- [ ] Tout ce qui est « à tester » ci-dessous est validé par le mainteneur
- [ ] Finition visuelle : le dock, les widgets, les pop-ups, le Démarrer et les réglages sont jugés beaux par le mainteneur (pas seulement corrects)
- [ ] Étape 8 : installeur NSIS grand public, démarrage automatique avec Windows (activé par défaut) : installation **validée par le mainteneur** (2026-12-05) ; démarrage avec Windows testé : 21 s de retard (délai de Windows sur la clé `Run`) et focus volé au Pense-bête ; tâche planifiée essayée puis abandonnée (quarantaine Defender), retour à `Run` ; correctif du focus **à re-tester** ; une seule instance (relancer = ouvrir les réglages) **à tester** ; journal sur disque et garde anti-blocage (`hang_guard.rs`) **à tester** (Claude Code / claude-opus-5-5)
- [ ] Étape 9a : mises à jour automatiques (Releases GitHub, signature vérifiée, clé hors dépôt) : **code fait, à tester** ; le mainteneur doit générer la clé et créer les secrets GitHub (`docs/RELEASE.md`)
- [x] Étape 9b : désinstallation propre (barre native restaurée, démarrage auto retiré, config gardée ou supprimée au choix), depuis Windows et depuis l'app : **validée par le mainteneur** (2026-12-05)
- [x] Étape 9c : signaler un bug (ticket GitHub pré-rempli, relu par l'utilisateur, rien d'envoyé seul) : **validé par le mainteneur** (2026-12-05)
- [ ] Build release testé (`npm run tauri build`) sur une machine propre ou un compte Windows neuf
- [ ] Nettoyage : README avec captures sans données perso, licence, version, variable de dev `WINDDOCK_BACKDROP` retirée : licence MIT et README faits (README principal en anglais, lien vers la version française en tête), `WINDDOCK_BACKDROP` déjà absente ; **reste les captures du README**
- [ ] Icône du programme (exe, installeur, raccourcis, réglages) : piste A « le dock » choisie, générée (`src-tauri/icons/source/icon.svg`, `npx tauri icon`), **à voir après installation**
- [ ] Publication de la Release GitHub

## En cours

- [ ] **« Graphite vivant »** (demande du mainteneur, 2026-12-07 : rendre WindDock beau au point de donner envie de l'installer, animations comprises, travail de nuit en autonomie) : direction choisie, « calme au repos, vivant sous la souris » ; ajouts autorisés : galerie de thèmes, écran de bienvenue, visuels du README. Branche `design/graphite-vivant`, un commit par amélioration. **Tout est à valider visuellement.**
  - Responsable : Claude Code / claude-sonnet-5-5
  - [x] Banc d'aperçu (`tools/preview/`) : les vraies pages avec de fausses données, captures par Edge sans fenêtre
  - [x] Signature : vague d'agrandissement, reflet sur le verre, rebond au lancement, assemblage du dock au démarrage : code en place, vérifié par captures, **à tester**
  - [x] Animations : pop-ups et aperçu, Démarrer, réglages, lecteur ; pop-ups démontés à la fermeture (captures chaque seconde en arrière-plan, bug corrigé) : code en place, **à tester**
  - [x] Premier Démarrer (rien d'épinglé, pas d'historique) : une carte dit comment épingler : code en place, vérifié par captures, **à tester**
  - [x] Dock sans aucune appli (premier démarrage, écran sans fenêtre) : plus de double trait autour d'une section vide : code en place, vérifié par captures, **à tester**
  - [x] Défauts vus à l'écran : débordement sur écran étroit, pop-ups décalés de 16 px, vide du lecteur, titres de fenêtres tronqués : code en place, vérifié par captures, **à tester**
  - [x] Widget météo qui recouvrait le dock sur un petit écran (1080p à 150 %) : version compacte et place réservée par le dock : code en place, **à tester**
  - [x] Galerie de thèmes (cartes avec un mini dock dessiné par le thème) et quatre thèmes fournis (Cristal, Minuit, Aurore, Braise) : code en place, vérifié par captures, **à tester**
  - [x] Écran de bienvenue au premier démarrage (trois étapes : vos écrans, choix du thème en direct, gestes et raccourci d'urgence), à revoir depuis Réglages > Général : code en place, vérifié par captures, **à tester**
  - [x] Haut-parleur du dock : son coupé visible, ondes selon le niveau ; molette dessus : volume, niveau affiché au-dessus (comme la barre de Windows 11) : captures, **à tester**
  - [x] L'icône réseau montre la vraie connexion (Ethernet, force du Wi-Fi, hors ligne) ; Bluetooth coupé : icône estompée ; les deux suivent aussitôt les panneaux (`radios-changed`) : captures, **à tester**
  - [x] Batterie d'un portable dans la section système (rouge sous 20 % hors secteur, éclair sur secteur, clic : réglages d'alimentation) : tests et captures, **à tester sur un portable**
  - [x] Survol d'une appli sans fenêtre : son nom dans une pastille de verre au-dessus, à la place de l'infobulle grise de Windows : code en place, vérifié par capture, **à tester**
  - [x] Appli qui réclame l'attention (clignotement de la barre de Windows, perdu une fois masquée) : case et trait orange, trois rebonds, cadre dans le Démarrer et l'aperçu, point sur « ⋯ » et sa liste ; un clic ouvre la fenêtre qui appelle : test manuel `attention` réussi et captures, **à tester**
  - [x] Dernière étape de la visite : « Lancer WindDock au démarrage de Windows » (même réglage que dans les réglages) : code en place, vérifié par captures, **à tester**
  - [x] Visuels du README (images de `docs/images/`, faites au banc d'aperçu), dont une animation du dock sous la souris : en place, **à valider**
  - [x] Pop-ups à la taille de leur contenu (fini les bandes vides), volume sans icône en double (molette), Wi-Fi sans réseaux grisés, menu des applis complété (« Nouvelle fenêtre », icônes), Maj+clic et clic du milieu : code en place, vérifié par captures, **à tester**
  - [x] Calendrier au clic sur l'horloge : code en place, vérifié par captures, **à tester**
  - [x] « Centre de notifications » dans le calendrier (la barre de Windows est masquée) : envoie Win+N ; **à tester : vérifier qu'il s'ouvre bien avec la barre masquée**
  - [x] Réglages > Général rangés en quatre groupes (comportement, mises à jour, aide, désinstallation) : code en place, vérifié par captures, **à tester**
  - [x] Clic droit sur le dock ou le widget : Gestionnaire des tâches et réglages : code en place, vérifié par captures, **à tester**
  - [x] Textes : « dock » partout pour la barre de WindDock (« barre des tâches » désigne celle de Windows) : en place
  - [x] Assistant d'installation aux couleurs de WindDock (icône du setup, images latérale et d'en-tête) : en place, images vérifiées par une compilation NSIS d'essai, **à voir au prochain `npm run tauri build`**
  - [x] Une appli fermée quitte le dock en rétrécissant, le dock se resserre en douceur : code en place, vérifié par captures, **à tester**
  - [x] « Choisir une ville » (widget sans ville) et « Changer de ville » (prévisions) ouvrent directement la page Widgets des réglages : code en place, **à tester**
  - [x] Clic sur le widget météo : prévisions des six prochains jours (barres de température sur une même échelle) : code en place, vérifié par captures, **à tester**
  - [x] La recherche du Démarrer trouve aussi les pages des Paramètres Windows (affichage, son, Bluetooth, mise à jour…), après les applis : code en place, vérifié par captures, **à tester**
  - [x] Page de chaque écran : aperçu de l'écran avec son dock tel que réglé (éléments et ordre, dock caché, dock désactivé), y compris l'écran « identique au premier » : code en place, vérifié par captures, **à tester**

- [x] **Démarrer en trois parties** (demande du mainteneur, 2026-12-04) : recherche au clavier en haut ; fenêtres ouvertes au milieu, tuiles calculées pour toutes tenir, plus petites quand il y en a beaucoup ; applis épinglées de l'écran et les plus utilisées en bas (comptage `usage.rs`) : code en place, validé par le mainteneur (2026-12-04) ; ajouts : croix pour fermer une fenêtre depuis sa tuile (une fenêtre qui demande d'enregistrer est montrée), liste des fenêtres en direct ; corrigé : blocage d'environ 1 s à la première lettre tapée (`get_icon` tournait sur le fil principal) ; tuiles qui débordaient de leur colonne (titre long) ; nombre d'onglets sur les tuiles (`tabs.rs`, affiché à partir de 2)
  - Responsable : Claude Code / claude-opus-5-5

- [x] **Recherche du Démarrer plus complète** (signalé par le mainteneur, 2026-12-04) : elle trouve aussi les programmes installés sans raccourci Démarrer (ex. VS Code, lus en lecture seule dans le registre « Applications installées »), et elle cherche dans les mots, les initiales (« gcc » -> GIGABYTE Control Center) et le nom de l'exe, avec un tri par pertinence : code en place, validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-opus-5-5

- [x] **Dock déplaçable horizontalement** (demande du mainteneur, 2026-12-04) : les séparateurs verticaux du dock servent de poignée (curseur `grab`), le dock suit la souris, s'aimante au centre quand on l'approche du milieu (petite animation), reste où on le dépose sinon, et sa position est mémorisée par écran (`dock_offset` dans `config.json`) ; pendant le glissement, un cadre discret (fenêtre `dock-target`) marque la place du dock centré : code en place et compilé, validé par le mainteneur (2026-12-04)
  - Responsable : OpenCode / DeepSeek V4.1 Flash Free

- [ ] **Refonte du dock** (demande du mainteneur, 2026-12-04) : dock flottant en 3 parties séparées par des lignes verticales (Démarrer, apps, système)
  - Responsable : Claude Code / claude-sonnet-5-5
  - [x] Verre CSS sans flou Windows (retiré, voir DECISIONS), coins arrondis (22 px), marges, dock portrait plus serré, paddings réduits
  - [x] Partie 1 : Démarrer (le bouton Recherche du dock a été retiré à la demande du mainteneur, 2026-12-04 : on cherche en tapant dans le pop-up Démarrer)
  - [x] Partie 2 : apps (regroupées par app), clic droit épingler/détacher/fermer, glisser-déposer, 8 max puis bouton « plus » (pop-up)
  - [x] Infrastructure de pop-ups (fenêtre partagée `popup`, ancrée au-dessus du bouton, Échap / clic ailleurs pour fermer)
  - [x] Partie 3 (widgets Claude) : **supprimée** à la demande du mainteneur (2026-12-04)
  - [x] Partie système : boutons Wi-Fi, Bluetooth, Volume (pop-ups faits ; le bouton Réglages a été retiré)
  - [x] Pop-up Volume (curseur + muet, Core Audio), validé par le mainteneur : **ordre voulu : Volume, puis Bluetooth, puis Wi-Fi / Ethernet**
  - [x] Pop-up Bluetooth (interrupteur, appareils associés, batterie des appareils connectés), validé par le mainteneur
  - [x] Pop-up Wi-Fi / Ethernet (connexion active, interrupteur Wi-Fi, liste des réseaux, connexion avec mot de passe), validé par le mainteneur
  - [x] Pourcentage de batterie de chaque appareil Bluetooth connecté : affiché dans le pop-up Bluetooth et dans le dock (au-dessus des boutons système) : icône du type d'appareil (clavier, souris, casque, manette, téléphone) colorée selon la batterie (vert, orange sous 50 %, rouge à 20 % ou moins), même taille que les boutons système, relue toutes les 30 s : code en place, à tester par le mainteneur
  - [x] Menu Démarrer maison : recherche, apps A à Z, alimentation, validé par le mainteneur
  - [x] Deux pop-ups distincts : Démarrer (options de base : alimentation, paramètres Windows, WinDock) et Recherche (apps) ; touche Windows = Démarrer (le menu natif s'ouvrait aussi : **corrigé le 2026-12-04**, voir ci-dessous) ; taper un caractère dans Démarrer bascule sur Recherche ; aligné à gauche du dock ; bouton Réglages retiré du dock : code en place, à tester par le mainteneur
  - [x] Fenêtre d'options de WindDock : le bouton « Options de WindDock » du menu Démarrer ouvre la fenêtre de réglages (étape 6)
  - [x] **Touche Windows : seul le menu WindDock s'ouvre** (le menu natif ne s'ouvre plus, même au deuxième appui) : cause trouvée et corrigée, hook déplacé dans un processus auxiliaire (`--key-helper`), vérifié par touches simulées (0 ouverture du menu natif sur 20 appuis, raccourcis Win+R intacts) ; **à valider par le mainteneur avec son vrai clavier** — **validé par le mainteneur (2026-12-04)**
    - Responsable : Claude Code / claude-opus-5-5
  - [x] Menu Démarrer : apps épinglées et plus utilisées (fait, validé)
  - [x] Menu Démarrer : catégories : abandonné (décision du mainteneur, pas de catégories)
  - [ ] **Verre dépoli** (demande du mainteneur, 2026-12-08 : « transparent mais granuleux et flou, glassmorphism Apple ») : flou de Windows derrière le dock et le widget (`glass.rs`), grain et bords lumineux, réglable dans « créer mon thème » : mesuré avec un programme d'essai (flou réel, coins lissés, derrière WebView2), compilé, **à tester dans l'application** (Claude Code / claude-sonnet-5-5)
  - [ ] **Thèmes « Limpide » et « Invisible »** (demande du mainteneur, 2026-12-08) : verre presque transparent à la façon de l'iPhone ; ni fond ni contour, flou à bord fondu, et pour un dock caché seulement sur le bureau : code en place, bord fondu mesuré à l'écran, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Retours sur le design** (2026-12-08) : tuile météo (et pochette) arrondie comme le dock, lueur sans bord au survol de l'heure : code en place, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Quatre thèmes osés** (demande du mainteneur, 2026-12-08, « ajoute des choses wow ») : Néon, Holographique, Brut, Phosphore : code en place, vus dans l'aperçu, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Halo de la pochette** (2026-12-08, ajout « wow ») : les couleurs de l'album débordent sur le verre pendant la lecture, désactivable par écran (Réglages > Écran) : code en place, vu dans l'aperçu, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Nouveaux widgets : Système et Minuteur de concentration** (demande du mainteneur, 2026-12-08), dans la même petite barre que la météo, désactivés par défaut (Réglages > Widgets) : code et tests en place, vus dans l'aperçu, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Thème « Caméléon »** (2026-12-08, ajout « wow ») : chaque dock prend les couleurs du fond d'écran de son écran et le suit quand il change : lecture du fond essayée sur le vrai bureau, couleurs vues dans l'aperçu, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Widget Batteries** (2026-12-08, ajout « wow ») : un anneau de charge par appareil Bluetooth connecté (et la batterie d'un portable), 4 au plus, désactivé par défaut : vu dans l'aperçu, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Widget Système personnalisable** (demande du mainteneur, 2026-12-08 : « GPU, SSD %, etc. ») : par écran, jusqu'à quatre mesures dans l'ordre choisi (processeur, mémoire, carte graphique, espace d'un disque, débit réseau) ; deux : anneaux l'un dans l'autre, plus : un anneau chacune ; lecture réelle vérifiée sur le PC de dev par un test (GPU compris, Windows en français) ; vu dans l'aperçu, **à tester** (Claude Code / claude-opus-5-5)
    - [ ] Plus tard, si demandé : activité du disque, mémoire de la carte graphique, températures (celle du processeur demande des droits administrateur : impossible)
    - [ ] Demande du mainteneur (2026-12-08) : quand un écran affiche ce widget, son dock n'affiche plus les batteries des appareils (seulement les boutons système) ; icône de la batterie du portable corrigée dans le widget (elle était toujours pleine) : vu dans l'aperçu, **à tester** (Claude Code / claude-opus-5-5)
  - [ ] **Thème « Horizon »** (2026-12-08, ajout « wow ») : les couleurs du dock suivent l'heure, sans saut (moins d'un degré de teinte par minute) : vu dans l'aperçu à sept heures de la journée, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Couleurs automatiques dans l'éditeur de thèmes** (2026-12-08) : « Celles du thème », « Selon le fond d'écran » ou « Selon l'heure » pour tout thème perso (la teinte, remplacée en mode automatique, est alors masquée) : vu dans l'aperçu, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Reflet de passage** (2026-12-08) : une bande de lumière traverse le dock et les widgets au démarrage et à chaque changement de thème : vu dans l'aperçu (image arrêtée), **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Thèmes dans le clic droit du dock** (2026-12-08) : une pastille par thème sous le menu, un clic l'applique, le nom survolé s'affiche : vu dans l'aperçu, **à tester** (Claude Code / claude-sonnet-5-5)
  - [x] Test visuel du mainteneur : épinglage / détachement, glisser-déposer, bouton « plus » validés (2026-12-04)

## À faire

- [x] **Réordonner les épinglées dans le Démarrer** (demande du mainteneur, 2026-12-07) : glisser-déposer avec les animations du dock, ordre commun avec les docks : validé par le mainteneur (2026-12-07)
  - Responsable : Claude Code / claude-sonnet-5-5

- [ ] **La touche Windows ouvre de nouveau le menu natif** (signalé par le mainteneur, 2026-12-07) : un défaut corrigé (relâchement non vu) ; test du mainteneur du 2026-12-07 sans menu natif, cause d'origine **non établie** ; diagnostic temporaire dans le journal (`trace_lone_key`), **à retirer avant la v1.0**
  - Responsable : Claude Code / claude-sonnet-5-5

- [x] **Épingler depuis la recherche du Démarrer et champ de recherche agrandi** (demande du mainteneur, 2026-12-07) : bouton punaise sur chaque résultat, champ de recherche agrandi : validé par le mainteneur et fusionné dans `main` (2026-12-07)
  - Responsable : Claude Code / claude-sonnet-5-5
  - [x] Épingler depuis la recherche : validé par le mainteneur (2026-12-07)
  - [x] Champ de recherche réduit (jugé trop gros) et dock visible au-dessus du Démarrer, même caché : validé par le mainteneur (2026-12-07) ; cas détaillés restant à cocher dans `docs/TESTS.md`

- [x] **Dock caché** (demande du mainteneur, 2026-12-04) : réglage par écran, le dock n'apparaît que lorsque la souris touche le bas de l'écran, jamais pendant une vidéo en plein écran : code en place (`autohide.rs`), animation d'entrée et de sortie, mise à jour immédiate depuis les réglages : validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5

- [ ] **6. Réglages** : fenêtre, thèmes, import/export, rechargement à chaud
  - Responsable : Claude Code / claude-sonnet-5-5
  - [x] 6a. Option `language` (`auto`, `fr`, `en`) et thèmes JSON (`themes/<nom>.json`, option `theme`), appliqués en direct : validé par le mainteneur (2026-12-04)
  - [x] 6a bis. `--bar-height`, `--bar-height-portrait` et `--bar-radius` pilotés par le thème (le Rust lit le thème) : validé par le mainteneur (2026-12-04)
  - [x] 6b. Affichage traduit de l'erreur de config ou de thème invalide (bouton d'avertissement sur le dock + pop-up) : validé par le mainteneur (2026-12-04)
  - [x] 6b. Fenêtre de réglages (langue, thème, barre native, et par écran : barre active, fenêtres affichées, apps visibles, éléments et leur ordre) : validé par le mainteneur (2026-12-04) ; barre latérale, option « différent de l'écran 1 » et défilement discret ajoutés
  - [x] 6c. Import / export de thèmes (page Apparence : boutons « Importer un thème… » et « Exporter ce thème… ») : validé par le mainteneur (2026-12-04)
  - [x] 6c bis. Design system, étape 1 « structure » : variables en trois niveaux (`src/styles/tokens.css`), composants communs (`src/ui/`), `docs/DESIGN.md` ; rendu inchangé : validé par le mainteneur (2026-12-04)
  - [x] 6c ter. Design system, étape 2 « refonte visuelle » : première direction « aurora glass » refusée ; **direction « verre à l'Apple » faite** (matière graphite, accent bleu plat, interrupteurs verts, pop-ups style Centre de contrôle, réglages style macOS) par Claude Code / claude-sonnet-5-5 le 2026-12-04, **à valider visuellement par le mainteneur** ; reste à unifier : voir « Ce qui n'est pas encore unifié » dans `docs/DESIGN.md` — **validé par le mainteneur (2026-12-04)**
  - [ ] Bouton « Créer mon propre thème » (page Apparence) : nom, puis éditeur (teinte du verre, opacité, arrondi, hauteurs, tailles d'icônes) qui enregistre tout seul et se voit en direct sur le dock ; modifier et supprimer un thème de l'utilisateur (`theme.rs`, `ThemeEditor.tsx`) : code en place, **à tester par le mainteneur** (Claude Code / claude-sonnet-5-5)
- [ ] **Widgets** (demande du mainteneur, 2026-12-05) : petites fenêtres séparées du dock mais avec les mêmes propriétés (verre, thème, dock caché, plein écran), déplaçables comme le dock (aimantation, position mémorisée). Réglage par écran, mais pour l'instant seulement sur l'écran principal (paysage). Premier widget : **Météo**
  - Responsable : Claude Code / claude-opus-5-5
  - [x] Widget Météo : fenêtre sur la ligne du dock, glissement horizontal mémorisé, ville saisie dans les réglages (Open-Meteo, rien d'automatique), suit le dock (caché, plein écran) : validé par le mainteneur (2026-12-05)
  - [ ] Retours du mainteneur : collé à droite du dock par défaut, aimant autour du dock, page « Widgets » dans les réglages, sans nom de ville : code en place, **à tester**
  - [ ] Retours suivants : animation de collage (ressort), dépôt sur le dock impossible, écart plus grand (22 px) : code en place, **à tester**
  - [ ] Retour du mainteneur (2026-12-08) : dock glissé vers le bord, il recouvrait le widget collé à ce côté : le dock s'arrête maintenant avant (tous les chemins qui le placent), un côté sans place n'est plus proposé au widget : tests, **à tester** (Claude Code / claude-sonnet-5-5)
  - [ ] **Widgets séparés ou groupés, sur chaque écran** (demande du mainteneur, 2026-12-08 : « séparés + transposables à chaque écran et en un seul dock également ») : par écran, liste ordonnée, « un seul dock » ou un dock par widget, empilés de chaque côté du dock ou libres ; glissés jusqu'à un autre écran, ils y passent avec leurs réglages. Corrige aussi le glissement cassé du dock de widgets (il ne bougeait plus quand le dock devait se pousser pour lui). Tests du placement, vu dans l'aperçu, **à tester** (Claude Code / claude-opus-5-5)
- [ ] **Refonte visuelle du dock et des widgets** (demande du mainteneur, 2026-12-05) : trois directions maquettées, **B « graphite profond » choisie** et appliquée (dock, Démarrer, apps actives, lecteur, boutons système, widget Météo) : puis ombre portée, hauteur réduite, pastilles système retirées, pop-ups en graphite, marges égales, arrondi proportionnel, réglages en graphite : code en place, **à tester**
  - Responsable : Claude Code / claude-opus-5-5
- [ ] **Apps épinglées et ordre identiques sur tous les docks** (demande du mainteneur, 2026-12-05) : code en place, **à tester**
  - Responsable : Claude Code / claude-opus-5-5
- [ ] **Design system global** (plus tard, avant ou pendant l'étape 6) : un jeu unique de variables, tailles, espacements, rayons, ombres, animations et composants (bouton, curseur, liste, pop-up) réutilisés partout, pour que le dock, les pop-ups, le menu Démarrer et les réglages restent cohérents
  - Responsable : à assigner
- [ ] **Animations** (plus tard, avec le design system) : à définir avec le mainteneur (liste des fenêtres, ouverture des pop-ups, apparition des icônes)
  - Responsable : à assigner
- [x] **Menu Démarrer plein écran** (demande du mainteneur, 2026-12-04) : écran plein écran sur le moniteur du dock, flou Windows derrière, miniatures vivantes des fenêtres ouvertes, recherche intégrée en haut, actions et alimentation en bas. Code fait, vérifié par captures sur l'écran paysage ; **à valider par le mainteneur** (écran portrait, clic sur une tuile, rendu) — **validé par le mainteneur (2026-12-04)**
  - Responsable : Claude Code / claude-opus-5-5
- [ ] **Fonds d'écran** (demande du mainteneur, 2026-12-08) : page des réglages « Fonds d'écran » : fond fourni, sa propre image, ou ne rien changer ; un écran ou tous, dessiné à la taille de chacun ; retour aux fonds d'avant (aussi à la désinstallation). Code et tests en place, vu dans l'aperçu ; **aucun fond n'a encore été appliqué pour de vrai : à tester**
  - Responsable : Claude Code / claude-sonnet-5-5
  - [ ] Le mainteneur choisit ses images et les dépose dans `src/wallpapers/images/` (notice dans ce dossier) ; les huit dessins faits par code les attendent
  - [ ] **Au fil du jour** (2026-12-08, ajout « wow ») : un fond qui suit l'heure, redessiné tous les quarts d'heure, y compris sur un écran sans dock : vu dans l'aperçu, **à tester**
- [ ] **Alt+Tab à la façon de WindDock** (idée du mainteneur, 2026-12-08, « à ajouter plus tard, si possible ») : remplacer ou habiller le sélecteur de fenêtres de Windows (verre, thème, aperçus, écran par écran). Pistes à vérifier avant de promettre : le crochet clavier bas niveau qui gère déjà la touche Windows (`keyhook.rs`) peut intercepter Alt+Tab sans injection ni droits administrateur (règle n° 2) ; les aperçus viendraient de `DwmRegisterThumbnail` (déjà prévu pour le survol) ; Ctrl+Alt+Tab, Win+Tab et les fenêtres lancées en administrateur (inaccessibles sans droits) restent à Windows. Rien n'est codé.
- [ ] **10. Rangement intelligent des fenêtres : le prochain grand projet** (mainteneur, 2026-12-08) : placer les fenêtres selon les écrans (lecture et code sur le vertical, jeux en paysage…), par des règles et des algorithmes (pas d'IA). Déjà tranché : sur demande (bouton et raccourci), « remettre comme avant » indispensable, profils plus tard, écran choisi catégorie par catégorie. **Questions 2 à 6, 8 et 9 à reprendre avec le mainteneur** : `docs/ARRANGEMENT.md`. Rien n'est codé, et rien ne doit l'être avant ces réponses et la fin des étapes en cours.
  - Responsable : à assigner
- [ ] **Zone de notification (icônes de la barre native)** : **abandonnée pour l'instant** (décision du mainteneur, 2026-12-04). La flèche qui ouvrait le panneau « icônes cachées » de Windows a été retirée : elle n'était pas fiable une fois la barre native cachée. Mesures et pistes dans `docs/DECISIONS.md`, à reprendre à l'étape 7
  - Responsable : à assigner
- [ ] **Refonte du menu Démarrer selon les thèmes** (demande du mainteneur, 2026-12-08) : toutes ses parties dans le verre du dock (`ui/Glass.module.css`, lu depuis les variables `--bar-*` : Brut, Néon, Phosphore, Invisible, Cristal s'y appliquent) ; couleurs de Caméléon et Horizon reprises par les pop-ups et le Démarrer (sans flash à l'ouverture) ; actions en haut (WindDock à gauche, alimentation à droite, « Quitter » discret, confirmation dans le bouton) ; titre accroché aux fenêtres, rangées équilibrées ; épinglées et plus utilisées sur une seule étagère ; fenêtre active entourée de l'accent (elle ne se voyait plus) ; portrait ; reflet à l'ouverture : vu dans l'aperçu (7 cas), **à tester** (Claude Code / claude-opus-5-5)
    - [ ] Reste : vrai flou `glass.rs` derrière le Démarrer (aujourd'hui l'acrylique de `backdrop.rs`, teinte fixe), à essayer sur Windows
- [ ] **Bug : dock (non caché) resté affiché sur une vidéo YouTube ou X en plein écran** (signalé par le mainteneur, 2026-12-08) : une fenêtre « agrandie » était toujours ignorée, or un navigateur agrandi le reste quand une vidéo passe en plein écran (il retire seulement sa barre de titre). Une fenêtre agrandie sans barre de titre compte maintenant comme plein écran ; tests, **à tester** (Claude Code / claude-opus-5-5)
- [ ] **Barre latérale** (demande du mainteneur, 2026-12-08 : « une sidebar fine sur les écrans en paysage pour y rajouter certaines choses ») : sur un écran paysage, les widgets de l'écran peuvent se ranger dans une colonne de verre fine sur son bord (Réglages > Widgets > « Dans une barre latérale », côté auto, gauche ou droite). Aussi épaisse que le dock est haut, à la hauteur de son contenu, centrée au-dessus du dock ; elle réserve sa bande (les fenêtres agrandies s'arrêtent à côté), disparaît en plein écran, ses panneaux s'ouvrent à côté. Code et tests en place, vue dans l'aperçu (cinq thèmes), **à tester**
  - Responsable : Claude Code / claude-opus-5-5
  - [ ] Plus tard, si demandé : d'autres choses dans la barre (horloge, raccourcis, dossiers), un widget à la fois dans le dock et dans la barre, la barre qui se cache comme le dock
- [ ] **7. Bonus** : lecteur média, plein écran, aperçus, zone de notification
  - [ ] Lecteur média (élément `media`, `media.rs`), aperçus au survol des applis du dock (`hover_preview.rs`), clic droit natif désactivé : code en place, **à tester par le mainteneur** (Claude Code / claude-sonnet-5-5) ; miniatures refaites le 2026-12-05 : captures d'image (`shots.rs`) au lieu de miniatures DWM, coins arrondis et sans écart, **à tester par le mainteneur** ; lecteur média actif par défaut, 3e position, absent si rien ne joue
  - [ ] Lecteur média : les clips courts (X, Shorts) ne prennent plus le lecteur, le dernier vrai média reste affiché (demande du mainteneur, 2026-12-05) : code en place, **à tester** (Claude Code / claude-opus-5-5)
  - Responsable : à assigner
- [ ] **8. Install Wizard** : assistant d'installation NSIS grand public
  - Responsable : à assigner
  - [ ] **Démarrage automatique** (demande du mainteneur, 2026-12-05) : une fois installé, WindDock s'ouvre tout seul au démarrage de Windows (`HKCU\...\Run`, activé par défaut, option décochable dans l'assistant et dans les réglages, retirée à la désinstallation)
- [ ] **9. Cycle de vie du produit** (étape finale, avec la 8) : mises à jour automatiques (Releases GitHub, signature, clé hors dépôt), désinstallation propre (barre native restaurée, option de démarrage retirée, config gardée ou supprimée au choix), signalement de bugs (ticket GitHub pré-rempli relu par l'utilisateur, aucune donnée perso sans accord)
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
- [x] **3. Fenêtres ouvertes** : liste + icônes, clic pour mettre au premier plan ou réduire, mises à jour en direct, chaque fenêtre sur la barre de son écran
  - Responsable : Claude Code / claude-sonnet-5-5 (validé par le mainteneur, 2026-12-04)
- [x] **4. Les bases** : bouton Démarrer, apps épinglées, horloge, i18n FR/EN (Démarrer et apps épinglées déjà faits avec la refonte du dock ; horloge faite, à droite du dock après les icônes système ; balayage de l'i18n fait le 2026-12-04, voir DECISIONS : validé par le mainteneur, 2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
- [x] **5. Remplacer la barre native** : masquage + raccourci d'urgence + restauration, validé par le mainteneur (2026-12-04)
  - Responsable : Claude Code / claude-sonnet-5-5
  - [x] Filet de sécurité : raccourci `Ctrl+Alt+Shift+F12`, restauration à la fermeture, panic hook, processus gardien
  - [x] Masquage de la barre native, **actif par défaut** (`"hide_native_taskbar": false` dans `config.json` pour le désactiver)
  - [x] Tests du mainteneur : masquage, raccourci d'urgence, fin brutale, placement des docks / fenêtres maximisées : OK
