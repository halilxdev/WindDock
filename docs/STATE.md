# État courant

_Dernière mise à jour : 2026-12-08 · Dernier agent : Claude Code / claude-opus-5-5_

Court et réécrit à chaque session. Détail des tâches : `TASKS.md`. Pourquoi et pièges : `docs/DECISIONS.md`. Code : `docs/ARCHITECTURE.md`.

## Où on en est

- **Validé par le mainteneur** : étapes 0 à 5 ; réglages, thèmes, import/export ; design « verre à l'Apple » ; Démarrer plein écran en trois parties ; recherche ; touche Windows ; dock déplaçable ; dock caché ; widget Météo (première version) ; installation, désinstallation et signalement de bug.
- **Validé le 2026-12-07** : épingler depuis la recherche, champ de recherche, dock visible au-dessus du Démarrer, réordonner les épinglées.
- **Branche `design/graphite-vivant`** (travail en autonomie, **rien de validé à l'écran**, ni poussée ni fusionnée) : voir l'entrée « Graphite vivant » de `TASKS.md`. Vérifiée par compilation, tests et captures du banc d'aperçu (`tools/preview/`), pas dans l'application.
- **À surveiller** : le menu Démarrer natif est revenu une fois avec la touche Windows ; cause non établie, trace temporaire dans le journal (`keyhook.rs`), à retirer avant la v1.0.
- **Jalon en cours** : première release publique (v1.0), voir `TASKS.md`.
- **Prochain grand projet** : le rangement intelligent des fenêtres (`docs/ARRANGEMENT.md`) ; réponses partielles du mainteneur, questions 2 à 6, 8 et 9 à reprendre avec lui.

## À tester par le mainteneur

Liste à cocher : [`TESTS.md`](TESTS.md).

Branche `design/graphite-vivant`, à voir sur les **deux écrans**. Pour essayer vite les derniers ajouts : clic droit sur le dock (thèmes), puis Réglages > Widgets et Réglages > Fonds d'écran.

- **Fonds d'écran** (2026-12-08, nouveau) : rien n'a encore été appliqué sur un vrai bureau (l'agent ne change pas vos fonds). Commencer par un seul écran, puis « Remettre ». Essayer aussi « Au fil du jour », qui suit l'heure. Cases détaillées dans `docs/TESTS.md`.

- Vague d'agrandissement, reflet sur le verre, rebond au lancement d'une appli, assemblage du dock au démarrage, départ d'une appli fermée (elle rétrécit, le dock se resserre) ; tout calme avec les animations réduites de Windows.
- Pop-ups, aperçu au survol, Démarrer, pages de réglages : animation d'ouverture, sans image furtive de l'ancien contenu à la réouverture d'un pop-up.
- Pop-ups et aperçu centrés sur leur bouton.
- Widget météo : ne recouvre plus le dock ; sur un écran principal de moins de 1440 px logiques il est compact (icône et température). Vérifier aussi un grand écran (version complète) et le déplacement du widget.
- **Menu Démarrer refait** (2026-12-08, nouveau) : il suit le thème comme le dock (essayer Brut, Caméléon, Cristal) ; actions déplacées en haut.
- **Plein écran depuis un navigateur agrandi** (bug du 2026-12-08, corrigé) : vidéo YouTube ou X en plein écran, le dock doit disparaître.
- **Barre latérale** (2026-12-08, nouveau) : Réglages > Widgets, écran paysage, « Dans une barre latérale ». Vérifier que les fenêtres agrandies s'arrêtent à côté, qu'elle disparaît en plein écran, que les panneaux (météo, Bluetooth) s'ouvrent à côté d'elle, puis qu'en la désactivant l'espace est rendu au bureau.
- **Widget Système personnalisable** (2026-12-08, nouveau) : GPU, espace disque, réseau en plus du processeur et de la mémoire ; comparer au Gestionnaire des tâches.
- **Widgets sur chaque écran, séparés ou groupés** (2026-12-08, nouveau) : Réglages > Widgets, un onglet par écran ; « Un seul dock » coupé, chaque widget a sa barre. Glisser un widget le long du dock (il s'aimante entre deux autres), puis jusqu'à l'autre écran : il y reste après un redémarrage de WindDock.
- **Dock glissé vers un widget** (retour du 2026-12-08, corrigé) : le dock s'arrête quand le widget collé touche la marge ; un widget libre au bord passe de l'autre côté.
- **Verre dépoli** (demande du 2026-12-08) : flou derrière le dock et le widget, sur les deux écrans : coins propres (pas de carré ni d'escalier), flou qui suit l'entrée, le dock caché, le glissement ; thème Cristal ; interrupteur « Verre dépoli » dans « créer mon thème » ; effets de transparence de Windows coupés : le dock redevient opaque.
- **Thèmes osés** (2026-12-08) : Néon, Holographique (l'irisation suit la souris), Brut, Phosphore (icônes ambrées, en couleur au survol) : les deux écrans, un pop-up, le Démarrer, les réglages.
- **Widget Batteries** (2026-12-08, Réglages > Widgets) : anneaux des appareils connectés qui donnent leur charge, couleurs comme dans le dock ; clic : panneau Bluetooth ; sans appareil : « Aucun appareil ».
- **Thème Horizon** : couleurs selon l'heure ; à revoir à différents moments de la journée.
- **Reflet** : au démarrage et à chaque changement de thème, un reflet traverse les docks et les widgets une seule fois.
- **Clic droit sur le dock** (2026-12-08) : une pastille par thème ; un clic change le thème ; le menu doit rester ouvert pour en essayer plusieurs (le rechargement de la config n'a pas été essayé en vrai : s'il se ferme, le signaler).
- **Thème Caméléon** (2026-12-08) : deux fonds d'écran différents, un par écran : chaque dock prend ses couleurs ; changer de fond : suivi en 15 s au plus ; fond uni ; retour à un autre thème : plus aucune couleur du fond.
- **Visite de bienvenue** : les treize thèmes en quatre colonnes, tous visibles sans défiler.
- **Widgets Système et Minuteur** (2026-12-08, à activer dans Réglages > Widgets) : chiffres comparés au Gestionnaire des tâches ; clic = Gestionnaire des tâches ; minuteur : clic, pause, remise à zéro, molette, son à la fin ; la barre de widgets se glisse et s'aimante comme avant, et le dock lui laisse la place.
- **Halo de la pochette** (2026-12-08) : pendant la lecture, lueur aux couleurs de l'album derrière le lecteur ; elle s'éteint en pause ; rien avec Invisible et Brut. Interrupteur par écran (page de l'écran, « Halo aux couleurs de la pochette »).
- **Thèmes « Limpide » et « Invisible »** (2026-12-08) : les deux écrans ; Invisible avec un dock caché : sorti sur le bureau (flou), puis sur une fenêtre (pas de flou).
- **Tuile météo et pochette** arrondies comme le dock (essayer Minuit et Braise, et l'arrondi du créateur de thèmes) ; **heure au survol** : lueur sans bord.
- Écran étroit ou grande échelle avec beaucoup d'applis : le dock reste entier, le surplus est dans « ⋯ ».
- **Écran de bienvenue** : s'ouvre une fois au prochain lancement (la config n'a pas encore `welcome_shown`) ; le choix d'un thème change les docks derrière ; « Revoir la visite » dans Réglages > Général.
- Réglages > Apparence : **galerie de thèmes** (essayer Cristal, clair, sur les deux écrans : dock, widget, pop-ups, Démarrer, réglages), « créer mon thème » copie le thème en cours et propose des « Couleurs » automatiques ; la barre de titre des réglages suit le thème.
- Démarrer et aperçu au survol : la croix est maintenant **en haut à droite de l'aperçu** (au survol) et le nombre d'onglets en bas à droite de l'image ; dernière rangée de tuiles centrée.
- **Pop-ups** (volume, Bluetooth, Wi-Fi, menu, mise à jour, « ⋯ ») : à la taille de leur contenu, au-dessus du dock ; un clic dans la zone libre au-dessus les ferme (la fenêtre est plus grande que le panneau : vérifier qu'aucun rectangle n'apparaît autour) ; molette sur le volume.
- **Clic sur l'horloge** : calendrier (heure, date, un mois à la fois, molette ou flèches, clic sur le mois pour revenir à aujourd'hui). **« Centre de notifications »** en bas : à vérifier barre de Windows masquée (envoie Win+N, jamais essayé en vrai).
- **Réglages > Général** : quatre groupes ; tester « Désinstaller… » jusqu'à la confirmation (puis Annuler) et « Signaler… ».
- **Clic sur le widget météo** : prévisions (aujourd'hui + 5 jours) ; glisser le widget ne doit pas les ouvrir ; un second clic les ferme.
- **Clic droit** sur le fond du dock et sur le widget météo : « Gestionnaire des tâches » et « Réglages de WindDock » (sur les deux écrans, et avec le dock caché : il doit rester tant que le menu est ouvert).
- **Réglages > page d'un écran** : l'aperçu en haut suit les interrupteurs et l'ordre des éléments ; l'aperçu de l'écran 2 « identique au 1 » suit aussi les changements de l'écran 1.
- **Au prochain `npm run tauri build`** : le fichier `setup.exe` porte l'icône WindDock et l'assistant ses images (sur les écrans à forte échelle aussi).
- **Recherche** (Démarrer) : taper « écran », « son », « wifi »… propose la page des Paramètres Windows après les applis ; Entrée l'ouvre au premier plan.
- **Haut-parleur du dock** : montre muet et niveau ; la molette dessus règle le volume.
- **Icône réseau** : Ethernet, force du Wi-Fi ou hors ligne ; Bluetooth coupé estompé ; mise à jour immédiate depuis les panneaux.
- **Batterie** (nouveau, portables) : icône dans la section système ; aucune sur un PC fixe (à confirmer sur celui-ci).
- **Survol d'une appli fermée** : son nom en pastille au-dessus (plus d'infobulle grise) ; vérifier la largeur sur les deux écrans.
- **Appli qui réclame l'attention** (nouveau) : une appli qui clignoterait dans la barre de Windows s'allume en orange sur le dock (trois rebonds). À vérifier avec une vraie messagerie ; avec le dock caché, il ne sort pas tout seul.
- **Visite** : dernière étape avec « Lancer WindDock au démarrage de Windows » (en dev, une note dit que seul WindDock installé agit).
- **Premier lancement** : dock sans appli resserré (pas de double trait), premier Démarrer avec la carte « Épinglées » qui dit comment épingler ; widget sans ville et « Changer de ville » : réglages sur la page Widgets, champ de ville prêt à la saisie.
- **Menu d'une appli** (clic droit) : « Nouvelle fenêtre » / « Ouvrir » ; **Maj+clic** et **clic du milieu** sur le dock : nouvelle fenêtre (essayer navigateur, explorateur, terminal).

Avant la branche :

- Démarrage avec Windows après installation : retour à la clé `Run` (Defender a mis la tâche planifiée en quarantaine, délai accepté), correctif du focus.
- WindDock figé : garde anti-blocage (`hang_guard.rs`), journal `%LOCALAPPDATA%\com.winddock.app\winddock.log`, sortie forcée par `Ctrl+Alt+Shift+F12`.
- Une seule instance : relancer ouvre les réglages.
- Look « graphite profond » : dock, widget, pop-ups, réglages, ombre, marges.
- Widgets : collage au dock, aimant, animation, page « Widgets ».
- Apps épinglées et ordre communs à tous les docks.
- Étape 7 : lecteur média (dont les clips courts), aperçus au survol, captures de fenêtres (`shots.rs`), masquage en plein écran.
- Créateur de thèmes.
- Mises à jour automatiques.
- Icône du programme après installation.

## Non vérifié

- Écran portrait, échelles DPI différentes et branchement à chaud sur les derniers lots.
- Widget quand le dock est caché.
- Fenêtres qui refusent la capture ; coût CPU des captures avec beaucoup de fenêtres.

## Limites connues

- Position `bottom` uniquement.
- `ExitRequested` sans code est bloqué : l'app ne quitte pas quand la dernière barre disparaît.
- Zone de notification : abandonnée pour l'instant (pistes dans `docs/DECISIONS.md`).
- Un AppBar fantôme (arrêt brutal de `tauri dev`) se purge en redémarrant l'explorateur.

## Blocage et prochaine action

- **Blocage pour publier** : la clé publique de mise à jour de `tauri.conf.json` est encore provisoire ; le mainteneur doit générer la clé et créer les secrets GitHub (`docs/RELEASE.md`).
- **Prochaine action** : le mainteneur teste la liste ci-dessus ; puis build release sur un compte Windows neuf, publication. Les images du README (`docs/images/`) sortent du banc d'aperçu : à valider, ou à remplacer par de vraies captures.
