**🇬🇧 [Read in English](README.md)**

# WindDock

Un remplaçant de la barre des tâches de Windows 11 : un dock en verre façon Apple, **un dock par écran**, pensé pour les configurations à plusieurs écrans d'orientations différentes (un paysage, un portrait), que Windows gère mal.

> **Statut : en développement.** Aucune version n'est encore publiée. Les premières versions arriveront dans les [Releases GitHub](https://github.com/halilxdev/WindDock/releases).

![WindDock sur un écran paysage et un écran portrait, chacun avec son dock](docs/images/hero.png)

*Un dock par écran, adapté à chaque écran. Les images montrent la vraie interface de WindDock avec des applis de démonstration et un fond d'écran dessiné (voir `tools/preview/`).*

## Vivant sous la souris

![La souris balaie le dock : les icônes gonflent à son passage et le verre accroche la lumière](docs/images/wave.png)

## Treize thèmes, ou le vôtre

![Le dock dans ses treize thèmes fournis : Graphite, Limpide, Invisible, Caméléon, Horizon, Cristal, Minuit, Aurore, Braise, Néon, Holographique, Brut et Phosphore](docs/images/themes.png)

Du graphite calme à l'aplat jaune « brut » ou à l'écran cathodique ambré. **Caméléon** prend les couleurs du fond d'écran de chaque écran, **Horizon** suit l'heure de la journée. On choisit en regardant, dans les réglages ou d'un clic droit sur le dock. Ou on part de l'un d'eux pour faire le sien dans le créateur de thèmes, puis on l'exporte pour le partager.

## Des widgets à côté du dock

![À côté du dock : météo, processeur et mémoire, anneaux de batterie des appareils et minuteur de concentration, dans trois thèmes](docs/images/widgets.png)

Un petit dock à côté du dock, dans le même verre : la météo et ses prévisions, le processeur et la mémoire, la charge de vos appareils, et un minuteur de concentration. Chacun s'active dans les réglages (écran principal pour l'instant).

## Un écran Démarrer qui montre vos fenêtres

![L'écran Démarrer : recherche, fenêtres ouvertes en images, apps épinglées et les plus utilisées, actions d'alimentation](docs/images/start.png)

## Fonctionnalités

- **Un dock par écran** : chaque écran a le sien, adapté à son orientation (paysage ou portrait) et à son échelle DPI. Branchement et débranchement d'écran à chaud.
- **Verre dépoli « graphite profond »** : dock flottant sur le flou de Windows, avec son grain, ses coins arrondis et son ombre douce, calme au repos et vivant sous la souris (les icônes gonflent au passage, la lumière suit le pointeur, animations « ressort » ; tout est désactivé si Windows demande moins d'animations).
- **Fenêtres ouvertes** regroupées par application, sur le dock de leur écran ou sur tous ; clic pour mettre au premier plan ou réduire, aperçu au survol (ou le nom d'une appli fermée). Une appli qui réclame votre attention s'allume en orange.
- **Apps épinglées**, identiques sur tous les docks : épingler / détacher au clic droit, réordonner par glisser-déposer. Maj+clic ou clic du milieu ouvre une nouvelle fenêtre.
- **Écran Démarrer** (touche Windows ou bouton Démarrer) : recherche au clavier des applis et des pages des Paramètres Windows, fenêtres ouvertes en images (avec leur nombre d'onglets, fermeture en un clic), apps épinglées et les plus utilisées, actions d'alimentation.
- **Lecteur média** dans le dock (titre, pochette, lecture / pause, précédent / suivant) ; les couleurs de la pochette éclairent le verre pendant la lecture (désactivable par écran).
- **Volume, Bluetooth et Wi-Fi** : pop-ups rapides, molette sur le haut-parleur, icônes vivantes, batterie des appareils Bluetooth connectés, et de votre portable.
- **Calendrier** (et centre de notifications) d'un clic sur l'horloge ; **Gestionnaire des tâches** d'un clic droit sur le dock.
- **Dock caché** (par écran) : il n'apparaît que lorsque la souris touche le bas de l'écran. Le dock s'efface aussi devant une application en plein écran (vidéo, jeu).
- **Dock déplaçable** horizontalement, aimanté au centre, position mémorisée par écran.
- **Widgets** collés au dock : météo avec les prévisions sur six jours au clic (données Open-Meteo, seule la ville choisie est envoyée), processeur et mémoire, anneaux de batterie, minuteur de concentration ; compacts sur les petits écrans.
- **Réglages et thèmes** : galerie avec treize thèmes fournis, créateur de thèmes, import / export, choix par écran (dock actif, éléments affichés et leur ordre) avec un aperçu de chaque écran, rechargement à chaud de la configuration.
- **Visite de bienvenue** au premier lancement : vos écrans, votre thème, les quelques gestes à connaître, et le lancement avec Windows ou non.
- **Remplacement de la barre native** : WindDock masque la barre des tâches de Windows (option désactivable), avec un raccourci d'urgence **`Ctrl+Alt+Shift+F12`** qui la restaure et quitte l'app.
- **Signaler un bug** depuis les réglages : un ticket GitHub pré-rempli que vous relisez avant de l'ouvrir dans le navigateur.
- **Fonds d'écran** : un fond fourni ou votre image, dessiné à la taille exacte de chaque écran (paysage comme portrait), un seul écran ou tous, et vos fonds d'avant remis d'un clic. L'un d'eux suit l'heure : le soleil se lève et se couche sur votre bureau.
- Interface en **français et en anglais** (langue de Windows par défaut).

## Installation

Pas encore d'installeur : il arrivera dans les [Releases GitHub](https://github.com/halilxdev/WindDock/releases) (un seul `.exe`, installation par utilisateur, sans droits administrateur). En attendant, on peut compiler depuis les sources (voir plus bas).

## Sécurité

- **Pas de droits administrateur**, aucune injection dans `explorer.exe`, aucune écriture dans `HKLM`.
- Le registre n'est modifié que dans la partie de l'utilisateur (`HKCU`), pour des réglages documentés et annulables (voir `docs/DECISIONS.md`).
- La barre native est **toujours restaurée** : à la fermeture de l'app, en cas de plantage, et avec le raccourci d'urgence **`Ctrl+Alt+Shift+F12`**.
- Rien n'est envoyé sans votre action : la météo n'interroge Open-Meteo qu'une fois une ville choisie, et un rapport de bug ne part que si vous l'ouvrez vous-même sur GitHub.

## Compiler depuis les sources

Prérequis : Windows 11, Visual Studio Build Tools 2022 (charge de travail « Développement Desktop en C++ »), Rust (`stable-msvc`), Node.js LTS, Git.

```
npm install
npm run tauri dev     # lancer en développement
npm run tauri build   # build release + installeur NSIS
```

Stack : Tauri 2 (backend Rust) et React + TypeScript + Vite. Architecture : `docs/ARCHITECTURE.md`.

## Licence

[MIT](LICENSE) © 2026 halilxdev
