# Tests manuels du mainteneur

Liste à cocher avant la v1.0. Un test coché ici se reporte dans `TASKS.md`.

## Avec `npm run tauri dev`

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

**Widgets**
- [ ] Glisser le widget : il s'aimante aux côtés du dock sans jamais se poser dessus.
- [ ] La page « Widgets » des réglages.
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

## Avec l'app installée (`npm run tauri build`)

- [ ] L'icône (exe, raccourci, réglages).
- [ ] Redémarrer le PC : WindDock se lance tout seul.
- [ ] Juste après, ouvrir le Démarrer avec la touche Windows et taper : le texte va dans la recherche.
- [ ] Installation et désinstallation sur un compte Windows neuf.

## Plus tard

- [ ] Mise à jour automatique de bout en bout (après la clé, voir `RELEASE.md`).
