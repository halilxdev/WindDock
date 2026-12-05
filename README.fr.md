**🇬🇧 [Read in English](README.md)**

# WindDock

Un remplaçant de la barre des tâches de Windows 11 : un dock en verre façon Apple, **un dock par écran**, pensé pour les configurations à plusieurs écrans d'orientations différentes (un paysage, un portrait), que Windows gère mal.

> **Statut : en développement.** Aucune version n'est encore publiée. Les premières versions arriveront dans les [Releases GitHub](https://github.com/halilxdev/WindDock/releases).

## Fonctionnalités

- **Un dock par écran** : chaque écran a le sien, adapté à son orientation (paysage ou portrait) et à son échelle DPI. Branchement et débranchement d'écran à chaud.
- **Look verre « graphite profond »** : dock flottant aux coins arrondis, ombre douce, animations « ressort » (désactivées si Windows demande moins d'animations).
- **Fenêtres ouvertes** regroupées par application, sur le dock de leur écran ou sur tous ; clic pour mettre au premier plan ou réduire, aperçu au survol.
- **Apps épinglées**, identiques sur tous les docks : épingler / détacher au clic droit, réordonner par glisser-déposer.
- **Écran Démarrer** (touche Windows ou bouton Démarrer) : recherche au clavier, fenêtres ouvertes en miniatures, apps épinglées et les plus utilisées, actions d'alimentation.
- **Lecteur média** dans le dock (titre, pochette, lecture / pause, précédent / suivant).
- **Volume, Bluetooth et Wi-Fi** : pop-ups rapides, batterie des appareils Bluetooth connectés.
- **Dock caché** (par écran) : il n'apparaît que lorsque la souris touche le bas de l'écran. Le dock s'efface aussi devant une application en plein écran (vidéo, jeu).
- **Dock déplaçable** horizontalement, aimanté au centre, position mémorisée par écran.
- **Widget Météo** collé au dock (données Open-Meteo, seule la ville choisie est envoyée).
- **Réglages et thèmes** : fenêtre de réglages (langue, thème, et par écran : dock actif, éléments affichés et leur ordre), créateur de thèmes, import / export, rechargement à chaud de la configuration.
- **Remplacement de la barre native** : WindDock masque la barre des tâches de Windows (option désactivable), avec un raccourci d'urgence **`Ctrl+Alt+Shift+F12`** qui la restaure et quitte l'app.
- **Signaler un bug** depuis les réglages : un ticket GitHub pré-rempli que vous relisez avant de l'ouvrir dans le navigateur.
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
