# Interface de Bare86 en fenêtre — cahier des charges

Projet : une interface complète, à onglets, façon TUI DOS, qui regroupe et remplace le menu actuel (`src/menu.rs`, Ctrl+Alt+M) et le lanceur (`--launcher`, `src/launcher.rs`). État : **projet**, rédigé le 2026-12-13 après discussion avec le propriétaire du projet ; à relire avant le plan par étapes.

## 1. Décisions déjà prises

- **Technique** : on étend le TUI maison (texte CP437, police intégrée, palette CGA, rendu par-dessus l'image). Pas d'egui, pas de nouvelle dépendance graphique.
- **Une seule interface**, à onglets, pas fouillie, qui absorbe le menu en jeu et le lanceur.
- **Clavier d'abord**, avec raccourcis. La souris n'est pas nécessaire (peut venir plus tard : SDL fournit les événements).
- **Fenêtre seulement** (`--window`). Pas d'interface dans le terminal (`--term`).
- **Public** : averti, qui a lu le wiki. Pas de souci d'accueil pour les débutants ; l'aide intégrée reste brève (une ligne par option), le détail va au wiki.
- **Appliquer au démarrage** : une option qui ne s'applique qu'au démarrage de la machine s'applique en **relançant**.

## 2. Objectifs

1. Piloter depuis la fenêtre ce que la ligne de commande permet (53 options), regroupé par thème.
2. Dire pour chaque réglage s'il agit **tout de suite** ou **au prochain lancement**.
3. Lire et écrire le `bare86.conf` du jeu (le lanceur le fait déjà : `config::Document`), sans casser ses commentaires ni son ordre.
4. Servir de point d'entrée : lancer un jeu, changer de support, régler, enregistrer.
5. Rester utilisable pendant que le programme DOS tourne (la machine continue, sans clavier invité).

Hors objectifs : débogueur graphique, éditeur de fichiers, souris, thèmes de couleurs réglables, interface dans le terminal.

## 3. Principe de relance

Le lanceur actuel lance déjà chaque jeu dans un **processus enfant** (`run_from_launcher`, `src/main.rs:196`). Pour « Appliquer et relancer » depuis la fenêtre, deux voies :

- **Re-exécution du processus** (`exec` sur `bare86` avec les arguments recomposés) : la fenêtre se ferme et se rouvre ; l'état du programme invité est perdu, comme à un redémarrage de PC. C'est la voie simple, à retenir.
- Pas de réinitialisation à chaud de la machine KVM : trop risqué pour un gain faible.

L'interface devra donc savoir **recomposer une ligne de commande** à partir de l'état des réglages (l'inverse de `config.rs`), et le dire avant d'agir (« relance nécessaire : sauvegarder ? »).

## 4. Onglets et contenu

Chaque ligne indique le mode : **C** = à chaud, **R** = au prochain lancement (relance). État actuel entre parenthèses.

| onglet | contenu | mode |
|:--|:--|:--|
| **Jeux** (lanceur) | liste des profils d'un dossier, lancer, créer, éditer, supprimer ; recherche | R |
| **Supports** | disquettes A: et B: (jeu de plusieurs, suivante), CD (changer, éjecter), disque dur `--hda`, dossier monté `--mount`, démarrage d'un vrai DOS `--boot` | C pour disquettes et CD (existe), R pour le reste |
| **Machine** | vitesse `--mips` (C, existe), mémoire `--mem`, EMS `--ems`, DPMI `--dpmi`, JIT `--jit/--no-jit`, `--no-pit-yield`, priorité temps réel, profil du programme `--no-profile`, variables DOS `--set` | C pour la vitesse, R pour le reste |
| **Son** | carte `--sb`, GUS `--gus`, `--gus-base`, `--also-sb`, FM `--opl`, MIDI `--midi`, `--midi-bank`, enregistrement `--midi-out`, `--wav` | R (enregistrements : au lancement) |
| **Vidéo** | plein écran (C, existe), VESA `--vbe1/--vbe3`, `--truecolor`, `--ddraw`, `--no-glsl`, police `--font` | R sauf plein écran |
| **Entrées** | touche du menu `--menu-key`, raccourcis (liste), clavier scripté `--keys`, relâcher la souris | R pour `--menu-key` |
| **Réseau** | `--net`, redirections `--net-fwd` | R |
| **Capture** | capture (C, existe), `--shot`, `--shot-every`, `--video`, `--screen`, `--stats` | C pour la capture, R pour le reste |
| **Diagnostic** | `--trace-int`, `--trace-io`, `--debug`, `--limit`, `--no-interp` | R |
| **Aide** | raccourcis, légende C/R, version, lien vers le wiki | — |

À arbitrer : fusionner Entrées dans Machine, et Diagnostic dans un onglet « Avancé » masqué par défaut.

## 5. Interaction

- **Ouverture** : Ctrl+Alt+M (lettre réglable, comme aujourd'hui). Retour avec Échap. Dans l'onglet Jeux sans programme lancé, l'interface s'ouvre d'emblée (`--launcher`).
- **Navigation** : onglets par ←→ ou Ctrl+PgUp/PgDn et par lettre d'accès ; champs par ↑↓ ; Entrée modifie ; Espace coche ; Échap ferme.
- **Champs** : case à cocher, choix dans une liste fermée, nombre (avec bornes), texte, chemin (explorateur de fichiers du menu actuel, filtré par type).
- **Marque d'état** : une option modifiée mais pas encore appliquée est marquée ; le pied de page dit « R : relance nécessaire ».
- **Actions globales** : « Appliquer » (C déjà fait, R relance), « Enregistrer dans bare86.conf », « Rétablir », « Quitter Bare86 ».
- **Aide d'une ligne** par option (texte repris de `--help`), en pied de page.
- **Taille** : la grille actuelle (64×20) est trop petite pour un arbre + page ; prévoir 80×25 au moins, agrandie par facteur entier comme aujourd'hui, avec repli propre dans une petite fenêtre.

## 6. Contraintes techniques

- **Séparation** : logique indépendante de SDL et testée (comme `menu.rs`, `launcher::Ui`) ; seul l'affichage dépend de `sdl.rs`.
- **Source unique des options** : une table (nom, type, valeurs, mode C/R, aide, onglet) sert à la fois à l'interface, à la validation, à la génération de `--help`, et du wiki. Évite les trois listes divergentes.
- **Pas de régression** : le menu en jeu actuel (disquette, CD, vitesse, plein écran, capture) doit rester utilisable à l'identique pendant la transition.
- **Tests** : tests de la logique (navigation, édition d'un champ, recomposition de ligne de commande, aller-retour `bare86.conf`) ; vérification en fenêtre par captures.
- **Performance** : ouvrir l'interface ne doit pas ralentir l'invité ; elle se redessine seulement quand elle change.

## 7. Documentation liée

- README court (installation, premier lancement, liens) ; wiki GitHub détaillé (une page par onglet, tableau des options, recettes, dépannage, aide d'entrée).
- Les textes d'aide intégrés et ceux du wiki viennent de la même table d'options (§6).

## 8. Questions ouvertes

1. Onglets Entrées et Diagnostic : séparés, fusionnés, ou masqués ?
2. Le lanceur doit-il lister aussi les programmes sans profil (créer à la volée) ?
3. Enregistrer dans quel `bare86.conf` quand on est lancé sans profil : celui du dossier courant, ou `~/.config/bare86/bare86.conf` ?
4. Conserver Ctrl+Alt+D, +/− et les autres raccourcis directs en plus de l'interface ? (proposé : oui)
5. Faut-il confirmer avant une relance qui perd l'état du programme invité ? (proposé : oui)
