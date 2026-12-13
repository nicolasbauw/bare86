# Interface de Bare86 en fenêtre — plan par étapes

Suite de `docs/INTERFACE-CAHIER-DES-CHARGES.md` (décisions : TUI maison étendu, onglets, clavier d'abord, fenêtre seulement, public averti, « appliquer et relancer »). État : **projet**, rédigé le 2026-12-13.

## 0. Principes de conduite

- **Chaque étape est livrable seule** : le menu actuel (Ctrl+Alt+M) et `--launcher` restent en service jusqu'à la parité (étape 6) ; aucune étape ne casse l'existant.
- **Logique sans SDL, testée** ; l'affichage reste mince dans `sdl.rs` (comme `menu.rs` et `launcher::Ui`). Rendu vérifiable sans fenêtre : `menu::rasterize` produit les pixels, donc des captures PNG de l'interface dans les tests.
- **Une table unique des options** (étape 1) avant toute interface : elle évite les trois listes qui divergent (`--help`, interface, wiki).
- Commits en anglais, une ligne, sans attribution ; `cargo test --release` vert à chaque étape.

## 1. Points du cahier à trancher d'abord (réponses proposées)

| question (§8) | proposition | à confirmer |
|:--|:--|:--|
| Entrées et Diagnostic | **Entrées** séparé ; **Diagnostic** sous un onglet « Avancé » (affiché en dernier) | oui/non |
| Lanceur : programmes sans profil | oui : un programme choisi à la volée se lance sans créer de profil ; « Créer un profil » proposé ensuite | oui/non |
| Où enregistrer sans profil | le `bare86.conf` du dossier du programme (comme le lanceur) ; à défaut, `~/.config/bare86/bare86.conf` après confirmation | oui/non |
| Raccourcis directs conservés | oui (Ctrl+Alt+D, +/−, F, S, G) | oui/non |
| Confirmation avant relance | oui, avec le rappel « l'état du programme invité sera perdu » | oui/non |

## 2. Étapes

### Étape 1 — Table des options (`src/options.rs`) · ~1 séance — **FAIT (2026-12-13)**
- Une entrée par option : nom, type (case, choix, nombre borné, hexadécimal, texte, chemin, liste), valeurs permises, défaut, onglet, mode **C** (à chaud) ou **R** (relance), aide d'une ligne (anglais, reprise de `--help`).
- **Test de cohérence** : toute option du texte d'aide de `main.rs` est dans la table, et inversement (sauf `--bench`, `--throttle`, `--remap`) ; chaque option de la table est acceptée par l'analyseur d'arguments.
- Pas encore de changement de comportement. Livrable : le module et son test.

### Étape 2 — Réglages effectifs (`src/settings.rs`) · ~1 séance — **FAIT (2026-12-13)**
- `Settings` : valeur de chaque option avec sa **source** (défaut, profil du programme, `bare86.conf`, ligne de commande) et un drapeau « modifié dans l'interface ».
- Construit à partir de ce que `main` sait déjà (`config::load`, `profiles`, arguments). Point délicat : un profil reconnu à l'empreinte s'applique **avant** le `.conf` et la ligne de commande ; l'interface doit montrer la valeur réellement en vigueur et son origine.
- Sorties : (a) les **arguments de relance** (`Vec<String>`), (b) l'édition du `bare86.conf` via `config::Document` (qui conserve commentaires et ordre ; seules les options modifiées sont écrites).
- Tests : aller-retour `.conf`, ordre de priorité, génération d'arguments, valeurs avec espaces.

### Étape 3 — Boîte à outils texte étendue (`src/tui.rs`) · ~1–2 séances — **FAIT (2026-12-13)**
- Sortir de `menu.rs` les briques communes (`Screen`, `rasterize`, attributs, explorateur de fichiers `Browser`) ; **grille 80×25** au lieu de 64×20, agrandie par facteur entier, avec repli propre dans une petite fenêtre.
- Widgets : barre d'onglets, liste défilante, case à cocher, choix dans une liste, champ numérique borné, champ texte, champ chemin (réutilise `Browser`), ligne d'aide en pied, boîte de confirmation modale.
- Navigation : ←→ ou Ctrl+PgUp/PgDn (onglets), ↑↓ (champs), Entrée (modifier), Espace (cocher), Échap (fermer), lettre d'accès à un onglet.
- Tests de logique + **captures PNG de référence** de quelques écrans (cases, onglets, boîte).

### Étape 4 — Interface en fenêtre, premiers onglets · ~1–2 séances — **FAIT (2026-12-13)**
- Nouveau module d'interface (`src/ui.rs`) bâti sur les étapes 1 à 3, ouvert par Ctrl+Alt+M **à la place** de l'ancien menu une fois la parité atteinte (d'ici là, activé par une option cachée pour comparer).
- Onglets livrés en premier, tous à chaud, pour retrouver ce que fait le menu actuel : **Supports** (disquettes A:/B:, CD, éjection), **Machine** (vitesse), **Vidéo** (plein écran), **Capture** (capture d'écran), **Aide** (raccourcis).
- Actions rendues à `sdl.rs` comme aujourd'hui (`InsertFloppy`, `InsertCd`, `Speed`…) : pas de changement du noyau.

### Étape 5 — Appliquer et relancer · ~1 séance — **FAIT (2026-12-13) ; les onglets de l'étape 7 sont déjà générés depuis la table d'options**
- Mémoriser les arguments d'origine au démarrage ; bouton **Appliquer** : si une option « R » est modifiée, confirmation, puis **re-exécution du processus** (`exec` de `bare86` avec les arguments recomposés par l'étape 2). Fermeture propre de la fenêtre et de la machine avant l'`exec`.
- Boutons **Enregistrer dans bare86.conf** (voir §1) et **Rétablir**. Marque visible sur les réglages non appliqués ; pied de page « R : relance nécessaire ».
- Cas à couvrir : `--window-auto` (la fenêtre devient explicite après relance), programme lancé par `--binfmt`, `--keys` (script : pas de relance), session sans programme (shell intégré).
- Tests : recomposition d'arguments ; essai manuel de bout en bout.

**Note pour le wiki (étape 9)** : `--gus` remplace la Sound Blaster, sauf avec `--also-sb` (trois profils seulement : `check`, `heresy`, CNT-OOC). L'onglet Sound le présente comme une seule liste « Sound card » (Sound Blaster / GUS only / GUS + Sound Blaster). Inverser le défaut de la ligne de commande demanderait un balayage de non-régression, décidé plus tard.

### Étape 6 — Parité et bascule · ~½ séance — **FAIT (2026-12-13)** : l'interface est le défaut (`BARE86_UI` supprimée), `Menu` retiré de `menu.rs` (il reste `State`, `Action`, l'explorateur et `Screen` pour le lanceur, jusqu'à l'étape 8) ; pilotage par script `--ui-script` (`src/uidrive.rs`)
- Vérifier qu'aucune fonction de `menu.rs` ne manque ; ancien menu retiré (le module reste le temps de sortir `Browser` et `Screen` si ce n'est pas déjà fait). Les raccourcis directs restent.

### Étape 7 — Onglets complets · ~2 séances
- **Machine** (mémoire, EMS, DPMI, JIT, `--no-pit-yield`, priorité, profil, variables DOS), **Son** (SB, GUS et base, OPL, MIDI, banque, enregistrements), **Vidéo** (VESA 1/3, truecolor, `--ddraw`, GLSL, police), **Entrées**, **Réseau**, **Capture** (série, vidéo, WAV), **Avancé** (traces, débogueur, limite).
- Écran récapitulatif des options **modifiées par rapport au défaut**, avec leur origine.
- Chaque onglet livré avec ses tests de logique et une capture de référence.

### Étape 8 — Onglet Launch (fusion du lanceur) · ~1–2 séances — **FAIT (2026-12-13)** : onglet Launch (`src/library.rs`) ; jeux (dossiers avec `bare86.conf`), démos `.zip` (décompressées une fois dans `~/.cache/bare86/archives`, programme choisi d'après la base de profils) et programmes seuls ; E/N modifient ou créent un profil avec les onglets ; `--launcher` = alias (fenêtre ouverte sur Games) ; `--back-to` rouvre la liste quand le programme se termine. `bare86 --window` sans programme reste un shell (écart au plan).
- Liste des profils d'un dossier (code de `launcher.rs`), lancement par relance (au lieu du processus enfant), création et édition d'un profil avec l'éditeur de réglages de l'étape 7.
- `--launcher [DIR]` devient un alias : ouvre l'interface sur l'onglet Jeux. Sans programme ni profil, `bare86 --window` ouvre aussi l'onglet Jeux. Retrait du code de lanceur devenu inutile.

### Étape 9 — Aide et documentation · ~1–2 séances — **FAIT (2026-12-13)** : page Help (raccourcis, version, adresse du wiki), `bare86 --doc-options` (tableau Markdown des options par onglet, vérifié par un test contre `docs/wiki/Options-by-tab.md`), README ramené de 1073 à ~110 lignes, 19 pages de wiki dans `docs/wiki/` (à publier par `tools/publish-wiki.sh CLONE_DU_WIKI`) ; le texte de `--help` reste écrit à la main, gardé par le test de concordance avec la table
- Aide d'une ligne par option (déjà dans la table) ; onglet Aide : raccourcis, légende C/R, version, lien vers le wiki.
- **Générateur de documentation** : une commande (`tools/` ou option cachée) écrit, à partir de la table, le tableau des options du wiki et le texte de `--help`.
- **README court** (présentation, installation, premier lancement, liens) et **wiki GitHub** : une page par onglet, recettes, dépannage, aide d'entrée. Plan détaillé du wiki à écrire pendant les étapes 7–8.

### Étape 10 — Recette et finitions · ~1 séance — **FAIT (2026-12-13)** : recette par `--ui-script` (10 onglets en 80 et 64 colonnes, relance, enregistrement avec confirmation de création, annulation, refus d'une option sans contraire, saisie invalide), test qui interdit toute aide tronquée en grille large, `allow(dead_code)` retirés ; recette en vraie fenêtre faite par l'utilisateur (Launch, dossiers décompressés, wiki)
- Parcours manuel sous KDE (Wayland et X11) : ouverture, tous les onglets, relance, enregistrement, plein écran, petite fenêtre, manette.
- Non-régression : tests Rust, quelques démos de la collection avant/après (le menu en jeu ne doit pas changer leur comportement).

## 3. Risques et points d'attention

- **Raccourci intercepté par le bureau** : si Ctrl+Alt+M ne parvient pas toujours à la fenêtre (KDE/Wayland), prévoir une seconde touche (F-key de la fenêtre, par exemple) ou un bouton dans la barre de titre ; à vérifier à l'étape 4.
- **Perte d'état à la relance** : toujours confirmée ; pas de relance à chaud de la machine KVM.
- **Priorité des sources de réglages** (profil, `.conf`, ligne de commande) : source d'erreurs si l'interface affiche une valeur qui n'est pas celle en vigueur ; traité à l'étape 2 et testé.
- **Taille de la grille** : 80×25 dans une fenêtre réduite ; repli par défilement plutôt que par réduction de police.
- **Options à effet de bord** (`--boot`, `--net`, `--hda`, `--mount`) : afficher l'avertissement « relance nécessaire » et la ligne de commande résultante.
- **Entrée clavier** : la crate `sdl3` refuse d'injecter des événements clavier, d'où les tests de logique et les captures de rendu plutôt que des tests en fenêtre.

## 4. Ordre et jalons

1 → 2 → 3 sont indépendants de l'affichage en fenêtre (testables seuls). **Jalon A** après l'étape 4 : l'interface remplace le menu en jeu à fonctionnalité égale. **Jalon B** après l'étape 5 : réglages complets avec relance. **Jalon C** après l'étape 8 : une seule interface (fin du lanceur séparé). **Jalon D** après l'étape 9 : README court et wiki publiés.

Total indicatif : 12 à 16 séances.
