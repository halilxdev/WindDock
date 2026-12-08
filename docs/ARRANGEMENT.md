# Prochain grand projet : le rangement automatique des fenêtres

Fixé par le mainteneur le 2026-12-08. **Rien n'est codé** : on attend ses réponses aux questions plus bas, et la fin des étapes en cours.

## L'idée

Les fenêtres se placent et se dimensionnent toutes seules selon les écrans (orientation, taille). Le mainteneur en parle comme d'un rangement « boosté à l'IA » ; en réalité ce sont des **règles et des algorithmes**. Ne rien annoncer comme de l'IA qui n'en est pas (README, interface, page publique).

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

## Questions au mainteneur

Répondre au plus court, par exemple « 1a, 2 : musique sur le vertical, 3b… ». La lettre **a** est la proposition par défaut.

1. **Quand ranger ?** a) sur demande (bouton du dock et raccourci clavier) ; b) à chaque ouverture d'une appli ; c) les deux, au choix. Et aussi quand on branche ou débranche un écran ?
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
7. **Annuler** : un bouton « remettre comme avant » après un rangement, indispensable ? a) oui ; b) non.
8. **Un seul écran**, ou pas d'écran vertical : a) rien ne se passe ; b) les règles s'appliquent côte à côte sur l'écran restant.
9. **Un jeu s'ouvre sur le vertical** : a) le déplacer s'il est en fenêtre ; b) seulement prévenir ; c) ne rien faire.
10. **Profils** (travail, jeu, soirée) : a) plus tard ; b) dès la première version.
11. **Réglage** : un « rôle » par écran dans les réglages (ex. écran 2 = lecture et code), les catégories suivant les rôles : cela vous va ?
12. **Vos autres règles** « si… alors… », en vrac.
