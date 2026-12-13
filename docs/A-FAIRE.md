# Bare86 — points ouverts et correctifs repoussés

Liste centrale (ouverte le 2026-12-04, à la demande de l'utilisateur) de ce qui reste à faire, dispersé jusqu'ici dans
`docs/SUIVI-RECHERCHE-DEMOS.md` (« SUIVI »), `docs/JOURNAL.md` (« JOURNAL »), `docs/scope-cd.txt` (lignes `!`) et les
`todo-cdNN.txt` des dossiers `scan-cdNN/`. Une ligne par point : symptôme, piste, renvoi vers la source (chercher le
nom de la démo ou le titre de section cité). Le détail reste dans la source ; ici on ne garde que l'état.

Règles : un point repoussé s'ajoute ICI (plus dans une section du SUIVI) ; un point réglé est retiré d'ici et noté
« RÉGLÉ » dans la source. Ne traiter ces points que sur demande.

## 0. Release 1.0.0 en pause

- **Essai sur le portable Intel puis publication** (2026-12-12) : tout est prêt, l'essai attend la fin des travaux. Liste des essais et des étapes : [handoff/release-1.0-essai-intel.md](handoff/release-1.0-essai-intel.md).

## 1. Correctifs repoussés (décidés « plus tard »)

- **`--sb pro2` + WINMM de HX (chemin 8 bits)** : FUSED plante dans `winmm.dll+2161`. Piste lue dans la source, non
  testée : `WriteToSndBuffer2` (`SrcEmu/WINMM/WAVEOUT.ASM`) soustrait `reserved` deux fois. Touche toute SB Pro avec un
  programme 16 bits. → SUIVI, « CD 28 revu à la main », FUSED.
- **SD_COLF** (CD 28) : **réglée le 2026-12-11** (IRQ injectée sous IF = 0 après une rafale de l'interpréteur ; voir SUIVI « SD_COLF : IRQ injectée sous IF = 0 »).
- **Second Reality, triple faute rare** : à revérifier après le correctif de SD_COLF (même famille supposée). → SUIVI, CD 28.
- **Bridage `--mips` pondéré** (x87, écritures VRAM) : à coût égal, 200 MIPS vont trop vite en 3D (coredump réglé à 50
  en attendant). → JOURNAL, « Questions ouvertes ».

- **DINPUT du fork (HX .37, publié le 2026-12-07)** : A/B sur les 12 démos Win32 qui chargent DINPUT (`scan-nr-dinput-36/37`) : mêmes scènes, aucun recul (2026-12-07).

- **Revue du 2026-12-05 (CD 28-32)** : plafond de 48 captures = ancien scan (MISG, AU_MMMM, FSE_MEMO, RC-CORE, TACO2 refaits) et règle de boucle (survey : une boucle longue garde maintenant un plafond proportionnel à la durée d'un tour, YIE 48 → 148). NATURE réglée (menu [1], `Driver 0` = rendu logiciel, le pilote Voodoo plante : 257 scènes). Restent : **ATMOZ2** (le menu de cartes de Credex PI-mode affiche des chiffres corrompus ; touches 0, 2-6, 8, 9 → `INT 6Ch AX=0005` non géré, touche 1 → PAS « autodetection failure » ; aucun `.mse` n'est ouvert, un `open` de nom vide échoue) ; **RESNOW** (inchangé, quelle que soit la vitesse) ; **SD_COLF** (triple faute intermittente ; avec l'EASY.COM factice : écran noir ; sans : 1 scène sur 1 à 4 selon l'essai).

- **Venom 3dfx Demo** (CD 35, Direct3D via wine9x) : revu le 2026-12-05 : avec `--ddraw wine` le programme sort toujours en écrivant `Driver Name=` vide (aucun périphérique Direct3D retenu) ; `vmdisp9x.dll` est cherchée puis ignorée (normal). Il faudrait les traces de wine9x recompilé (`WINEDEBUG`). **entry038** : réglée (62 scènes avec le pack de DLL ; l'ancien scan datait d'avant).

## 2. Émulation (Bare86)

- ~~**DOS des miroirs scene.org CD 71-83**~~ (réglé le 2026-12-12) : 26/28 ; les 7 faibles instruits (SUIVI « Sept démos DOS
  des CD 71-83 ») : 5 par profil (dont `--vbe3`, nouveau), pikchsel conforme (un pixel), karva = Windows OpenGL
  (`wglUseFontOutlinesA`, à faire avec le chantier Windows).
- **Chantier Windows : à faire après DOS (décision du 2026-12-11, « on le fera »)**. Pré-balayage statique
  (`tools/dx-audit.py`, liste sur le disque externe `CD PC Team/dx-audit-sceneorg-71-83.tsv`) des miroirs scene.org
  des CD 71, 73, 82, 83 (431 éléments, jamais balayés) : sur 330 programmes Windows identifiés, **OpenGL 182 (55 %)**,
  **Direct3D 8 86 (26 %, dont 18 intros 64K ; minimum, 41 compressés illisibles)**, DirectDraw seul 50, Direct3D ≤ 7
  10, Direct3D 9 1. Ordre proposé : (1) balayer ces 431 éléments avec `--win32` pour mesurer ce qui marche déjà
  (opengl32 actuel, fork HX, wined8) ; (2) OpenGL d'abord (plus gros levier) ; (3) Direct3D 8.
- **Priorité DOS et intros 64K (décision du 2026-12-10)** : DirectX 8 et le reste du chantier Windows attendent ; on
  revoit les démos DOS, intros 64K d'abord. Revue du 2026-12-10 (`tools/intro-audit.py`, SUIVI « Revue des intros 64K ») :
  CD 21-83, toutes les intros DOS tournent hors défauts connus (MELONI réglée) ; scene.org (CD 51, 61, 76) : 9 réglées,
  ~~dallas / kmonofnl~~ (réglées le 2026-12-11, voir SUIVI « Extendeur Taboo »), ~~mabinogi~~ (réglée le 2026-12-11 : FERR#/IRQ 13
  émulés, voir SUIVI « mabinogi : erreur x87 en mode PC »), ~~un_feels en 24 bpp~~ (réglé le 2026-12-10 : défaut de l'intro, confirmé sous QEMU ; profil `--truecolor 32`, voir SUIVI « Modes 24 bits contre 32 bits ») ; contrast : archive incomplète.
- **Archives « à plat » : détection des ouvertures échouées** (2026-12-05) : outil en place (`BARE86_OPENFAIL`, champ `open_fail`, `tools/open-fails.py`). Rebalayage des 38 éléments faibles des CD 27-40 fait (`scan-openfail-27-40`) : aucun autre cas `coffee`. Restes sans suite : orthicon (données absentes de l'archive, défaut du CD confirmé), SD_COLF (`320200.drv`, `easy.com` : démo à plantage connu, rôle de `320200.drv` non vérifié), isay (`mc_rules`), WEG (`graniros.bmp`), MOTFIX (`MOTIONS.EXE`), SATURNE (seul `DOS4GW.ETX`, bénin ; 1 scène pour une autre raison). Pour les CD 41 et suivants, `open-fails.py` après chaque balayage.
- **WexT386 en mode XMS : les IRQ s'arrêtent** (barbagub, goatzill, CD 42 ; contournement : profil `--dpmi`). Examiné le 2026-12-07 : personne ne masque l'IRQ 0 (PIC intact, IRQ 0 en attente) ; les 11 premières IRQ arrivent en mode réel, la 12e en mode protégé (boucle d'attente de tic, 0008:143ACB, IF=1) ; l'extendeur la renvoie à l'INT 08h du BIOS (l'EOI part) puis revient en mode protégé avec IF=0 et y reste : sa boucle attend un compteur ([143C9D]) que seul son gestionnaire d'IRQ 0 fait avancer. Même chose sans JIT ni interpréteur et à `--mips 20/50` : pas un défaut d'émulation du processeur. Suite possible : tracer pas à pas le gestionnaire de l'extendeur (vecteur 08h en mode protégé, PIC non reprogrammé) et ce qu'il attend du BIOS (essayé : STI en tête de notre INT 08h comme le BIOS de l'IBM AT, sans effet).
- **past (CD 46) : RÉGLÉE (2026-12-07)** : lancée par le vrai DOS/4GW 1.97 (profil `cmd`), qui accepte le mappage physique de A0000h que le DOS/32A embarqué refuse (8021h) ; 172 scènes jusqu'à la fin. `past32.exe` (Win32) reste en défaut (appel [ecx+64h] avec ECX=F0000000), sans importance puisque la version DOS marche.
- **obs_haet (CD 48) : sorti du périmètre (décision de l'utilisateur, 2026-12-07)** : lecteur de modules XM avec fenêtre de réglages, pas une démo. Pour mémoire, sous HX ses contrôles ne sont pas dessinés et son bouton « Go! » attend un `WM_LBUTTONUP`.
- **milleniumfever (CD 47) : classé (décision de l'utilisateur, 2026-12-07)** : la démo est fournie incomplète sur le CD (`mfever.xm` absent) ; on garde les captures obtenues avec le module de remplacement, sans chercher l'original.
- **Fork HX .31 PUBLIÉ (2026-12-06)** : DUSER32 `UpdateWindow` (WM_PAINT pas envoyé à une fenêtre invisible : noexit affiche son lanceur) et DDDRAW `CreateSurface` (sans `DDSD_CAPS`, `DDSD_LPSURFACE` : ade-3hr, CD 54). Non-régression : 94 démos Win32 pour DUSER32 (92 équivalentes, 2 identiques à l'ancienne), 31 sur 32 pour DDDRAW (cashcow : mêmes images, durée différente). Empreintes dans `src/runtime.rs` (.31) ; mise à jour automatique vérifiée de bout en bout (runtime .30 -> .31 puis ade-3hr). Il reste : bare86 non poussé (release GitHub de Bare86 à refaire plus tard).
- **DUSER32 `UpdateWindow` (fork HX .31, publié)** : `UpdateWindow` envoyait WM_PAINT à une fenêtre invisible (bUpdate vrai dès la création) ; Windows ne le fait pas. Corrige le plantage de `noexit` (CD 49) : la fenêtre de lancement « No Exit » s'affiche (START/CANCEL). Non-régression (2026-12-06) : 94 démos Win32 qui avaient ≥ 5 scènes, 92 aussi bonnes, 2 identiques à l'ancienne DUSER32 (n_airf, kfresnel_final). Ensuite : noexit quitte aussitôt après un clic sur START (cause non trouvée) ; **obs_haet** est en fait un LECTEUR DE MODULES XM (« Den Flörpiga och Plöschiga XM-Spelaren », fenêtre « Select driver » : No sound/MMSound/DSound, MMX Mixer, Reverb, 11/22/44 kHz, bouton « Go! ») : le rectangle gris est cette fenêtre, ses contrôles ne sont pas dessinés ; l'exécutable teste `WM_LBUTTONUP` sur son bouton Go! (fonction en 0x4212A0, jamais appelée) ; HX n'envoie que WM_COMMAND (auto-clic du bouton par défaut) : un clic complet WM_LBUTTONDOWN/UP essayé, sans effet. Une démo de musique avec fenêtre de réglages : à classer comme lecteur ?
- **viping (CD 50), vu le 2026-12-07** : le rectangle gris est le menu de la démo dessiné dans sa surface DirectDraw (« Start Demo », « Nosound », « Directsound », « Windowed » : chaînes de l'exe), sans ses libellés ; aucune fenêtre « button » créée (trace DUSER32 de débogage : une fenêtre principale de taille nulle, « Hidden D3D Window » 800×600, puis `GetMessageA`). Le curseur de HX bouge ; 7 clics scriptés de haut en bas dans le rectangle : rien. Suite : retrouver dans le code les zones de clic (références à « Start Demo ») et le texte non rendu (GDI sur surface ?).
- **Win32 du CD 50 (Assembly 99, 6 démos)** : evolution RÉGLÉE (DINPUT du fork HX .37, 82 scènes ; voir « Souris sous HX »), platipus (pilote 3D `icgwlib`/`DxHw`), traumatique (écran « left blank » puis rien), viping et obs_haet (CD 48) : même rectangle gris, do_zen (Java MS), virhe (glide3x.dll Win32). Voir les lignes `!` de `docs/scope-cd.txt`.
- **Cartes son des profils** (2026-12-05) : décision = GUS seule pour les profils DOS (`--gus`, sans `--also-sb`), pas de GUS pour les exécutables Windows (HX : SB16 seule ; aucune référence à la GUS dans 1 322 PE, scan des chaînes). Vérifié par échantillon : CD 27 (29 démos, 3 configs, seul FELLOW échoue en SB seule), 102 démos DOS en GUS seule (`gusseule-dos`), 8 suspects relancés un à un : identiques dans les 3 configs. Seule exception : CNT-OOC (`--also-sb`). Le SON n'a pas été comparé ; balayage complet jugé inutile.
- **« grayscale mode » (anataus, CD 40) : pas un défaut (2026-12-07)** : le mode 7 « 320x240x8bit (Grayscale) » est le mode de secours prévu par la démo (« EMERGENCY VESA LFB MODES ») ; attributs VBE (9Bh, couleur), INT 10h AX=1A00h (VGA couleur) et 40:89 conformes ; anataus marche en mode 1 (53 scènes). orthicon : défaut du CD (voir `scope-cd.txt`).
- **korruptio, wamma « hei lopeta »** (PMODE/W, moteur usmp) : triple faute après « parts » ; exception 0Eh avec
  `--dpmi`. → SUIVI, « Rattrapage des 27 éléments ». Écarté le 2026-12-07 : l'extendeur (même faute sous le vrai DOS/4GW 1.97 et sous DOS/32A), le son (`-setup` → « No sound », GUS, SB 1/Pro/16, ESS), la vitesse (`--mips 50`), le JIT et l'interpréteur. Le débogueur ne montre pas l'état après la faute (`x` : rien) : il faudrait un point d'arrêt juste après « parts ».
- **CLEANER** (CD 29/33) : diaporama ANSI bloqué sur le logo Fire Dream. → `docs/scope-cd.txt`. Vu le 2026-12-07 : `launch.exe` (compressé) relance en boucle `fdream.com` (écran TheDraw : affiche puis rend la main ; 78 700 exécutions en 10 s) en jouant `fire.mod` sur la Sound Blaster (variable BLASTER lue, IRQ de la carte servies avec la SB16) : il attend une condition qui ne vient pas (position du module ? tic ?). Même chose avec SB 1/Pro 2, GUS + SB, sans JIT. Suite : vider la mémoire (`save`) pour désassembler la boucle du lanceur décompressé.
- Démos DOS isolées relevées pendant les balayages (HJB_NEON, ATMOZ2 `INT 6Ch AX=0005h`, SYS4KX, RESNOW, MINDCTRL
  `F000:E862`, SNS_7GFN, HYPNO2 0 capture retenue, WIPE_N64 à comparer à sa vidéo de référence) : → SUIVI, chercher le
  nom de chaque démo.
- **INT 10h AH=6Fh, INT 68h AH=43h, IRQ 2–7 par défaut / `40:8E` : rien à faire (2026-12-07)** : un appel non géré laisse les registres intacts, ce qui vaut la réponse « absent » (sonde Video7 pour 6Fh, sonde de débogueur D386 pour 68h/43h) ; seul le message `not handled` paraît. Aucun cas connu ne dépend des valeurs par défaut des IRQ 2–7 ni de 40:8E. À rouvrir seulement si une démo en dépend.
- **Avertissement MIDAS « Unable to synchronize to display refresh » : disparu (vérifié le 2026-12-07)** : seul l'ancien balayage `scan-cd27-ancien-44` le contient (COREDUMP, KMULTI, SPID) ; KMULTI démarre aujourd'hui sans lui.
- **Shell intégré : CHOICE fait (2026-12-07)** : `/C`, `/N`, `/T:c,nn` (délai, aussi avec les attentes `{wait:}` des scripts), ERRORLEVEL ; captures périodiques prises aussi pendant un `.BAT` : **batchtro** (CD 51, intro en ECHO) tourne jusqu'aux crédits (49 captures distinctes). XCOPY : utilisé par aucun `.BAT` des CD, abandonné ; redirections déjà retirées des lignes de commande. Reste cosmétique : `DIR`/`COPY` affichent les noms OEM (≥ 80h) en UTF-8 avec remplacement.
- **Noms accentués : fait (2026-12-07)** : un nom hôte en UTF-8 (« bär13.raw », extrait par un outil récent ou converti faute de pouvoir écrire l'octet brut sur le disque externe) est vu par DOS en CP437 ; un programme Windows qui le demande en CP1252 (E4h sous HX) le trouve aussi. **bh-02 (CD 78) réglée** (« Debug Assertion Failed : str != NULL » → 35 scènes). Aucun échec d'ouverture sur un nom accentué dans les autres balayages ; non-régression : energia (CD 73), BEDAMAX (CD 71).
- **Test bloqué une fois** (2026-12-07) : `cargo test --release` resté 22 min sur un test qui lance Bare86 (processus `bare86` défunt) ; relancé deux fois, la suite passe en ≈ 1 min. Cause non cherchée. **Revu le 2026-12-10** : un second blocage, dans un test `tests::keyboard…` (nom tronqué : `keyboard_port_loop_sleeps` ou `keyboard_irq_hooked`), fil endormi en boucle ; non reproduit ensuite (30 passes du premier seul, 8 passes de toute la suite) ; troisième fois le 2026-12-10 au soir (sous-processus `bare86` de `build/…/out` bloqué), suite relancée : 191 tests passés. Quatrième fois le 2026-12-11 (`tests::keyboard…` encore, fil en `hrtimer_nanosleep`, les autres en attente de futex) ; 15 passes des deux tests seuls et 2 de la suite ensuite : rien. **2026-12-12** : troisième blocage, fil `tests::keyboard…` en `nanosleep` (la boucle de la machine tourne, le programme invité ne sort pas) ; gdb refusé (`ptrace_scope = 1`) ; non reproduit en 1 360 lancements isolés (jusqu'à 48 en parallèle) : seulement dans la suite complète. Les deux tests de clavier ont maintenant une limite de 30 s : un blocage échouera avec l'état de la machine.
- **CD 21, REALTECH (2026-12-10)** : DX Project (RT_DXPRJ) **réglée** : son menu « Setup » se pilote à la souris ; profil avec deux clics scriptés (quitter l'écran Realstone, puis START DEMO), 107 scènes jusqu'à la fin. AGEST (music disk), ANART et WOMEN (diaporamas), ASM95 (photos), PUI4 (jeu) exclus.
- **Démos dépendantes de la vitesse** (R_TV, immort, MISG, AGENTO…) : profils `--mips` en attendant le bridage pondéré.
- **Précalculs « interminables » : passe faite le 2026-12-07** : les 54 résultats DOS faibles des CD 21-83 mesurés 40 s avec `--stats` ; un seul cas de lecture du compteur 40h en boucle : **AA_PCODE (CD 26) réglée** par `--no-pit-yield` (1 → 35 scènes, profil). Piste SMARTDRV (NATURE, CD 31 : « load smartDrv … to speed up loading time a LOT ») : sans objet, les fichiers passent par le cache de Linux (chargement ≈ 10 s).
- **Son des profils GUS seule : passe faite le 2026-12-07** (`scan-son-gus`, 738 éléments, 45 s, son enregistré ; puis `scan-son-sb` en SB seule sur les 82 muettes et 10 sorties précoces). **Piège trouvé** : survey ne désactive pas les profils intégrés de Bare86 (`data/profiles.txt`), appliqués avant ses propres options ; son `--no-gus` signifie seulement « ne pas ajouter `--gus` ». Nouvelle option `--bare86-opts` (ex. `--no-profile --no-gus`). Les anciens balayages faisaient aussi, sans le noter, un second essai `--dpmi` : memories, acid_by_, nicht_f, polkatro n'ont pas `--dpmi` dans leur profil intégré et sortent aussitôt (« you need at least 34Mb » pour memories). PUHEAIKA et LABEL-SK : ne connaissent que la SB (faute de protection générale ou arrêt sans elle). **Résultat** : 30 démos ne connaissent que la Sound Blaster (muettes, ou plantées comme PUHEAIKA et LABEL-SK, en GUS seule) : profil `--no-gus` (JEST, EQUALIZE, ONC, SBM_NDIG, DD_PAIN, RT_6THSE, b_stateofmind, therune, incept…) ; 4 démos ont besoin de `--dpmi` (acid_by_, nicht, nicht_f, polkatro). **memories (CD 37)** : recul trouvé par bissection, le plafond XMS AH=08h à 32 767 Ko ajouté le 27/11 pour le jeu NFF (hors périmètre) ; rendu à 65 535 Ko comme HIMEM.SYS. Non-régression (`scan-nr-xms`, 577 démos DOS, 30 s, profils intégrés) : 36 mieux, aucun recul réel (SD_COLF : intermittente connue ; 3 muettes à 30 s ont leur musique à 45 s). 52 démos restent muettes dans les deux configurations (sans son, son tardif, ou autre cause : liste dans `scan-son-sb`).
- **Restes mineurs du JOURNAL : faits ou périmés (2026-12-07)** : polices des programmes (INT 10h AX=1100h/1110h écrites dans le plan 2, que le rendu lisait déjà ; essai : un « A » remplacé par un pavé) ; Keen 4 voit l'EMS (« Expanded 64 Kbytes », périphérique EMMXXXX0 réglé auparavant) ; D: après éjection répond « non prêt » (erreur 15h) au lieu d'être vide. Reste : changement de CD à chaud non vu par UDVD2/SHSUCDX sous FreeDOS (même limite sous QEMU ; essayer OAKCDROM ou le MSCDEX de MS-DOS).

- **kmonofnl sous HDPMI** (2026-12-11) : tas de l'intro corrompu sous `--dpmi` (demande de 1Eh octets), pas sous CWSDPMI ; profil avec cwsdpmi.exe à côté. Écart HDPMI/CWSDPMI à comprendre (valeur en +12h d'une structure locale), peut toucher d'autres programmes lancés avec `--dpmi`. → SUIVI « Extendeur Taboo ».
- **Intermittents préexistants vus le 2026-12-11** : wanda5 **réglé** (IRQ prise pendant un passage au mode protégé inachevé, `Pc::cs_in_transition`) ; weasel = division par zéro de la démo elle-même (compteur de temps qui vaut 960 au moment d'une image) ; **SD_COLF réglée** (IRQ injectée sous IF = 0 après une rafale) ; Second Reality à revérifier. → SUIVI « Plantages intermittents ».
- **Rendu Glide synchrone** (2026-12-11) : chaque `out 0E2h` (vidage du tampon de commandes) rend par l'hôte en 1 à 1,5 ms
  sans faire avancer l'horloge : IRQ 0 retardées d'autant (shortcut, takeover98 : 20 % au-delà de 0,5 ms). Piste : rendu sur un
  fil à part, ou servir les minuteries pendant le rendu. Basse priorité (retard sans perte). → SUIVI « Démos à IRQ 0 en retard ».
- **jest en Sound Blaster** (2026-12-11) : par rapport au module nominal (`JEST /s` écrit JEST.MOD ; `openmpt123 --render`), la vidéo sur vrai PC (GUS) est à -5 cents, notre GUS à -7, **notre SB à -69 cents, QEMU (SB16, TCG `-icount shift=3`) à -51**. Notre SB consomme bien 22 720 trames/s (constante 234 en stéréo SB Pro, conforme). La démo calcule `TC = 256 - (1 000 000 / débit) >> stéréo` mais son mixage ne suit pas ce débit-là : la hauteur dépend de l'émulateur, donc d'une mesure faite à l'exécution (~59 lectures/s du compteur DMA, ~775 du PIT, horloge RTC IRQ 8). Piste : désassembler la mesure (Ghidra, `/opt/ghidra`) dans le code décompressé (WWPACK ; vidage par `BARE86_DUMP=0:A0000` à `--limit`, mais les copies trouvées à 13E99h/2E279h sont des restes en zone de données : vider au moment de l'écriture de la constante). Sans urgence : profil en GUS. → SUIVI « Comparaison avec des vidéos sur vrai PC ».
- **Comparaisons vidéo, suite** (2026-12-11) : 11 démos 1994-1999 faites (graphisme conforme, timing après correctif à ±0,7 % sauf jest SB) ; d'autres années ou listes au besoin ; `tools/compare.py` ne compare pas le son (tempo et hauteur : `tools/music-drift.py`, `tools/music-pitch.py`, numpy requis).

- **Eyesight (Pulse, DOS32 3.3) : page fault avec le VESA 2.0 LFB (2026-12-13)** : après `INT 10h AX=4F02 BX=4101` (mode 101h) et la lecture de `i_site.dat`, DOS32 s'arrête sur « 14: Page fault ». Indépendant de la mémoire (`--mem 16/128`, `--ems 0`), de l'interpréteur et du JIT. Marche avec `--vbe1` (profil retenu) et avec `--dpmi`. Cause non trouvée : adresse fautive inconnue (le débogueur post-mortem ne rend pas CR2) ; hypothèse : le chargeur DOS32 ne mappe pas le LFB (0xE0000000) dans ses tables de pages. À reprendre : journaliser CR2/EIP du #PF invité, voir si d'autres programmes DOS32 + VBE 2 sont touchés.

## 3. Programmes Windows (HX, wine9x, opengl32)

- **Direct3D** : lbt (2e périphérique D3D sur le même DirectDraw, refusé par Wine) ; neveragain trop rapide (Flip sans
  `SwapBuffers` : pas de cadence) ; rzr-fn2 (triple faute intermittente) ; Direct3D 8 (`d3d8.dll`, ≈ 15–22 démos) via
  wined8 à mesurer démo par démo. → SUIVI, « Chantier Direct3D », « VBO et WM_PAINT », « Retained mode ».
- **stars** (Lobotomia, CD 64) : `dkrnl32: exception C000001D` (instruction illégale) : ne se reproduit plus (2026-12-09 :
  3 lancements de 60 s sans exception ; meilleur passage du dossier CD : 34 scènes).
- **flush** : « Simm has caused an illegal exception » vers 86 s. → SUIVI, « Chantier Direct3D » (non-régression).
- **DINPUT8 / DirectSoundCreate8** : faits (HX .32) ; pirtual (pirtuaalitodellisuus, CD 73) réglée (`--ddraw wine`, 62 scènes).
- **Sorties muettes / plantages non élucidés** (relu le 2026-12-10 contre les lignes `!` de `docs/scope-cd.txt`) : restent
  oror-faded (écran d'accueil MFC, clic hors fenêtre), plastorama2000 (écran noir), solids (C0000005 à +E047),
  paradox2001 `604.exe` (D3DRM, erreur 87), level2 (CD 57, rouverte le 2026-12-12 : SCENE.3DS fermé sans être lu, piste CreateFileMapping dans `docs/scope-cd.txt`), lbt, adrenalin, fr-020 (quittent sans image). Réglés depuis : 3s-h3o,
  cnf-style, bh-02, rzr-mind, newgen_backthen ; scwarzbild, jx_exinf, 07-6thjune, houston n'ont plus de défaut.
- **CD 35 / CD 34** : Venom 3dfx Demo (voir plus haut), warpglid (noir). entry038 réglée ; les démos IXALANCE sont
  sans intérêt (décision du 2026-12-05). → `docs/scope-cd.txt`, SUIVI « CD 35 terminé ».
- **Win32 à une scène du CD 51 (scene.org)** : 23 démos (ai_origi, randomruk, ast-beta, china, p2501…). → SUIVI,
  « sceneorg_cd51 balayé ».
- **taz_tac2-final** (Trax 2K, intro 64k, CD 57) : réglé le 2026-12-07 (retour de `GetMessageA`, voir plus bas).
- **Sorties rapides (4 s) depuis scan-cd59-83** (examinées le 2026-12-07, pas de cause commune) : **01-mdr-07 réglée** (HX .34 : `VirtualProtect` laisse inscriptibles les en-têtes de modules, BASS.DLL compressée ; touche `n`), **MP2 réglée** (HX .35 : boîte modale détruite par sa procédure = terminée). oror-faded : écran d'accueil affiché (HX .35), attend un clic souris → voir « Souris sous HX ». Restent : lunix-leitmotiv (C0000005 dans l'atexit de la CRT), pavit-paradisio (Delphi, C0000005 avec ESP=3000h), incyber_fin (quitte juste après un `Lock` de surface, sans exception).
- **Souris sous HX** (revu le 2026-12-07) : `{mouse:…}` atteint bien les programmes HX (INT 33h, gestionnaire appelé par l'IRQ 12 ; curseur de HX déplacé ; horizontalement 2 mickeys par pixel en 800×600). **DirectInput corrigé** (fork HX, DINPUT : en mode relatif `GetDeviceState` renvoyait sans fin le dernier écart ; il renvoie le mouvement depuis l'appel précédent) : **EVOLUTIO (CD 50) réglée** (clic scripté sur « Launch the demo », profil ajouté ; HX .37 publié, 82 scènes). **oror-faded** : non réglé : les dialogues de HX sont virtuels (fenêtre cachée de taille nulle) ; ici 50×49 pixels, le clic tombe hors de toute fenêtre et DUSER32 l'ignore ; il faudrait une vraie géométrie de dialogue (unités de dialogue → pixels) et un statique sans SS_NOTIFY transparent au clic (essayé seul : sans effet). RT_WOMEN veut aussi INT 33h.
- **Repasse des défauts Win32 (2026-12-08, `scan-defauts-w-20261208`)** : HX .37 n'en règle aucun de plus ; causes lues sur les boîtes de message :
  - **DUSER32 `SendMessageA`** appelait la procédure d'un handle qui n'est pas une fenêtre (Windows échoue sans rien faire) : corrigé dans le fork (d0e4b9e, HX .38 publié) → **glon243** (CD 77) et **flt-r0x** (CD 60) réglées, cocoon_rapsody passe ce cap.
  - **MFC42 6.0** (installé par Bare86) ne se chargeait pas : `SetWindowContextHelpId` absente de DUSER32 ; ajoutée (71ebc74, HX .38). Les balayages ne le voyaient pas : `--dll-pack` déposait MFC42 4.21 à côté du programme (corrigé : 0737033). naturesuxx (CD 59) se charge maintenant, puis « Config not found! » juste après avoir lu `Scn\demo\demo.txb` (exécutable ASPack, non instruit).
  - **cocoon_rapsody** (CD 62) : configuration dans le registre (`HKCU\Software\Cocoon\Engine` : DISPLAY=display, D3D=Direct3D HAL, RESOLUTION=640x480x32, WINDOWED=0), écrite d'ordinaire par `Setup.exe` (MFC + `oledlg.dll`, inutilisable sous HX). Avec ces valeurs dans le registre de HX (fichier `HX/BIN/DOS`, section `[HKEY_CURRENT_USER\Software\Cocoon\Engine]` qui DOIT contenir `@=`, sinon `RegOpenKeyA` échoue) et `--ddraw wine` : la démo tourne. Décision (2026-12-08) : laissée en défaut connu, marche manuelle dans `docs/scope-cd.txt`.
  - scorpion (CD 52) : « Why do not try Linux version » (non instruit).
  - **Suite (journaux `hxstderr.log`, `scan-defauts-w-logs`)** : DUSER32 `SetTimer` rendait un pointeur au lieu de `nIDEvent` (incyber_fin compare à 1 : « SetTimer for FPS FAILED ») et, sans fenêtre, un identifiant que `KillTimer` ne retrouvait pas → **incyber_fin réglée** (ba92831) ; texte d'une liste déroulante = élément choisi (MFC relit la sélection par `GetWindowText`) → **epi-ra10 réglée** (d5c6c8b). cnf-style : tourne, attend Entrée à « Run In Fullscreen Mode? » (touches ajoutées à profiles.json). A/B sur 213 démos Win32 (`scan-nr-timer-old/new`) : aucun recul. HX .39 publié le 2026-12-08.
  - **Fork HX .41 (publié le 2026-12-08)** : DUSER32, un clic souris (appui puis relâchement) sur un BUTTON standard envoie BN_CLICKED au parent et coche les cases « auto » (20d1603) → **al_castone (CD 53) réglée** (clic scripté sur GO!!, profil) ; un changement de mode redimensionne les fenêtres agrandies (WM_SIZE, c199d44) → **noexit (CD 49)** passe son lanceur (clic scripté sur START) et le changement de mode, puis reste sur son logo : boucle sur `tell()` (INT 21h 4201h) après relecture de `C:\~PPD*.TMP` (exécutable compressé, imports dynamiques) : défaut connu. A/B 213 démos (`scan-nr-click-new` contre `scan-nr-queue-new`) : aucun recul ; écarts vérifiés par relances (rythme) ; **3s-money (CD 62)** : plantage intermittent (exécution en 0x2451000, ~1 fois sur 2 dans les balayages, aussi avec .40). viping : menu dessiné dans la surface DirectDraw, pas de bouton standard, non traité.
  - **Fork HX .42 (publié le 2026-12-08)** : DUSER32 `EndDialog` d'un dialogue non modal le cache (il restait affiché, `EndDialog` rendait 0) et `SetActiveWindow` juge la visibilité de la fenêtre de premier niveau de l'ancienne fenêtre active (un contrôle de dialogue était devenu « actif ») : la fenêtre de la démo reçoit enfin WM_ACTIVATEAPP → **rzr-mind (CD 53) réglée** (512x384x24 par défaut, sans profil) (1e4d8ae). **superstar (CD 53)** : charge tout, joue la musique, calcule (MMX), mais n'affiche rien et ne fait aucun échange de page ; noir aussi avec `--ddraw wine` ; le runtime de débogage n'écrit aucune trace pour elle (ptc.dll/hermes.dll) : défaut connu. **mushca (CD 57) et blocc_final (CD 53)** : la table des vecteurs est écrasée de 37h à 177h (fin de routine 32 bits `sub ebp,ebp / pop edi / rep stosb / popad / popfd / add esp,8 / jmp …` puis 320 octets à zéro) par une écriture en mode protégé près de l'adresse 0 ; avec `--set DPMILDR=2064` (sélecteur plat « expand down », comme la page 0 absente de Windows) plus de saut à 0, mais écran noir sans fenêtre créée : auteur de l'écriture non trouvé (piste : allocation qui échoue sous HX et rend NULL).
  - **Fork HX .43 (publié le 2026-12-08)** : DKRNL32, une exception rattrapée (`catch` C++, `__except`) laissait le processus verrouillé (`PF_LOCKED` posé par le répartiteur d'exceptions, jamais levé puisque le gestionnaire reprend ailleurs par `RtlUnwind`) : plus aucune commutation de fils, donc plus de minuteur WINMM ni de mixage BASS/FMOD. `RtlUnwind` lève désormais ce verrou. **Réglées** : esanssi (CD 57, puzzle construit), furious, superstar (CD 53), newgen_backthen (CD 59), jumalauta_-_your_daily_horoscope (CD 82). 20 démos de non-régression : aucune différence. kvasigen (CD 73) : sa boîte d'erreur, bloquée jusque-là, s'affiche et la démo sort (défaut connu, cause : exception C++ au départ).
  - **Fork HX .44 (publié le 2026-12-08)** : DPMILD32 réserve au moins 64 Ko de pile (dkaraoke, UPX 0.84, en demandait 512 octets et faisait déborder le chargeur ; elle charge, puis s'arrête sur une exception x87 non expliquée) ; DUSER32 `SendMessageA` et `IsWindow` vérifient que le handle est lisible (trial_error, CD 82, réglée). **Bare86** : `glFrustum` à plan proche ou lointain négatif appliqué comme les pilotes d'époque (68206db) → **intoblack (CD 71) réglée** avec un clic sur OK dans son profil. lapsuus (CD 72) exclue : démo Amiga. 20 démos de non-régression : aucune différence (epi-ra10 : bruit 3/4 scènes).
  - **OpenGL (a363c95, 2026-12-08)** : `glArrayElement` non verrouillé dans un `glBegin` passe en mode immédiat (Mesa refusait les `gl*Pointer`), et l'image n'est plus relue au milieu d'une primitive (capture noire) → **mx9kru (CD 69) s'affiche** après ≈ 150 s de chargement noir (texte GDI non tracé par HX). `wglUseFontBitmaps` fait (police 8x16) ; shapes plante ensuite (C000001D, évaluateurs NV absents). TheFa (CD 59) tourne, feuillage peut-être manquant. 20 démos de non-régression : aucune différence.
  - **Captures des démos réglées rangées (2026-12-09)** : relance aux réglages définitifs (`scan-fin-passe-2026-12-09`, 600 s, une capture toutes les 2 s), puis `cdscan --compose` des CD 37, 53, 57, 59, 60, 65, 66, 71, 77, 82, 83 (sauvegardes `results.jsonl.bak-20261209`). **mx9kru** (CD 69) : 86 scènes jusqu'à la fin de l'intro, rangée aussi ; le « error: no error » venait de l'intro elle-même (sortie console), que `survey` prenait pour une erreur de Bare86 : une ligne « error: » ne compte plus que si Bare86 sort en échec (code de sortie, champ `returncode`) ; aucune autre erreur des dossiers CD n'était dans ce cas. Profil : `idle` 240 s (chargement noir ≈ 150 s). **flt-r0x** (CD 60) : plantage intermittent (C0000005, `flt-r0x.exe+1D4B`, entre 6 et 57 s) ; meilleur passage gardé.
  - **booze_mooses (CD 65), fork HX .40 (publié le 2026-12-08)** : la boîte de réglages restait grise. Trois défauts DUSER32 : `SetWindowLong(GWL_ID)` ignoré (identifiants posés après `CreateWindowEx`), `RemovePaintMsg` copiait la file à l'envers (le WM_PAINT restait, le message suivant était perdu : le clic auto du bouton par défaut), filtre de `PeekMessage` avec `IsChild` aux arguments inversés. Corrigés (6e89d71, eaf1cd1, 76412a7, README 43-44). La boîte se ferme maintenant seule ; la démo reste ensuite noire sous Direct3D de wine9x (« Direct3D failed to initialize » avec `--ddraw hx`), sans échange de page : défaut connu. A/B 213 démos (`scan-nr-timer-new` contre `scan-nr-queue-new`) : 10 démos avec plus de scènes (dxm-mental 0→3, dxm_chipgoa 1→4, 49152, phn.-jupiter3, hjb_unet, rpl_book, excuse, whiskey, MADNESS ; rzr-fn2 erreur→ok, intermittente), aucun recul (obs_dp 6→4 : mêmes images, décalage de temps). **Correction (relances)** : whiskey, phn.-jupiter3, 49152, rpl_book, MADNESS varient d'une passe à l'autre (2 à 5 scènes) : ces « gains » étaient en partie du bruit de rythme.
  - 604 (Paradox 2001, D3DRM) : « One or more of the parameters passed to the function are incorrect » (erreur 87, appel fautif non trouvé, aussi avec `--ddraw wine`) ; shapes : `abort()` de la CRT ; trial_error : « Error. » (non instruits).
  - Non-régression A/B sur 142 démos Win32 (`scan-nr-duser-old` / `-new`) : aucun recul.
- **Repasse des 71 défauts Win32 (2026-12-09, `scan-defauts-w-20261209`, runtime HX .44)** : réglées sans le savoir par
  les forks .40–.44 : mdl-entropy (CD 65, 1 → 64 scènes), poetry (CD 65, 0 → 71), aaeop (CD 67, 2 → 84), recycled (CD 72,
  1 → 128), 3pmlived (CD 77, 1 → 107), dxm_chipgoa (CD 82) ; kassiopeia avance (6 scènes, partielle) ; dossiers CD 59, 65,
  67, 72, 77, 82, 83 recomposés (sauvegardes `.bak-20261209b`), lignes `!` retirées de `docs/scope-cd.txt`. Aucun recul.
- **timeloss (CD 65) : réglée** (2026-12-09, HX .45) : débordement d'un mot après un bloc du tas, qui cassait la liste
  des blocs libres de DKRNL32 ; chaque bloc reçoit 4 octets de marge, alignés sur 8. A/B 21 démos sans recul imputable.
  À surveiller : **sprite (CD 62)** plante parfois (≈ 1 fois sur 4, vu 3 fois avec .45, jamais avec .44 sur ~11 passes) :
  index non initialisé quand sa scène de texte dure plus de 5 étapes (compteur par image, fin de scène par
  `FSOUND_Stream_GetTime`) ; course de temps de la démo, aucun lien trouvé avec le tas.
  Survey refaite le 2026-12-10 (`scan-timeloss45` : 38 scènes, sortie normale), dossier `scan-cd65` recomposé.
- **HX .46 (2026-12-10)** : `GetVersion` de DKRNL32 renvoyait 80000004h, que les programmes lisent comme Win32s (bit 30 nul) ;
  il renvoie C0000004h comme Windows 9x (README du fork, item 52). **CTSLRW95 (CD 22)** passe ce contrôle et montre son
  premier écran (couleurs fausses), puis se fige : défaut connu. A/B 20 démos (`scan-nr-ver-old/new`) : aucun écart hors
  flt-r0x (plantage intermittent connu, du côté de l'ancienne). Runtime réel mis à jour seul (vérifié).
- **glide2x de Bare86 (2026-12-10)** : `grLfbReadRegion` et `grLfbWriteRegion` ajoutées (par le verrou du LFB) : le
  pilote OpenGL Mesa pour 3dfx s'en sert. STARSYST (CD 34) tourne (simulateur, exclu) ; MADCOW (CD 36) se charge mais ne
  fait aucun échange (défaut connu) ; warpglid (CD 34) : 1 759 échanges, image noire (défaut connu).
- **Restes des CD 21-53 instruits (2026-12-10)** : SATURNE (F2, 44 scènes), XTC!PART et XTC_ASS (sans la touche `y` qui
  les faisait quitter : 22 et 27 scènes), spussy de tg98/3dfx.zip (vrai DOS/4GW, 58 scènes), DX Project (souris) ;
  défauts connus : ARKHAM (IRQ 0 de la démo jamais installée, IF=0), CTSLRW95, MADCOW, warpglid, ATMOZ2, CLEANER ;
  exclus : music disks, diaporamas, jeu, simulateur, éditeur D3D, intro 4K, intros Amiga. `cdscan --cds 21-83 --todo` :
  plus rien à instruire.
- **En-tête PE dans l'en-tête MZ** (e_lfanew = 0Ch, packers d'intros 64K ; 2026-12-09) : Bare86 les prenait pour des
  programmes DOS (« DOS error 0Bh ») ; reconnus maintenant (`is_win32`, test `pe_header_inside_mz_header`). **love (CD 64)
  réglée** (59 scènes). fresnel2 (CD 65) : SSE sans CPUID (décision du 2026-11-17 : Pentium MMX gardé, `--cpu` en option
  seulement si besoin) et fenêtre 0x0 (boîte de réglages virtuelle de HX). fr-minus-04 (CD 78) : `OleLoadPicture` (ordinal
  418 d'OLEAUT32) absent de HX.
- **n_brain : réglée** (2026-12-09) : `survey` 136 scènes, `tryitem` 29 captures distinctes en 60 s, sans plantage (son
  exception C++ relève sans doute du correctif de HX .43) ; `scan-cd54` recomposé.
- **`--ddraw` : détection à l'exécution : FAITE (HX .36, 2026-12-07)** : la DDRAW de HX signale un refus de `QueryInterface` (port E4h) ; Bare86 relance avec wine9x et mémorise l'empreinte (`ddraw-wine.txt`). Vérifié sur genesis et 142 démos Win32 (aucune relance à tort).
- **Instables d'un essai à l'autre** (même installation) : kfresnel_final, kprincefinal (noirs par intermittence),
  ducktrination, plastique, tings33d, bitwise-array, history, kvasigen, taste. Cause inconnue (minutage ?).
- **Limites connues du fork** : messages à handle coupé sur 16 bits non récupérés hors `WM_ERASEBKGND` ; `WM_QUIT`
  rendu avant des messages postés plus tôt ; VBO agrandi qui change d'adresse ; `DrawIcon` ne dessine rien.
- **DLL absentes restantes** : msvcp50, msvcrt40, mfc40, dplayx, glide3x (virhe), RPCRT4 (weediz), `uiconsoles.dll`
  (tommy) ; Java de Microsoft (do_zen) hors de portée. `ChooseColorA`, ordinal 0x1A2 d'OLEAUT32 (une démo chacun).
- **Après publication** : release de Bare86 (aucune encore ; le runtime pointe vers HX .46). Pas de PR vers l'amont
  (HX, wine9x) : décision de l'utilisateur (2026-12-08). README : support Win32 décrit, liste des fichiers du fork à
  jour (2026-12-09).

## 4. Outils et balayages

- **`--video` : musique qui traîne pendant l'enregistrement** (AI-MELON, CD 29, signalé le 2026-12-12). Mesure : son de la
  vidéo calé, fenêtre de 2 s par fenêtre de 2 s, sur un enregistrement `--wav` sans vidéo ; deux enregistrements sans vidéo
  sont identiques à 10 ms près (corrélation 0,96), ce qui sert de référence.
  - **Cause 1, corrigée** : la file de 8 images vers ffmpeg bloquait le vCPU quand x264 prenait du retard (vers 111-119 s :
    jusqu'à +140 ms). L'envoi ne bloque plus (`try_send`) : l'image en souffrance part avec la suivante et la vidéo répète
    des images ; bilan « encoder behind » en fin de session.
  - **Cause 2, corrigée le 2026-12-12** (ne tenait pas à la vidéo : une session sans vidéo sur cinq perdait aussi
    jusqu'à 150 tops, sans bridage jusqu'à 350, toujours vers 90 s et 110-130 s). MIDAS rythme chaque trame par deux
    comptes en mode 0 (30h) : au front de trame, ≈ 4,9 ms ; au top de musique suivant, le reste (≈ 8,9 ms) pour
    revenir 0,5 ms avant l'impulsion, qu'il attend sur 3DAh. Le second compte partait de l'écriture, faite 0,06 ms
    (sans vidéo) à 0,4 ms (vidéo, hôte chargé) après l'échéance de l'IRQ : prise par l'hôte + sorties de VM, quelques
    µs sur un PC. Au-delà de la marge, l'IRQ tombait dans l'impulsion (lignes 412-416), le gestionnaire attendait la
    suivante : une trame et un top perdus. Correctif : les écritures au PIT qui suivent aussitôt la prise de l'IRQ 0
    (seul le PIC entre elles, ≤ 16 accès, dans la milliseconde de l'échéance) sont datées de l'échéance
    (`vga::irq0_taken` / `timer_write_now`, comme la chaîne du front de `timer_now`) ; une lecture du PIT rend l'heure
    vraie. Mesure, 130 s : 14 872 / 14 877 / 14 877 IRQ avec vidéo, 14 870 / 14 869 sans bridage (référence 14 877),
    son calé à 10 ms près du début à la fin.
  - Ampleur : ≈ 1 % de tempo sur quelques secondes, à la limite de l'audible. Le module ralentit aussi de lui-même
    (vitesse 3 → 6 → 7 à 92-94 s de musique, ≈ 1 min 33 dans la vidéo) : c'est voulu. L'utilisateur réécoutera
    `CD PC Team/ai-melon-final.mkv` (avant) et `ai-melon-final-v2.mkv` (cause 1 corrigée) et donnera les moments entendus.

- **Autres CD : 16 exécutables faibles signalés par `cdscan` : réglés le 2026-12-05** par des règles `~` (publicités ACE BBS, `vnt.exe` = message texte, `insomnia.exe` = écran ANSI, pilote VBE S3, `rtm.exe` Borland, 4 parties de WEG.ZIP). Les dossiers `scan-cd28` à `scan-cd38` déjà composés gardent ces éléments tant qu'on ne les recompose pas (ne pas le faire sans besoin : vérifiés à la main).
- **Audit des démos cachées** (demandé le 2026-12-05) : `tools/nested-audit.py` (lecture seule ; dépaquette sans limite de profondeur ; liste les exécutables sans résultat). Fait avec `--all` (toutes les archives, périmètre ou non) sur les CD 24 à 83 : rapports dans `CD PC Team/audit/nested-*.tsv`. CD 27–40 (909 archives) : seul le CD 36 cachait de vraies démos (réglées) ; le reste = extenders, visionneuses, publicités de BBS (règles `~`), diskmags (`MAGS`, hors sujet), intro 4K. CD 41–83 (1 191 archives) : 27 archives avec exécutables sans résultat, tous des démos WINDOWS des CD 53 à 82 (à traiter par la complétion Win32, qui n'a pas dépassé le CD 36) ou hors périmètre (tutoriels Hugi, intros 4K/8K) : → relancer `nested-audit.py --cds 53-83` APRÈS la complétion Win32 pour vérifier qu'il n'en reste pas. Pour chaque doublon trouvé : règle `~` dans `docs/scope-cd.txt`.
- **CD 44 à 83 centralisés** (2026-12-06) : `cdscan.py --cds 44-83 --compose --todo` a créé `scan-cd46` … `scan-cd83` à partir des scans dispersés (meilleur résultat par élément) ; CD 44, 45, 51, 61, 68, 76, 80, 81 absents de `dos-demos` (voir SUIVI). Reste **108 éléments à instruire** (`todo-cdNN.txt` de chaque dossier) : 63 « ok » à peu de scènes, 32 « exit » à peu de scènes, 9 sans exécutable, 3 en erreur, 1 archive défectueuse. Traiter CD par CD (profils, `--dpmi`, vrai DOS/4GW, `copy_into`, GUS dans les menus BWSB, cf. CD 42-43), puis relancer `--compose`.
- **`scan-win-complet` interrompu** par le plantage du 2026-12-05 (47 résultats, CD 48 à 78) : à reprendre CD par CD
  à partir du CD 36 ; 3 démos à refaire (coma3 `realgeometry` CD 75, lobotomia02 `blow_fnb` CD 82, Evoke 2002 `sdi_hurt`
  CD 83) dont 15 PNG illisibles (entrées NTFS cassées, `chkdsk` Windows nécessaire).
- **Lancer chaque exécutable** des archives à plusieurs exécutables (`exe-list-dos.tsv` traité par `scan-dos2` ; à
  étendre au Win32 et aux CD suivants). → SUIVI, « Trous du balayage DOS ».
- **Archives imbriquées** classées hors sujet (`AM98/in4k`, `MS98/demo`) à dépaqueter. → même section.
- **Éléments plafonnés à 48 captures** : plafond voulu (`--min-frames`), seuls les cas de la revue du 2026-12-05 sont à
  relancer ; doublons d'images médianes sur toute la collection. → même section.
- **SFX** : tout balayage antérieur au correctif « dossier refait avant chaque réessai » peut avoir des captures
  faussées. → SUIVI, « Suite du rattrapage ».
- **Recherche CLIP + OCR** (remplace Gemma). → SUIVI, « Reconnaissance d'image sans jetons ».
- **Optimisation CPU, seconde phase** (`cpu-profile.py` sur les plus chauds, causes par type). → SUIVI, « Trace de ce
  qui pousse le CPU » ; JOURNAL, « Attentes actives : économie d'énergie » ; `docs/cpu-hotlist.md` (à régénérer avec
  `tools/cpu-report.py`). Relevé le 2026-12-05 sur `scan-cd36` (48 éléments, CPU moyen 0,26 cœur) : 3 chaudes seulement : `bul_x/start`
  (calcul, 99 % pendant 900 s), `am98/IN64.zip` → `2pi/2pikpeos.exe` (calcul, 75 %). (`prx_life` était chaude à cause d'un défaut, corrigé : plus de boucle d'INT 06h.)
  2026-12-09 : 42 chaudes de tous les `scan-cd*` profilées (`scan-cpu-2026-12-09/cpu-profiles.jsonl`). Corrigé : attente par
  INT 21h AH=0Bh/06h/4400h endormie (a9db874 : DRAGON, AQUA, Venom) ; minuteries GUS sans IRQ qui écourtaient tous les sommeils
  (dc9c017 : Markku ×2, dracula, soepkip3, ≈ 0,85 → 0,23 cœur). Non-régression sur 70 démos (`nr-idle-2026-12-09.txt`,
  `scan-nr-idle-avant/apres/gus`) : CPU moyen 0,436 → 0,396, aucun recul. Puis lecture du port clavier 60h en boucle
  endormie (AD_BAD 0,87 → 0,37, PLS_BLC 0,72 → 0,34, EDEN 0,73 → 0,21) ; junky_text_intro passée en SB (`--no-gus` : sans SB
  elle attendait sans fin le DSP en 24Ch, sans musique ; 0,93 → 0,06) ; `scan-nr-idle-kbd` : 0,396 → 0,362, aucun recul
  (acid : variance, sommeil jamais déclenché). Écartés (calcul, pas attente) : PLB_BORN (plan VGA changé à chaque colonne en
  mode X, 3C4h), RT_ALIEN/RT_CORIN (021h dans le gestionnaire d'IRQ de la GUS). Reste : boucles d'INT 06h (X-FILE2, mushca,
  blocc_final : défaut, pas attente) ; calcul interprété (bul_x, CMY_ODON). Palette (3C8h/3C9h) : écartée, en moyenne comme en pic
  (2026-12-09) : compte seconde par seconde sur 32 démos (pic de CPU haut et moyenne basse, et les plus gros écrivains de
  palette) : jusqu'à 667 000 écritures/s (EDEN), presque toutes servies en rafale (≤ 132 sorties KVM/s), à ≤ 0,37 cœur dans
  ces secondes-là ; les secondes chaudes ne tombent pas sur les fondus (newwoman, RT_CNTDW : changement de scène voisin). `smokesom` : l'erreur de `survey.py` (Errno 22 : nom en octets bruts refusé par le disque externe) est réglée par un repli en UTF-8 ; reste son écran noir connu (`docs/scope-cd.txt`).
- **Catalogue des résultats** (`catalogue.jsonl`) et site de captures (non décidé). → SUIVI, « Catalogue des résultats ».
- **Régénérer `data/profiles.txt`** (`tools/make-profiles.py`) après chaque CD ; profils de `scan-une-scene2` non
  reportés.

## 5. Démos à reprendre (recherche de la démo aux cochons)

Ne s'y mettre que si la démo aux cochons reste introuvable (décision du 2026-11-25).
- **CD 51, démos DOS restantes** (examen du 2026-12-12 : 11 réglées par profil, SUBST ou correctif, 7 défauts d'archive notés `!`) :
  - `gravity99/demo/uraz.rar` (« traumatik », PMODE/W + IMS) : passe sur SB depuis INT 04h → IRET du DOS (même lecture de pointeur nul que Japanese Menace) ; **reste : sur GUS, image figée** après le chargement, boucle sur `lseek(tell)` (AX=4201h, poignée d'ANIME.DLL à 474C62h) sans plus lire ; profil `--no-gus` en attendant.
  - `summerencounter99/demo/tequila_.zip` (PMODE/W, MIDAS 1.1.2) : sort au bout de 8 s. Analyse : la démo lance le module à la position 16 (la dernière), attend que `songLoopCount` passe à 1, change de mode, puis teste « position ≤ 1 » pour la partie suivante ; or MIDAS ne met à jour la position publiée qu'à chaque ligne (~120 ms) : elle vaut encore 16, et toutes les parties sont sautées. Un délai de 2 × 15 ms aux changements de mode (essayé, retiré) ne suffit pas ; un vrai BIOS ISA serait plus lent. Le témoin DOSBox n'a pas pu être lu (commande non lancée). Non résolu : comparer sur un vrai PC ou avec une capture de référence.
- Plan CD par CD : CD 27 à 36 vérifiés le 2026-12-05 (captures présentes ; 27 à 35 aussi vérifiés à la main) ; restent
  37, 38, 39, 40 (SUIVI, « PLAN DE REPRISE », en retard sur cet état) ; cas notés `!`
  dans `docs/scope-cd.txt` (5 entrées « à confirmer ») ; `scan-cdNN/todo-cdNN.txt`.
- Listes de démos à reprendre : SUIVI, « À REPRENDRE SI LA DÉMO AUX COCHONS… », « À reprendre plus tard (décidé le
  2026-11-29) » (insanity, PHOENKY…), « sceneorg_cd51 » (menus DOS à chaîner), « sceneorg_cd61 et sceneorg_cd76 ».
- Archives corrompues à chercher ailleurs : PHOENKY, NN97_64K, kohtuu_b, f_-_by_painkillers.
- CD manquants (51, 61, 76 : scene.org fait pour 51, 61, 76 ; CD 24–26 ; CD 2003–2004) : SUIVI, « Trous dans la
  collection », « Audit de complétude ».

## 6. Fin de projet et idées

- Processeur annoncé plus récent (`--cpu`), choix du type de cœur (`--cores`), IPX, machine « PC fin 90 » (image
  FreeDOS), S3 Trio64/ViRGE et bus PCI, 3dfx Voodoo. → JOURNAL, points 4 bis, 5, 7.
- Traduction des messages (seul `--help` est en anglais) ; publication sur crates.io et `--register-binfmt`. → JOURNAL.
- Lanceur : pas encore essayé en vraie fenêtre. → JOURNAL, point 4.

- **Direct3D 7 absent sous HX (2026-12-07)** : genesis (CD 59), contour (CD 56), dxm-mental_excession, lgr64, easteregg… plantent par C0000005 sur un accès `F000000x` : le programme appelle `DirectDraw::QueryInterface(IID_IDirect3D7 = F5049E77-4861-11D2-A407-00A0C90629A8)`, HX répond E_NOINTERFACE (80004002), le programme ne teste pas le résultat. Une même cause pour ~8 défauts connus ; les farbrausch (fr08, fr-020, adrenalin) quittent seuls après `SetWindowsHookExA` (Direct3D 8 probable). Aussi : OpenPTC 1.x (obs_haet, esanssi, cdx_zelig, tac2), écrans noirs sans cause (kasparov, kml_strb, breeze). Liste complète : lignes `!` de docs/scope-cd.txt.
- **Boîtes de dialogue au démarrage** : intershoelace (Entrée) et kilometer (n) marchent avec la bonne touche ; Entrée sur « fullscreen? » plante kilometer. Les profils sont à jour (data/profiles.txt).
- **Direct3D 7 : `--ddraw wine` suffit (2026-12-07)** : 10 démos réglées par ce seul profil (genesis, contour, lgr64, hjb_unet, 3s-money, 3s-h3o, ignore, 2ndfloor, pirtuaalitodellisuus, CNT-OOC). Le DDRAW de wine9x a IDirect3D7 ; celui de HX non. `--dpmi` en plus n'a rien changé. Choix automatique : fait (détection à l'exécution, HX .36, voir plus haut).
- **HX : DSOUND DX8 + DINPUT8** : publiés dans HX .32 (voir « HX .32 publié » plus bas).
- **Écrans noirs (kasparov, kml_strb, breeze, esanssi, tac2, mushca…)** : non traités (if réglée le 2026-12-12 : IOCTL 4400h) (aucune cause trouvée) ; à reprendre avec le runtime de débogage.
- **Upstreams vérifiés le 2026-12-07** : HX rien depuis v2.24 (2 PR sans intérêt). wine9x : aucun commit depuis notre base 3fbe3fd, mais 8 PR ouvertes de f1nalspace : à essayer sur une branche + A/B : #23 (vblank DirectDraw par WGL_OML_sync_control → neveragain trop rapide ?), #29 (D3DVSD_SKIP, Direct3D 8), #30 (matrix handles des execute buffers, D3D 3-5) ; moins utiles : #18, #25-#28.
- **Suivre les upstreams des forks (demandé le 2026-12-07)** : vérifier un jour si les projets dont nous avons un fork (HX de Baron-von-Riedesel, JWasm/JWlink, wine9x…) ont reçu des évolutions utiles (correctifs DSOUND/DINPUT/DDRAW/OLE32, DirectInput 8, Direct3D…) et les reprendre ou rebaser nos correctifs. Dernière base HX : v2.24 ; notre fork : v2.24-bare86.44 (sans PR vers l'amont, décision du 2026-12-08).
- **HX .32 publié (2026-12-07)** : fr08 réglé (--ddraw wine) ; kassiopeia 3 scènes (image fixe), adrenalin noir, fr-020 bloqué sur OLEPRO32/OLE32 (StgCreateDocfile, ReleaseStgMedium). Non-régression DSOUND : 30 éléments, A/B ancien/nouveau DSOUND identiques sur 4 démos à écart suspect. **kfresnel_final** (CD 64) : 71 scènes au premier scan puis 1 scène dans tous les scans suivants (scan-win7reg…) : régression ancienne, sans lien avec .32, à chercher (bissection des fork .2x).
- **Écrans noirs : pistes relevées le 2026-12-07 (rien de résolu)** :
  - **tac2 / taz_tac2-refinal2 : RÉGLÉ (2026-12-07)**. Le `GetMessageA` de HX renvoyait `message − WM_QUIT` (−3 pour WM_PAINT) au lieu de 1 ; la boucle de tac2 teste `== 1` et s'arrêtait au premier message. Correctif DUSER32 (fork HX, commit e87d268, publié en .33) : gains tac2 ×2 (≈ 45 scènes), cdx_zelig (13), 05-dmz_alphab (108), n_brain (partiel) ; A/B ancien/nouveau DUSER32 identique sur les 22 autres défauts relancés. Méthode utile : `--debug` + `BARE86_HWBP` (avec `--no-jit --no-interp`) + commande `save` du débogueur pour vider un exécutable compressé (UPX 0.94).
  - **kasparov : RÉGLÉ (2026-12-07)** par le correctif GetMessageA + `--ddraw wine` (298 scènes). Lot `--ddraw wine` sur les 82 défauts Win32 restants (`scan-wine-getmsg`) : aucun autre gain.
  - (ancienne note) **kasparov** (CD 55) : ce n'est pas du ddraw mais de l'OpenGL du côté hôte (`wglCreateContextAttribsARB` et `glDeleteFencesAPPLE` non implémentés dans les messages) : boucle ScreenToClient/GetClientRect sans fin, image noire. Regarder les fonctions GL non implémentées.
  - **esanssi / ptc** : voir A-FAIRE (OpenPTC 1.x), lecture répétée de 3DAh.
  - **kml_strb, breeze** (PMODE/W + MIDAS/VESA), **if** (MMX demandé, INT 10h AH=FEh), **mushca** (saut à l'adresse 0) : non examinés plus loin.
