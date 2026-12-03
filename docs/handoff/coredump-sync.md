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

## Résultat (session Opus, 2026-12-03 soir ; non commité)
- **Mesure de MIDAS** (tmrGetScrSync, fichier 0x2093C de COREDUMP.EXE) : par essai, attend un front de vsync (bit 3 de 3DAh),
  PIT canal 0 en mode 3, compte 0 (`out 43h,36h ; out 40h,0 ; out 40h,0`), attend le front suivant, verrouille et lit
  (`out 43h,0 ; in 40h ×2`) ; deux fois. Rejet si les deux mesures diffèrent de plus de ±2 comptes (≈ ±1 µs en mode 3),
  puis il faut deux essais concordants ; 4 essais au plus.
- **Cause** : `timer_now` figeait le minuteur au front seulement 100 µs (temps réel) après la lecture du front. Une sortie
  de VM coûte ~10 µs, parfois 30–60 µs : la 3e écriture au PIT tombait parfois au-delà (vu : 105 µs → 7C10h au lieu de
  7B00h). Sur un hôte chargé (compositeur en plein écran 4K), c'est presque toujours. Reproduit : délai artificiel de
  40 µs par écriture au PIT → ancien 6/6 échecs, nouveau 0/6 (et 0/4 à 200 µs).
- **Correctif** (src/vga.rs, src/io.rs) : « chaîne » au lieu de la fenêtre : le minuteur reste à la date du front tant que
  le programme n'accède qu'au PIT (40h–43h, 61h) et à l'état VGA (au plus 16 accès au PIT, 1 ms) ; tout autre port
  (vu par `IoBus`) la rompt. Un front vu en retard au fil d'une scrutation (rien d'autre que 3DAh/PIT depuis la lecture
  précédente) est daté quand même, jusqu'à 1 ms. État par thread (`thread_local`). Test `timer_pegs_to_vsync_edge_until_other_port`.
- **CPU** : seuil de veille de 3DAh repris à 0,5 ms (8a11922) par-dessus : 38–43 % → 25–27 % d'un cœur (40 s, fenêtre).
- **Taux d'échec** (binaire final) : 1/24 fenêtre, 0/12 plein écran, 0/12 plein écran + délai 40 µs, 0/45 tracés.
  Les 2 échecs résiduels vus (1/24 chacun) sont tombés pendant un balayage du CD 27 en parallèle (forte charge) ;
  cause non capturée (pistes : pause de l'hôte > 1 ms, ou impulsion vsync de 318 µs ratée après un réveil tardif).
- Non-régression : 192 tests ; CD 27 (29 éléments, 60 s) HEAD contre correctif et contre correctif + 0,5 ms : identiques.
- Traces : `git apply docs/handoff/sync-trace.patch` (sur le correctif) + `BARE86_SYNC_DEBUG=1` : fronts (retard,
  scrutation, figé ou non) et accès au PIT (délai depuis le front).
- Essai de l'utilisateur : la synchro fonctionne. Restaient : (1) gel du vaisseau, (2) ralentissement en plein écran.

## Suite : ralentissement en plein écran (corrigé, à confirmer chez l'utilisateur)
- MIDAS arme l'IRQ 0 ~0,5 ms avant la vsync (compte 402Ch) et l'attend dans l'ISR : une IRQ en retard de plus de
  0,5 ms lui fait perdre une trame (musique et démo ralentissent). Mesure (patch temporaire `BARE86_LAT`) : 15–35 IRQ 0
  sur ~550 en retard de plus de 0,5 ms par tranche de 5 s, et des réveils de `vga_poll` en retard jusqu'à 1,1 ms.
- Cause : état C3 du Ryzen AI 9 (sortie annoncée 350 µs) pendant les sommeils de quelques ms ; `sleep` de 2–12 ms :
  p99 du retard 0,6–0,9 ms, max 1 ms. Plein écran : hôte plus au repos, d'où pire (hypothèse).
- Correctif : `timer::sleep_until` (dernières 1,5 ms dormies par tranches de 250 µs), utilisé par `wait_until` et
  `vga_poll`. Retards > 0,5 ms : 2–5 par 5 s. CPU +1 à 3 points (~27 %).

## Gel du vaisseau (expliqué)
- Boucle de la scène (code en 1706F5h–170809h) : `inc [1942ECh]` (pas d'animation, borné à la dernière clé), rendu,
  copie de 64 000 octets, attente d'un front de vsync, jusqu'à la position de musique `[197C4Ch]` ≥ 19h. Animation
  calée sur les IMAGES, pas sur le temps : sa durée dépend de la vitesse de la machine. Trouvé par instantanés mémoire
  (1942E0h : 0→700, puis 1942ECh : 230→999) et `BARE86_HWBP=1942ec BARE86_HWBP_W=1`.
- Bare86 à 200 MIPS rend ~57 images/s ; la référence, ~37 en moyenne dans la scène : le vaisseau finit avant la coupe.
- Défaut trouvé au passage : `Throttle::pace` dormait jusqu'à son échéance sans regarder la prochaine IRQ 0 ; à 40–50
  MIPS, MIDAS perdait des trames et la musique jouait 20–40 % trop lentement (coupes musicales 28 s au lieu de 20 s).
  Corrigé (sommeil borné par `next_timer_irq`, puis `service_timers`) ; 192 tests et CD 27 identiques. Non commité.
- Avec ce correctif, à 40 MIPS toute la chronologie colle à la référence (vaisseau jusqu'à la coupe, musique à l'heure).
- `--mips` compte les instructions retirées à coût égal : le code x87 et les copies vers la VRAM d'un vrai Pentium
  coûtent bien plus de cycles par instruction ; 200 « MIPS Bare86 » valent plus qu'un Pentium 200 sur du rendu 3D.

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
