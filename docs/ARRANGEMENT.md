# Prochain grand projet : le rangement intelligent des fenêtres

Fixé par le mainteneur le 2026-12-08. **Rien n'est codé** : une partie des questions plus bas attend encore ses réponses, et les étapes en cours passent d'abord.

## L'idée

Les fenêtres se placent et se dimensionnent toutes seules selon les écrans (orientation, taille). Nom retenu par le mainteneur : **« rangement intelligent »**. Ce sont des **règles et des algorithmes**, pas de l'IA : ne rien annoncer comme de l'IA (README, interface, page publique).

## Règles déjà données

- Écran **vertical** : tout ce qui est **lecture** ou **code**.
- **Jeux** : toujours sur un écran **paysage**.
- D'autres précisions à venir.

## Ce que Windows permet (à respecter dès la conception)

- Déplacer et redimensionner les fenêtres des autres applis est possible (`SetWindowPos`), sans droits particuliers ni injection (règle n° 2).
- Une fenêtre lancée **en administrateur** ne peut pas être déplacée par WindDock, qui ne l'est pas : elle reste où elle est.
- Une fenêtre en **plein écran** (la plupart des jeux) ne se touche jamais : seul un jeu en mode fenêtré peut être replacé.
- Une fenêtre maximisée doit être restaurée avant d'être déplacée ; entre deux écrans de DPI différents, on la dimensionne après son arrivée.
- WindDock connaît déjà chaque fenêtre, son appli (exécutable, AUMID) et son écran (`window_tracker.rs`).
- Le point le moins sûr : **reconnaître un jeu**. Pistes à vérifier : dossier d'installation des lanceurs, passage en plein écran, liste que l'utilisateur complète.

## Réponses du mainteneur (2026-12-08)

- **Quand ranger (1)** : **sur demande**, par un bouton du dock et un raccourci clavier. Ranger au branchement d'un écran : pas encore tranché.
- **Annuler (7)** : un bouton « remettre comme avant » après un rangement est **indispensable**.
- **Profils (10)** : **plus tard**, pas dans la première version.
- **Rôles d'écran (11)** : **non**. L'écran se choisit **catégorie par catégorie** (pas de « rôle » global par écran).
- **Questions 2, 3, 4, 5, 6, 8 et 9** : **à reprendre avec le mainteneur** (il l'a demandé, ne pas les oublier) avant de coder les règles. Les propositions ci-dessous restent des propositions.

## Questions au mainteneur

Répondre au plus court, par exemple « 2 : musique sur le vertical, 3b… ». La lettre **a** est la proposition par défaut. Les questions déjà tranchées sont marquées.

1. ~~**Quand ranger ?**~~ **Tranché : a)** sur demande (bouton du dock et raccourci clavier). Reste ouvert : aussi quand on branche ou débranche un écran ?
2. **Catégories et écran de chacune**, à corriger :

   | Catégorie | Écran proposé |
   |---|---|
   | Code (éditeur, terminal) | vertical |
   | Lecture (PDF, documents, articles) | vertical |
   | Jeux | paysage |
   | Vidéo, streaming | paysage |
   | Création (Figma, montage, 3D) | paysage |
   | Messagerie (Discord, Teams, mail) | vertical |
   | Musique | vertical |
   | Tout le reste | on ne touche pas |

3. **Le navigateur** sert à lire comme à regarder des vidéos : a) selon le titre de la page (vidéo → paysage, sinon vertical) ; b) toujours le même écran (lequel ?) ; c) jamais déplacé.
4. **Plusieurs fenêtres sur le vertical** : a) empilées en parts égales (deux, puis trois) ; b) une grande, les autres en bandeau ; c) plein écran l'une sur l'autre. **Sur le paysage** : a) côte à côte ; b) une grande (2/3) et une colonne (1/3). Combien au plus avant de ne plus ranger ?
5. **Appli inconnue** : a) laissée où elle est ; b) WindDock demande une fois sa catégorie ; c) envoyée sur l'écran principal.
6. **Vous déplacez une fenêtre à la main** : a) WindDock n'y touche plus jusqu'à sa fermeture ; b) il la replace au prochain rangement ; c) il retient ce choix pour cette appli.
7. ~~**Annuler**~~ **Tranché : a)** oui, un bouton « remettre comme avant » est indispensable.
8. **Un seul écran**, ou pas d'écran vertical : a) rien ne se passe ; b) les règles s'appliquent côte à côte sur l'écran restant.
9. **Un jeu s'ouvre sur le vertical** : a) le déplacer s'il est en fenêtre ; b) seulement prévenir ; c) ne rien faire.
10. ~~**Profils**~~ **Tranché : a)** plus tard.
11. ~~**Réglage**~~ **Tranché : b)** pas de rôle par écran ; l'écran se choisit catégorie par catégorie.
12. **Vos autres règles** « si… alors… », en vrac.
