# Fonds d'écran fournis avec WindDock

Toute image posée dans ce dossier apparaît **en tête** de la page « Fonds d'écran » des réglages, au prochain `npm run tauri dev` ou build. Rien d'autre à modifier.

## Nommer les fichiers

- `mon-fond.jpg` : l'image (formats `jpg`, `jpeg`, `png`, `webp`).
- `mon-fond.portrait.jpg` (facultatif) : une version pensée pour l'écran vertical. Sans elle, l'image est recadrée.
- Le nom sans extension sert d'identifiant (minuscules, chiffres, tirets). Une image nommée comme un dessin intégré (`dunes`, `aurora`…) le remplace.

## Tailles conseillées

- Paysage : au moins 3840 × 2160. Portrait : au moins 2160 × 3840. Une image plus petite est agrandie et perd en netteté.
- Viser moins de 2 Mo par image (JPEG qualité 90 environ) : elles sont embarquées dans l'application et pèsent sur l'installeur.
- Garder le **côté gauche** calme : les icônes du bureau y sont. Le bas est derrière le dock.

## Recadrage

L'image remplit l'écran sans être déformée. Pour choisir ce qui reste visible quand elle est recadrée, ajouter dans `../focus.json` le point à garder au centre, en parts de la largeur et de la hauteur :

```json
{ "mon-fond": [0.5, 0.35] }
```

## Noms affichés

Facultatif, dans **les deux** fichiers `src/i18n/fr.json` et `en.json`, sous `settings.wallpapers.names` :

```json
"mon-fond": "Mon fond"
```

Sans nom, la page affiche « Fond 1 », « Fond 2 »…

## Droits

Le dépôt est **public** : uniquement des images dont vous êtes l'auteur ou dont la licence permet de les redistribuer (noter la source et la licence ici). Aucune photo personnelle, de personnes ou de lieux identifiables, et pas de métadonnées (position GPS, nom de l'appareil) : les retirer avant de les ajouter.
