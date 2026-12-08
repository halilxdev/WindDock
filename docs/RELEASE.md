# Publier une version et les mises à jour automatiques

WindDock vérifie les Releases GitHub (`latest.json` de la dernière version publiée) et **propose** la mise à jour : un bouton discret apparaît sur le dock, l'utilisateur lit les notes et clique sur « Installer et redémarrer ». Rien n'est téléchargé ni installé sans ce clic. Le module est `src-tauri/src/updates.rs` (plugin officiel `tauri-plugin-updater`).

Chaque installeur publié est **signé** ; l'app refuse un fichier dont la signature ne correspond pas à la clé publique qu'elle contient. La clé privée ne doit **jamais** entrer dans le dépôt.

## 1. Créer la paire de clés (une seule fois)

Sur ta machine, **hors du dépôt** (par exemple dans un dossier de ton profil réservé aux clés) :

```
npx tauri signer generate -w <chemin-hors-du-depot>/winddock-updater.key
```

- Choisis un mot de passe et garde-le dans ton gestionnaire de mots de passe.
- Deux fichiers sont créés : `winddock-updater.key` (**privée**, secrète) et `winddock-updater.key.pub` (publique).
- Sauvegarde la clé privée et son mot de passe : si tu les perds, les versions déjà installées ne pourront plus se mettre à jour (il faudra réinstaller à la main).
- Le `.gitignore` refuse déjà `*.key`, `*.tauri-key*`, `tauri-signing*` : ne les copie quand même pas dans le dossier du projet.

## 2. Mettre la clé publique dans l'app

Dans `src-tauri/tauri.conf.json`, remplace le texte `WINDDOCK_UPDATER_PUBKEY_PLACEHOLDER (...)` de `plugins.updater.pubkey` par **tout le contenu** de `winddock-updater.key.pub` (une seule ligne). La clé publique n'est pas un secret : elle se commite.

Tant que le texte provisoire est là, l'app ne vérifie aucune mise à jour (pas d'erreur, le réglage indique « Les mises à jour ne sont pas activées dans cette version ») et le workflow de release s'arrête avec un message clair.

## 3. Créer les secrets GitHub (une seule fois)

Dépôt GitHub → **Settings → Secrets and variables → Actions → New repository secret** :

| Secret | Valeur |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | tout le contenu du fichier `winddock-updater.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | le mot de passe choisi à l'étape 1 |

## 4. Publier une version

1. **Monter la version** (la même partout, format `X.Y.Z`) :
   - `package.json` → `"version"`
   - `src-tauri/tauri.conf.json` → `"version"` (c'est celle que l'app compare)
   - `src-tauri/Cargo.toml` → `version` (puis `cargo check` pour mettre `Cargo.lock` à jour)
2. Commiter, puis créer un **tag annoté** dont le message devient les notes de version (affichées dans l'app avant la mise à jour) :
   ```
   git tag -a v0.2.0 -m "Nouveautés de la 0.2.0 ..."
   git push origin main --tags
   ```
3. Le workflow `.github/workflows/release.yml` construit l'installeur NSIS sur `windows-latest`, le signe avec les secrets, et crée une Release GitHub **en brouillon** contenant `WindDock_X.Y.Z_x64-setup.exe`, sa signature `.sig` et `latest.json`. Il utilise `src-tauri/tauri.release.conf.json` (passé avec `--config`), qui ajoute `createUpdaterArtifacts` : un `npm run tauri build` local, sans clé, continue donc de marcher.
4. Relire le brouillon, puis cliquer sur **Publish release**. Tant qu'elle est en brouillon (ou en « pre-release »), personne ne la reçoit : l'adresse `releases/latest/download/latest.json` ne pointe que sur la dernière version publiée.

## 5. Tester une mise à jour de bout en bout

1. Publier une première version (par exemple `v0.2.0`) comme ci-dessus et installer son `setup.exe`.
2. Publier une version plus haute (`v0.2.1`).
3. Lancer la `0.2.0` installée : la vérification automatique a lieu environ une minute après le démarrage, puis toutes les 6 heures (versions release seulement, jamais avec `npm run tauri dev`). Pour ne pas attendre : Réglages → Général → « Rechercher des mises à jour ».
4. Vérifier : le bouton de mise à jour apparaît sur le dock ; son pop-up montre la version, la date et les notes ; « Installer et redémarrer » affiche la progression, l'app se ferme, **la barre native réapparaît**, l'installeur (mode passif, barre de progression seule) s'exécute, puis WindDock redémarre en `0.2.1` (Réglages → Général affiche la version).
5. Cas d'échec à essayer : hors ligne (message d'erreur traduit, rien ne change), installeur modifié ou signature fausse (refusé, l'app reste en place).

En mode dev, le bouton « Rechercher des mises à jour » fonctionne aussi (utile pour voir le pop-up), mais installer depuis le dev installe la version publiée à côté, sans remplacer le dev.

## Images de l'assistant d'installation

`src-tauri/windows/installer-sidebar.bmp` (164×314) et `installer-header.bmp` (150×57) sont dessinées par `tools/preview/installer.ts`. Pour les refaire, à la racine :

```
npx vite build --config tools/preview/vite.config.mjs
node tools/preview/shot.mjs <dossier> installer
node tools/installer/to-bmp.mjs <dossier>
```
