# Reprise : coredump (CD 27), synchro d'affichage de MIDAS et CPU — 2026-12-03

Contexte : démo COREDUMP.EXE (WIR97, CD PC Team 27), profil `--mips 200 --gus`. Référence vidéo : https://www.youtube.com/watch?v=vu-3FW-3Hw0
Objectifs décidés avec l'utilisateur : (1) comprendre et corriger l'échec intermittent de la synchro d'affichage ;
(2) réduire le CPU (35–40 % d'un cœur) SANS dégrader (1).

## Symptôme (confirmé par l'utilisateur)
- Message de la démo (lecteur MIDAS) : « Warning! Unable to synchronize to display refresh! This can lead to problems in music output and flickering… Press Esc to quit or any other key to continue » (la chaîne est à l'offset 229401 de COREDUMP.EXE). Entrée lance quand même la démo.
- Quand il apparaît : tempo de la musique et effets ralentis, durées de scène différentes d'une passe à l'autre (fondu de fin de scène vers 1:27 trop lent par rapport à la référence ; scène des astéroïdes figée 15–35 s selon la passe).
- **Chez l'utilisateur** (bureau 4K, 60 Hz, KDE/Wayland) : en fenêtre le démarrage réussit TOUJOURS ; en plein écran (`--fullscreen`) l'échec est QUASI SYSTÉMATIQUE.
- **Chez Claude** (même machine, sessions sans le même bureau en vue) : plein écran 0/24 échecs au seuil de 2 ms ; fenêtre 0/12 ; donc le plein écran de l'utilisateur ne se reproduit pas avec mon protocole (stdin `/dev/null`, `timeout 12`). Différences possibles à explorer : lancement depuis un terminal (stdin réel), focus, transition plein écran en cours de démarrage (`set_fullscreen(true)` avant la boucle, src/sdl.rs ~l.342), charge du compositeur en 4K.

## Mesure
Signature de l'échec : la minuterie PIT (IRQ 0) reste à la période par défaut 54,9 ms (18,2 Hz) toute la démo ; en cas de succès elle suit le retour vertical (7–13 ms, variable).
- `git apply docs/handoff/irq-debug.patch` (temporaire, ne pas commiter) ajoute `BARE86_IRQ_DEBUG=1` : une ligne `[irq] pit irq0 N/s | irq0 period …` toutes les 5 s.
- `docs/handoff/sync-rate.sh DOSSIER_COREDUMP 12 --fullscreen` donne le taux d'échec (1 démarrage = 12 s).
- Le dossier de la démo : extraite de l'image du CD 27 (`WIR97/DEMO/COREDUMP`) ; chemin d'extraction temporaire sous `/tmp/directory-octopus-nicolasb/…` (peut disparaître), sinon `scan-cd27` sur le disque externe (Seagate, `ExtData/CD PC Team`).

## Ce qui a été établi (mesures)
- Rendu SDL : GPU (renderer `opengl`), coût CPU de soumission 0,16 ms/image en 4K contre 0,11 ms en fenêtre, 62 images/s dans les deux cas : PAS la cause.
- Son : 48 000 échantillons/s, 0 sous-alimentation en plein écran sur 190 s : PAS la cause.
- CPU : tout est dans le thread `vcpu` (34–41 % du début à la fin). 93 % des sorties KVM sont des lectures de 3DAh (~24 000/s ; ~245 par image). `vga_yields` ≈ 90/s. Cause : `vga_poll` (src/machine.rs, ~l.2300) n'endort le vCPU qu'après `PIT_POLL_AFTER` = 2 ms de lectures rapprochées, puis jusqu'à `vga.until_vblank() − VBLANK_MARGIN` ; la démo brûle donc ~2 ms par image.
- **Essai raté** : seuil de 0,5 ms pour 3DAh (commit 8a11922, annulé par 62c1a19) : CPU 28 % → 18 %, MAIS échecs de synchro 1/48 → 8/48 (12 essais × 4 séries). La mesure du retour par MIDAS est donc sensible à la veille pendant la boucle de lecture de 3DAh. Non-régression CD 27 (29 éléments, statuts et écrans noirs) et 191 tests : sans signal sur ce défaut.
- Profil par IP (`BARE86_PROFILE_IP=1`) : trompeur (échantillonne aux sorties) ; boucle d'attente à 0x17C6B2 (`in al,dx / test al,8 / je`, attente du pic de synchro) ; port 70h/71h ≈ 1 000 accès/s (RTC) ; 3DAh dominant.

## Pistes (hypothèses, non vérifiées)
1. MIDAS (de mémoire, à vérifier dans le désassemblage) mesure plusieurs périodes de retour entre deux fronts de 3DAh avec le compteur 0 du PIT et rejette si l'écart dépasse un seuil. Bare86 a déjà `timer_now`/`EDGE` (src/vga.rs ~l.205–225) qui « fige » la date du minuteur pour les lectures qui suivent de peu le front (démo MISG). Chercher pourquoi cela ne suffit pas pour COREDUMP : veille (`std::thread::sleep`) qui retarde la lecture du front de plus de `EDGE_PEG_WINDOW` (100 µs) ; jitter de réveil ; IRQ RTC/PIT injectée entre le front et la lecture du compteur.
2. Plein écran : un démarrage plus lent/instable (changement de mode du compositeur 4K) pendant la fenêtre de mesure de MIDAS ; vérifier si la mesure se fait pendant le chargement et si le vCPU y est retardé (temps de réveil de `wait_until`/`heartbeat`).
3. Pour le CPU : au lieu de raccourcir le seuil, ne pas dormir tant que le programme MESURE (lectures du PIT entre deux fronts de 3DAh), ou dormir jusqu'au pic de synchro (`until_vsync`, plus loin que le début du blanc) plutôt que jusqu'au début du blanc ; ou coalescer les lectures (réponse sans sortie de VM ?).
4. Effets de bord à vérifier après tout correctif : MISG (refuse un écart), Second Reality (scrolling de fin), Keen/Wolfenstein (commentaire de `vga_poll`), les 29 éléments du CD 27 et `cargo test --release` (191 tests ; une fois bloqué 8 min dans un thread `tests::keyboard…`, non reproduit).

## Aussi ouvert (hors périmètre ci-dessus)
- Gel de la scène des astéroïdes (vaisseau parti, astéroïdes immobiles) : durée variable selon la passe, probablement lié à la même synchro ; à revérifier une fois la synchro fiable.
- Battement 70 Hz (VBL émulé) / 60 Hz (écran) : saccade possible à l'affichage, Bare86 présente sans synchro avec l'écran ; pistes : écran 70/140 Hz ou à fréquence variable, fondu d'images.

## Règles de travail de l'utilisateur
Commits : en anglais, UNE ligne, sans attribution (ni Co-Authored-By). Pas de commit sans demande. Non-régression : `cargo test --release` puis rejouer le CD 27 (`tools/survey.py --items …/scan-cd27/items-cd27.txt`, ancien binaire contre nouveau).
