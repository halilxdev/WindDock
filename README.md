[🇬🇧 English version](README.en.md)

# WindDock

Un remplaçant de la barre des tâches de Windows 11, en verre, avec une barre par écran.

> **Statut : développement précoce.** Aucune version n'est encore publiée.

## Objectifs

- Look verre inspiré d'Apple (flou acrylique/Mica) et forte personnalisation via des thèmes.
- Une barre par écran, qui s'adapte à l'orientation (paysage ou portrait) et au DPI de chaque écran.
- Interface en français et en anglais.
- Un assistant d'installation (Install Wizard) Windows 11, simple pour le grand public : un seul `.exe` téléchargeable dans les Releases GitHub, installation en quelques clics.

## Stack technique

Tauri 2 (backend Rust) avec un frontend React + TypeScript + Vite.

## Feuille de route

Voir la liste dans [AGENTS.md](AGENTS.md). En bref : scaffold, barre en verre, multi-écran, fenêtres ouvertes, bases (bouton Démarrer, apps épinglées, horloge), remplacement de la barre native, réglages et thèmes.

## Développement

Prérequis : Windows 11, Visual Studio Build Tools 2022 (charge de travail C++ desktop), Rust (stable-msvc), Node.js LTS, Git.

```
npm install
npm run tauri dev
npm run tauri build
```

## Sécurité

WindDock n'injecte rien dans `explorer.exe`, n'exige pas de droits administrateur et ne touche pas à `HKLM`. Le registre n'est modifié que dans la partie de l'utilisateur (`HKCU`), pour des réglages documentés et annulables (par exemple l'option « lancer au démarrage de Windows »). Masquer la barre native ne sera livré qu'avec un raccourci d'urgence et une restauration automatique.

## Licence

À définir.
