# Bare86 — points ouverts et correctifs repoussés

Liste centrale (ouverte le 2026-12-04, à la demande de l'utilisateur) de ce qui reste à faire, dispersé jusqu'ici dans
`SUIVI-RECHERCHE-DEMOS.md` (« SUIVI »), `docs/JOURNAL.md` (« JOURNAL »), `docs/scope-cd.txt` (lignes `!`) et les
`todo-cdNN.txt` des dossiers `scan-cdNN/`. Une ligne par point : symptôme, piste, renvoi vers la source (chercher le
nom de la démo ou le titre de section cité). Le détail reste dans la source ; ici on ne garde que l'état.

Règles : un point repoussé s'ajoute ICI (plus dans une section du SUIVI) ; un point réglé est retiré d'ici et noté
« RÉGLÉ » dans la source. Ne traiter ces points que sur demande.

## 1. Correctifs repoussés (décidés « plus tard »)

- **`--sb pro2` + WINMM de HX (chemin 8 bits)** : FUSED plante dans `winmm.dll+2161`. Piste lue dans la source, non
  testée : `WriteToSndBuffer2` (`SrcEmu/WINMM/WAVEOUT.ASM`) soustrait `reserved` deux fois. Touche toute SB Pro avec un
  programme 16 bits. → SUIVI, « CD 28 revu à la main », FUSED.
- **SD_COLF** (CD 28) : triple faute ou gel sur le starfield ≈ 1 fois sur 2 ; `INT F4h…FEh` puis DOS/4GW 2001 exception
  0Dh. Insensible à `--no-gus`, `--mips`, `--no-jit`, `--no-pit-yield`. « Debug de fin de projet ». → SUIVI, CD 28.
- **Second Reality, triple faute rare** : même famille que SD_COLF, même échéance. → SUIVI, CD 28 (décision commune).
- **Bridage `--mips` pondéré** (x87, écritures VRAM) : à coût égal, 200 MIPS vont trop vite en 3D (coredump réglé à 50
  en attendant). → JOURNAL, « Questions ouvertes ».

- **DINPUT du fork (HX .37, publié le 2026-12-07)** : A/B sur les 12 démos Win32 qui chargent DINPUT (`scan-nr-dinput-36/37`) : mêmes scènes, aucun recul (2026-12-07).

- **Revue du 2026-12-05 (CD 28-32)** : plafond de 48 captures = ancien scan (MISG, AU_MMMM, FSE_MEMO, RC-CORE, TACO2 refaits) et règle de boucle (survey : une boucle longue garde maintenant un plafond proportionnel à la durée d'un tour, YIE 48 → 148). NATURE réglée (menu [1], `Driver 0` = rendu logiciel, le pilote Voodoo plante : 257 scènes). Restent : **ATMOZ2** (le menu de cartes de Credex PI-mode affiche des chiffres corrompus ; touches 0, 2-6, 8, 9 → `INT 6Ch AX=0005` non géré, touche 1 → PAS « autodetection failure » ; aucun `.mse` n'est ouvert, un `open` de nom vide échoue) ; **RESNOW** (inchangé, quelle que soit la vitesse) ; **SD_COLF** (triple faute intermittente ; avec l'EASY.COM factice : écran noir ; sans : 1 scène sur 1 à 4 selon l'essai).

- **Venom 3dfx Demo** (CD 35, Direct3D via wine9x) : revu le 2026-12-05 : avec `--ddraw wine` le programme sort toujours en écrivant `Driver Name=` vide (aucun périphérique Direct3D retenu) ; `vmdisp9x.dll` est cherchée puis ignorée (normal). Il faudrait les traces de wine9x recompilé (`WINEDEBUG`). **entry038** : réglée (62 scènes avec le pack de DLL ; l'ancien scan datait d'avant).

## 2. Émulation (Bare86)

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
- **Test bloqué une fois** (2026-12-07) : `cargo test --release` resté 22 min sur un test qui lance Bare86 (processus `bare86` défunt) ; relancé deux fois, la suite passe en ≈ 1 min. Cause non cherchée.
- **Démos dépendantes de la vitesse** (R_TV, immort, MISG, AGENTO…) : profils `--mips` en attendant le bridage pondéré.
- **Précalculs « interminables » : passe faite le 2026-12-07** : les 54 résultats DOS faibles des CD 21-83 mesurés 40 s avec `--stats` ; un seul cas de lecture du compteur 40h en boucle : **AA_PCODE (CD 26) réglée** par `--no-pit-yield` (1 → 35 scènes, profil). Piste SMARTDRV (NATURE, CD 31 : « load smartDrv … to speed up loading time a LOT ») : sans objet, les fichiers passent par le cache de Linux (chargement ≈ 10 s).
- **Son des profils GUS seule : passe faite le 2026-12-07** (`scan-son-gus`, 738 éléments, 45 s, son enregistré ; puis `scan-son-sb` en SB seule sur les 82 muettes et 10 sorties précoces). **Piège trouvé** : survey ne désactive pas les profils intégrés de Bare86 (`data/profiles.txt`), appliqués avant ses propres options ; son `--no-gus` signifie seulement « ne pas ajouter `--gus` ». Nouvelle option `--bare86-opts` (ex. `--no-profile --no-gus`). Les anciens balayages faisaient aussi, sans le noter, un second essai `--dpmi` : memories, acid_by_, nicht_f, polkatro n'ont pas `--dpmi` dans leur profil intégré et sortent aussitôt (« you need at least 34Mb » pour memories). PUHEAIKA et LABEL-SK : ne connaissent que la SB (faute de protection générale ou arrêt sans elle). **Résultat** : 30 démos ne connaissent que la Sound Blaster (muettes, ou plantées comme PUHEAIKA et LABEL-SK, en GUS seule) : profil `--no-gus` (JEST, EQUALIZE, ONC, SBM_NDIG, DD_PAIN, RT_6THSE, b_stateofmind, therune, incept…) ; 4 démos ont besoin de `--dpmi` (acid_by_, nicht, nicht_f, polkatro). **memories (CD 37)** : recul trouvé par bissection, le plafond XMS AH=08h à 32 767 Ko ajouté le 27/11 pour le jeu NFF (hors périmètre) ; rendu à 65 535 Ko comme HIMEM.SYS. Non-régression (`scan-nr-xms`, 577 démos DOS, 30 s, profils intégrés) : 36 mieux, aucun recul réel (SD_COLF : intermittente connue ; 3 muettes à 30 s ont leur musique à 45 s). 52 démos restent muettes dans les deux configurations (sans son, son tardif, ou autre cause : liste dans `scan-son-sb`).
- **Mémoire vidéo passée à 16 Mo** : aucun balayage DOS refait depuis (à surveiller). → SUIVI, « DirectDraw, palettes ».
- **Restes mineurs du JOURNAL : faits ou périmés (2026-12-07)** : polices des programmes (INT 10h AX=1100h/1110h écrites dans le plan 2, que le rendu lisait déjà ; essai : un « A » remplacé par un pavé) ; Keen 4 voit l'EMS (« Expanded 64 Kbytes », périphérique EMMXXXX0 réglé auparavant) ; D: après éjection répond « non prêt » (erreur 15h) au lieu d'être vide. Reste : changement de CD à chaud non vu par UDVD2/SHSUCDX sous FreeDOS (même limite sous QEMU ; essayer OAKCDROM ou le MSCDEX de MS-DOS).

## 3. Programmes Windows (HX, wine9x, opengl32)

- **Direct3D** : lbt (2e périphérique D3D sur le même DirectDraw, refusé par Wine) ; neveragain trop rapide (Flip sans
  `SwapBuffers` : pas de cadence) ; rzr-fn2 (triple faute intermittente) ; Direct3D 8 (`d3d8.dll`, ≈ 15–22 démos) via
  wined8 à mesurer démo par démo. → SUIVI, « Chantier Direct3D », « VBO et WM_PAINT », « Retained mode ».
- **stars** (Lobotomia, CD 64) : `dkrnl32: exception C000001D` (instruction illégale), non instruit. → SUIVI, « Releases
  et GLSL par défaut ».
- **flush** : « Simm has caused an illegal exception » vers 86 s. → SUIVI, « Chantier Direct3D » (non-régression).
- **DINPUT8** absente (2 démos) ; **DirectSoundCreate8** absente (pirtual). → SUIVI, « Les 21 sorties muettes ».
- **Sorties muettes / plantages non élucidés** : 3s-h3o (quitte après `ChangeDisplaySettings`), cnf-style (C0000005
  dans DKRNL32), oror-faded (écran d'accueil MFC sans bouton), scwarzbild et plastorama2000 (gestionnaire SEH à 0xE3),
  level2 (« not a valid 3D Studio r4 mesh »), solids (C0000005 à +E047), bh-02 (assertion `_filbuf.c`, noms « ä »),
  paradox2001 `604.exe` (écran noir), jx_exinf (noir avec notre DUSER32 : contrôles de la boîte de réglages ?),
  rzr-mind (DirectDraw par `LoadLibrary`, reste sur le bureau), newgen_backthen (rappel Zxx de FMOD jamais appelé),
  07-6thjune (`fmod.dll+2182A`), houston/… à revoir. → SUIVI, sections « Chantier Windows ».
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
  - **Suite (journaux `hxstderr.log`, `scan-defauts-w-logs`)** : DUSER32 `SetTimer` rendait un pointeur au lieu de `nIDEvent` (incyber_fin compare à 1 : « SetTimer for FPS FAILED ») et, sans fenêtre, un identifiant que `KillTimer` ne retrouvait pas → **incyber_fin réglée** (ba92831) ; texte d'une liste déroulante = élément choisi (MFC relit la sélection par `GetWindowText`) → **epi-ra10 réglée** (d5c6c8b). cnf-style : tourne, attend Entrée à « Run In Fullscreen Mode? » (touches ajoutées à profiles.json). A/B sur 213 démos Win32 (`scan-nr-timer-old/new`) : aucun recul. Non publiés (HX .39 à proposer).
  - 604 (Paradox 2001, D3DRM) : « One or more of the parameters passed to the function are incorrect » (erreur 87, appel fautif non trouvé, aussi avec `--ddraw wine`) ; shapes : `abort()` de la CRT ; trial_error : « Error. » (non instruits).
  - Non-régression A/B sur 142 démos Win32 (`scan-nr-duser-old` / `-new`) : aucun recul.
- **n_brain** : 300 scènes en balayage (`survey`), mais plante à l'adresse 0 trois fois sur trois avec `tryitem` (même runtime) : différence d'outil à comprendre.
- **`--ddraw` : détection à l'exécution : FAITE (HX .36, 2026-12-07)** : la DDRAW de HX signale un refus de `QueryInterface` (port E4h) ; Bare86 relance avec wine9x et mémorise l'empreinte (`ddraw-wine.txt`). Vérifié sur genesis et 142 démos Win32 (aucune relance à tort).
- **Instables d'un essai à l'autre** (même installation) : kfresnel_final, kprincefinal (noirs par intermittence),
  ducktrination, plastique, tings33d, bitwise-array, history, kvasigen, taste. Cause inconnue (minutage ?).
- **Limites connues du fork** : messages à handle coupé sur 16 bits non récupérés hors `WM_ERASEBKGND` ; `WM_QUIT`
  rendu avant des messages postés plus tôt ; VBO agrandi qui change d'adresse ; `DrawIcon` ne dessine rien.
- **DLL absentes restantes** : msvcp50, msvcrt40, mfc40, dplayx, glide3x (virhe), RPCRT4 (weediz), `uiconsoles.dll`
  (tommy) ; Java de Microsoft (do_zen) hors de portée. `ChooseColorA`, ordinal 0x1A2 d'OLEAUT32 (une démo chacun).
- **Après publication** : proposer les correctifs du fork à l'amont (HX, wine9x) ; mention du support Win32 dans le
  README.

## 4. Outils et balayages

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
- **Catalogue des résultats** (`catalogue.jsonl`) et site de captures (non décidé). → SUIVI, « Catalogue des résultats ».
- **Régénérer `data/profiles.txt`** (`tools/make-profiles.py`) après chaque CD ; profils de `scan-une-scene2` non
  reportés.

## 5. Démos à reprendre (recherche de la démo aux cochons)

Ne s'y mettre que si la démo aux cochons reste introuvable (décision du 2026-11-25).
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
- **Direct3D 7 : `--ddraw wine` suffit (2026-12-07)** : 10 démos réglées par ce seul profil (genesis, contour, lgr64, hjb_unet, 3s-money, 3s-h3o, ignore, 2ndfloor, pirtuaalitodellisuus, CNT-OOC). Le DDRAW de wine9x a IDirect3D7 ; celui de HX non. `--dpmi` en plus n'a rien changé. Voir si Bare86 pourrait choisir `wine` seul quand un PE importe ddraw et appelle IID_IDirect3D7 (aujourd'hui, profil par démo).
- **HX : DSOUND DX8 + DINPUT8** : publiés dans HX .32 (voir « HX .32 publié » plus bas).
- **Écrans noirs (kasparov, kml_strb, breeze, esanssi, tac2, if, mushca…)** : non traités (aucune cause trouvée) ; à reprendre avec le runtime de débogage.
- **Upstreams vérifiés le 2026-12-07** : HX rien depuis v2.24 (2 PR sans intérêt). wine9x : aucun commit depuis notre base 3fbe3fd, mais 8 PR ouvertes de f1nalspace : à essayer sur une branche + A/B : #23 (vblank DirectDraw par WGL_OML_sync_control → neveragain trop rapide ?), #29 (D3DVSD_SKIP, Direct3D 8), #30 (matrix handles des execute buffers, D3D 3-5) ; moins utiles : #18, #25-#28.
- **Suivre les upstreams des forks (demandé le 2026-12-07)** : vérifier un jour si les projets dont nous avons un fork (HX de Baron-von-Riedesel, JWasm/JWlink, wine9x…) ont reçu des évolutions utiles (correctifs DSOUND/DINPUT/DDRAW/OLE32, DirectInput 8, Direct3D…) et les reprendre ou rebaser nos correctifs. Dernière base HX : v2.24 ; notre fork : v2.24-bare86.36.
- **HX .32 publié (2026-12-07)** : fr08 réglé (--ddraw wine) ; kassiopeia 3 scènes (image fixe), adrenalin noir, fr-020 bloqué sur OLEPRO32/OLE32 (StgCreateDocfile, ReleaseStgMedium). Non-régression DSOUND : 30 éléments, A/B ancien/nouveau DSOUND identiques sur 4 démos à écart suspect. **kfresnel_final** (CD 64) : 71 scènes au premier scan puis 1 scène dans tous les scans suivants (scan-win7reg…) : régression ancienne, sans lien avec .32, à chercher (bissection des fork .2x).
- **Écrans noirs : pistes relevées le 2026-12-07 (rien de résolu)** :
  - **tac2 / taz_tac2-refinal2 : RÉGLÉ (2026-12-07)**. Le `GetMessageA` de HX renvoyait `message − WM_QUIT` (−3 pour WM_PAINT) au lieu de 1 ; la boucle de tac2 teste `== 1` et s'arrêtait au premier message. Correctif DUSER32 (fork HX, commit e87d268, publié en .33) : gains tac2 ×2 (≈ 45 scènes), cdx_zelig (13), 05-dmz_alphab (108), n_brain (partiel) ; A/B ancien/nouveau DUSER32 identique sur les 22 autres défauts relancés. Méthode utile : `--debug` + `BARE86_HWBP` (avec `--no-jit --no-interp`) + commande `save` du débogueur pour vider un exécutable compressé (UPX 0.94).
  - **kasparov : RÉGLÉ (2026-12-07)** par le correctif GetMessageA + `--ddraw wine` (298 scènes). Lot `--ddraw wine` sur les 82 défauts Win32 restants (`scan-wine-getmsg`) : aucun autre gain.
  - (ancienne note) **kasparov** (CD 55) : ce n'est pas du ddraw mais de l'OpenGL du côté hôte (`wglCreateContextAttribsARB` et `glDeleteFencesAPPLE` non implémentés dans les messages) : boucle ScreenToClient/GetClientRect sans fin, image noire. Regarder les fonctions GL non implémentées.
  - **esanssi / ptc** : voir A-FAIRE (OpenPTC 1.x), lecture répétée de 3DAh.
  - **kml_strb, breeze** (PMODE/W + MIDAS/VESA), **if** (MMX demandé, INT 10h AH=FEh), **mushca** (saut à l'adresse 0) : non examinés plus loin.
