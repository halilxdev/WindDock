# Tests manuels du mainteneur

Liste à cocher avant la v1.0. Un test coché ici se reporte dans `TASKS.md`.

## Avec `npm run tauri dev`

**Graphite vivant (branche `design/graphite-vivant`), sur les deux écrans**
- [ ] Dock : vague d'agrandissement, reflet, rebond au lancement, assemblage au démarrage, départ d'une appli fermée sans saccade ; tout calme avec « Effets d'animation » désactivés dans Windows.
- [ ] Molette sur le haut-parleur du dock : le volume change, le niveau s'affiche au-dessus sans clignoter ; coupé (touche muet) : l'icône barrée en 2 s au plus ; molette vers le bas sur un son coupé : rien.
- [ ] Icône réseau : Ethernet branché, Wi-Fi (barres selon la distance), hors ligne ; Bluetooth ou Wi-Fi coupé depuis le panneau : l'icône change aussitôt.
- [ ] Sur un portable : la batterie suit le niveau et le câble (10 s au plus), clic : réglages d'alimentation ; sur un PC fixe, aucune icône.
- [ ] Survol d'une appli épinglée sans fenêtre : son nom au-dessus, centré, jamais coupé (noms longs, écran portrait, dock caché) ; il disparaît en quittant l'icône ou au clic.
- [ ] Attention : une appli en arrière-plan qui clignote (message reçu dans une messagerie, par exemple) : case orange et trois rebonds ; un clic ouvre cette fenêtre et l'orange s'éteint ; aussi dans le Démarrer et l'aperçu au survol.
- [ ] Beaucoup d'applis sur un écran étroit : le dock reste entier, le surplus est dans « ⋯ ».
- [ ] Visite, dernière étape : couper « Lancer au démarrage » le coupe aussi dans les réglages (et, avec WindDock installé, au prochain démarrage de Windows).
- [ ] Démarrer sans rien d'épinglé ni d'applis fréquentes : la carte « Épinglées » explique comment épingler.
- [ ] Aucune appli (rien d'épinglé, aucune fenêtre sur l'écran) : le dock se resserre sans double trait ; une appli qui s'ouvre y revient.
- [ ] Pop-ups : à la taille de leur contenu, centrés sur leur bouton, aucun rectangle autour, un clic au-dessus les ferme, pas d'ancien contenu à la réouverture.
- [ ] Molette sur le volume et sur le calendrier (et pavé tactile s'il y en a un).
- [ ] Clic sur l'horloge : calendrier.
- [ ] Calendrier > « Centre de notifications » : il s'ouvre (barre de Windows masquée, sur les deux écrans) et reste ouvert.
- [ ] Recherche du Démarrer : « écran », « son », « wifi », « mise à jour » ouvrent la bonne page des Paramètres Windows (clic et Entrée), et la fenêtre passe devant.
- [ ] Clic droit sur une appli, Maj+clic, clic du milieu : nouvelle fenêtre (navigateur, explorateur, terminal).
- [ ] Clic sur le widget météo : prévisions ; un glisser du widget ne les ouvre pas, un second clic les ferme.
- [ ] Widget sans ville (clic) et « Changer de ville » : les réglages s'ouvrent sur la page Widgets, même s'ils étaient déjà ouverts ailleurs.
- [ ] Clic droit sur le fond du dock et sur le widget : le Gestionnaire des tâches et les réglages s'ouvrent ; dock caché : il reste tant que le menu est ouvert.
- [ ] Aperçu au survol et Démarrer : croix en haut à droite de l'aperçu, nombre d'onglets sur l'image.
- [ ] Les quatre thèmes fournis, dont Cristal (clair) partout : dock, widget, pop-ups, Démarrer, réglages, barre de titre.
- [ ] Bienvenue au premier lancement ; le thème choisi change les docks (et les réglages s'ils sont ouverts).
- [ ] Réglages : Général en quatre groupes, aperçu en haut de la page de chaque écran.
- [ ] Widget météo : ne recouvre plus le dock (compact sur un écran principal de moins de 1440 px logiques) et se déplace toujours.

**Stabilité**
- [ ] Usage prolongé avec beaucoup de fenêtres : pas de blocage.
- [ ] `Ctrl+Alt+Shift+F12` : la barre Windows revient et l'app quitte.
- [ ] Relancer WindDock pendant qu'il tourne : les réglages s'ouvrent, sans second dock.

**Les deux écrans**
- [ ] Portrait et paysage : dock, Démarrer, pop-ups, aperçus.
- [ ] Débrancher et rebrancher un écran (ou `Win+P`).
- [ ] Une app épinglée et son ordre sont identiques sur les deux docks.

**Apparence**
- [ ] Look « graphite profond » : dock, widget, pop-ups, réglages, ombre, marges.
- [ ] Créer, modifier et supprimer un thème : le dock et le widget suivent.

**Verre dépoli** (branche `design/graphite-vivant`, les deux écrans)
- [ ] Le dock et le widget laissent voir le fond flouté, avec un grain ; coins arrondis propres, aucun carré ni escalier autour.
- [ ] Le flou suit : entrée au démarrage, dock caché qui apparaît et repart, glissement du dock et du widget, ouverture du lecteur.
- [ ] Une fenêtre passée sous le dock (agrandie ou glissée) se voit floutée.
- [ ] Vidéo ou jeu en plein écran : rien ne reste par-dessus ; au retour le flou est là.
- [ ] Démarrer, sur les deux écrans et avec plusieurs thèmes (dont Brut, Caméléon, Cristal, Invisible) : même matière que le dock, actions en haut, fenêtre active entourée, double clic sur Redémarrer (le bouton dit « Redémarrer ? »), recherche, premier lancement.
- [ ] Navigateur **agrandi**, vidéo YouTube puis X en plein écran (bouton du lecteur, puis F11) : le dock non caché et ses widgets disparaissent, et reviennent à la sortie. Navigateur agrandi sans plein écran, dock caché : le dock sort toujours en touchant le bas.
- [ ] Windows > Personnalisation > Couleurs > « Effets de transparence » désactivé : dock opaque comme avant ; réactivé : le flou revient.
- [ ] Texte et icônes lisibles sur votre fond d'écran (sinon dire quel écran, quel thème).
- [ ] Paramètres > Écran > changer l'échelle d'un écran : le flou garde la forme du dock.
- [ ] Quitter WindDock (réglages, puis Ctrl+Alt+Maj+F12 au lancement suivant) : fermeture immédiate, sans message d'erreur.
- [ ] Réglages (Apparence, pages d'écran) et bienvenue : les petits docks montrent le même verre.

**Thèmes « Limpide » et « Invisible »** (les deux écrans)
- [ ] Limpide : on voit presque tout le fond d'écran, flou léger et granuleux, liseré brillant ; texte et icônes lisibles sur votre fond.
- [ ] Invisible : pas de fond ni de contour, aucun rectangle visible ; sur un fond chargé, flou doux sans bord net.
- [ ] Invisible, dock caché, bureau vide sous le dock : il sort avec son flou.
- [ ] Invisible, dock caché, une fenêtre sous le dock (agrandie par exemple) : il sort sans flou, widget compris.
- [ ] Invisible, dock caché sorti : ouvrir une fenêtre depuis le dock enlève le flou ; la réduire le rend.
- [ ] Minuit : tuiles Démarrer et météo rondes ; Braise : plus droites ; créateur de thèmes, curseur « arrondi » : les tuiles suivent.
- [ ] Survol de l'heure : lueur douce, sans bord ni rectangle (aussi avec Cristal).
- [ ] Écran portrait avec widget (s'il y en a un) : mêmes arrondis que le dock.

**Thèmes osés** (les deux écrans)
- [ ] Néon : halo magenta et cyan autour du dock et du widget, rien de coupé au bord.
- [ ] Holographique : texte lisible ; passer la souris fait glisser un reflet arc-en-ciel.
- [ ] Brut : contour noir et ombre dure nets, coins propres ; menus et réglages jaunes lisibles.
- [ ] Phosphore : icônes ambrées, en couleur au survol ; texte lisible.
- [ ] Revenir sur Graphite : aucune trace du thème précédent.

**Halo de la pochette**
- [ ] Lancer de la musique avec une pochette colorée : lueur douce de ses couleurs derrière le lecteur, sans bord ; elle suit le changement de morceau et s'efface en pause.
- [ ] Page d'un écran : couper « Halo aux couleurs de la pochette » éteint la lueur sur ce seul écran (l'écran 2 suit l'écran 1 tant qu'il n'est pas « différent »).
- [ ] Écran portrait : même effet, dans la hauteur du dock.

**Thème « Horizon »**
- [ ] Les couleurs correspondent au moment de la journée, sur les deux écrans et les widgets, et glissent sans saut.
- [ ] Après une mise en veille, le dock reprend la couleur de l'heure en 15 secondes au plus.

**Éditeur de thèmes**
- [ ] Créer un thème à partir de Caméléon : « Couleurs » indique le fond d'écran, pas de teinte ; passer à « Celles du thème » fait revenir la teinte, qui agit sur le dock.
- [ ] Sur un thème perso quelconque, choisir « Selon l'heure » : le dock suit l'heure.

**Reflet de passage**
- [ ] Au lancement : un reflet traverse chaque dock (et les widgets) une fois, après leur montée.
- [ ] Changer de thème : le reflet repasse sur les deux écrans ; aucun avec Invisible et Brut, ni avec les animations Windows coupées.

**Thèmes depuis le clic droit**
- [ ] Clic droit sur le dock (et sur un widget) : le menu propose une pastille par thème, celle en cours entourée.
- [ ] Survol d'une pastille : son nom s'affiche. Clic : le thème s'applique sur les deux écrans ; le menu reste ouvert.
- [ ] Sur l'écran portrait aussi, le menu reste entier et au-dessus du dock.

**Thème « Caméléon »**
- [ ] Un fond d'écran différent sur chaque écran : chaque dock (et les widgets) prend les couleurs du sien.
- [ ] Changer de fond d'écran : le dock suit en 15 secondes au plus. Diaporama de fonds : il suit aussi.
- [ ] Fond uni (couleur) : couleurs discrètes, rien de cassé.
- [ ] Revenir à Graphite : le bleu habituel revient tout de suite.

**Widgets**
- [ ] Réglages > Widgets : activer « Système » et « Minuteur » ; la petite barre les ajoute à côté de la météo, le dock se pousse si besoin.
- [ ] Système : chiffres proches de ceux du Gestionnaire des tâches ; anneau rouge au-delà de 85 % ; un clic ouvre le Gestionnaire des tâches.
- [ ] Minuteur : un clic lance, un autre met en pause ; la molette change la durée (à l'arrêt) ; le bouton remet à zéro sans déplacer la barre ; à la fin, l'anneau passe au vert, rebondit et un son discret retentit.
- [ ] Batteries : un anneau par appareil connecté qui donne sa charge (vert, orange, rouge), pourcentages identiques au panneau Bluetooth ; clic : panneau Bluetooth au-dessus du widget ; tout déconnecter : « Aucun appareil ».
- [ ] Les quatre ensemble, puis le minuteur seul (météo désactivée).
- [ ] Widget Système : Réglages > Widgets, ajouter Carte graphique, Espace disque, Réseau ; plus de deux mesures donnent un anneau chacune. Lancer un jeu ou une vidéo : le GPU monte comme dans le Gestionnaire des tâches ; un téléchargement : le débit suit. Choisir un autre disque.
- [ ] Barre latérale : Réglages > Widgets, écran paysage, « Dans une barre latérale » : les widgets quittent le dock pour une colonne au bord droit (ou gauche si l'autre écran touche le bord droit) ; une fenêtre agrandie s'arrête à côté ; « Gauche » et « Droite » la déplacent ; un clic sur la météo ou les batteries ouvre le panneau à côté de la barre ; une vidéo en plein écran la cache ; la désactiver rend l'espace (fenêtre agrandie de nouveau pleine largeur) ; quitter WindDock aussi. L'option n'apparaît pas sur l'écran portrait.
- [ ] Widget Batteries sur un écran : le dock de cet écran n'affiche plus les batteries des appareils, celui de l'autre écran (sans le widget) les garde.
- [ ] Glisser le widget : il s'aimante aux côtés du dock sans jamais se poser dessus.
- [ ] Widget collé à gauche, dock glissé tout à gauche : le dock s'arrête quand le widget touche la marge (pareil à droite) ; widget libre près d'un bord : le dock le fait passer de l'autre côté sans le recouvrir.
- [ ] Dock au bord, activer le widget ou changer sa ville : le dock se décale pour lui laisser la place, et la reprend quand le widget est désactivé.
- [ ] La page « Widgets » des réglages : un onglet par écran, ordre (↑ ↓), ajout et retrait ; l'ordre se voit tout de suite dans le dock des widgets.
- [ ] « Un seul dock » coupé : un dock par widget. Les glisser : ils s'empilent de chaque côté du dock (entre deux autres aussi), ou restent libres sans se chevaucher ; le dock se pousse pour eux.
- [ ] Glisser un widget jusqu'à l'autre écran : il passe sur la ligne de son dock (DPI différent compris), y reste après un redémarrage, et sa ville ou son minuteur le suivent.
- [ ] Écran portrait avec des widgets : tailles du dock portrait, compact si l'écran est étroit.
- [ ] Il se cache avec le dock (dock caché, vidéo en plein écran).

**Bonus**
- [ ] Lecteur média, y compris un Short pendant qu'une musique est chargée.
- [ ] Aperçus au survol et miniatures du Démarrer.

**Épingler depuis la recherche**
- [ ] Le champ de recherche du Démarrer est assez grand (paysage et portrait).
- [ ] Épingler puis détacher depuis un résultat : le dock et « Épinglées » suivent.
- [ ] Ouvrir l'app épinglée : un seul bouton dans le dock, avec son aperçu au survol (essayer une app classique, une app du Store, un jeu ou Steam).
- [ ] Une app déjà épinglée depuis le dock apparaît comme épinglée dans la recherche.

**Dock visible dans le Démarrer**
- [ ] Le champ de recherche a la bonne taille.
- [ ] Le dock reste visible au-dessus du Démarrer, sans cacher les boutons du bas (paysage et portrait).
- [ ] Idem en « Dock caché », puis il se recache après la fermeture.
- [ ] Après un clic dans le vide ou sur une punaise du Démarrer, le dock reste devant.
- [ ] Clic sur une app du dock depuis le Démarrer : le Démarrer se ferme et l'app vient (essayer aussi l'app qui était déjà active).
- [ ] Touche Windows pendant une vidéo en plein écran : le dock apparaît avec le Démarrer, puis disparaît.

**Touche Windows**
- [ ] Une dizaine d'appuis : seul le Démarrer de WindDock s'ouvre.
- [ ] Après `Win+L` puis déverrouillage, le premier appui aussi.
- [ ] Les raccourcis (`Win+E`, `Win+D`) marchent toujours.

**Réordonner les épinglées dans le Démarrer**
- [ ] Glisser une app épinglée : les autres s'écartent, le dock suit le même ordre (paysage et portrait, sur plusieurs lignes).
- [ ] Un simple clic ouvre toujours l'app ; un glisser ne l'ouvre pas.
- [ ] Réordonner depuis le dock puis rouvrir le Démarrer : même ordre.
- [ ] Le glisser du dock a la même animation qu'avant.

**Fonds d'écran** (Réglages > Fonds d'écran ; noter vos fonds actuels avant, par prudence)
- [ ] La page montre vos deux écrans dans chaque carte, le portrait composé pour le portrait.
- [ ] « Tous les écrans » puis un fond : chaque écran reçoit le sien, net et sans bande ni déformation.
- [ ] « Écran 2 » seul : l'écran 1 garde son fond.
- [ ] « Choisir une image… » : votre image, bien recadrée sur les deux écrans.
- [ ] « Remettre » : vos fonds d'avant reviennent (essayer des fonds différents par écran, puis un fond uni).
- [ ] Changer la résolution ou l'orientation d'un écran qui a un fond de WindDock : il est redessiné en quelques secondes.
- [ ] « Au fil du jour » : la lumière correspond à l'heure, puis change au quart d'heure suivant, avec un fondu discret (aucun clignotement, aucune saccade dans un jeu).
- [ ] « Au fil du jour » sur un écran **sans dock** : il change aussi.
- [ ] Après une heure avec ce fond : Windows > Personnalisation > Arrière-plan : les « images récentes » ne sont pas envahies de dessins de WindDock.
- [ ] Avec un diaporama ou « Windows à la une » : la page prévient ; noter ce qui revient après « Remettre ».
- [ ] Thème Caméléon : le dock prend aussitôt les couleurs du fond choisi.
- [ ] Fermer WindDock : le fond choisi reste. Le relancer : la page le montre comme choisi.

## Avec l'app installée (`npm run tauri build`)

- [ ] L'icône (exe, raccourci, réglages).
- [ ] Le `setup.exe` porte l'icône WindDock ; l'assistant montre ses images (accueil et en-tête).
- [ ] Redémarrer le PC : WindDock se lance tout seul.
- [ ] Juste après, ouvrir le Démarrer avec la touche Windows et taper : le texte va dans la recherche.
- [ ] Installation et désinstallation sur un compte Windows neuf.
- [ ] Choisir un fond dans WindDock puis désinstaller : le fond d'avant revient.

## Plus tard

- [ ] Mise à jour automatique de bout en bout (après la clé, voir `RELEASE.md`).
