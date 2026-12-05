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

- **Revue du 2026-12-05 (CD 28-32)** : plafond de 48 captures = ancien scan (MISG, AU_MMMM, FSE_MEMO, RC-CORE, TACO2 refaits) et règle de boucle (survey : une boucle longue garde maintenant un plafond proportionnel à la durée d'un tour, YIE 48 → 148). NATURE réglée (menu [1], `Driver 0` = rendu logiciel, le pilote Voodoo plante : 257 scènes). Restent : **ATMOZ2** (le menu de cartes de Credex PI-mode affiche des chiffres corrompus ; touches 0, 2-6, 8, 9 → `INT 6Ch AX=0005` non géré, touche 1 → PAS « autodetection failure » ; aucun `.mse` n'est ouvert, un `open` de nom vide échoue) ; **RESNOW** (inchangé, quelle que soit la vitesse) ; **SD_COLF** (triple faute intermittente ; avec l'EASY.COM factice : écran noir ; sans : 1 scène sur 1 à 4 selon l'essai).

- **Venom 3dfx Demo** (CD 35, Direct3D via wine9x) : revu le 2026-12-05 : avec `--ddraw wine` le programme sort toujours en écrivant `Driver Name=` vide (aucun périphérique Direct3D retenu) ; `vmdisp9x.dll` est cherchée puis ignorée (normal). Il faudrait les traces de wine9x recompilé (`WINEDEBUG`). **entry038** : réglée (62 scènes avec le pack de DLL ; l'ancien scan datait d'avant).

## 2. Émulation (Bare86)

- **CD 36 : une démo reste à instruire** (revue du 2026-12-05 ; tout le reste est réglé et recopié dans `scan-cd36/`). `tg98/demo.zip` → `prx_x/prx_life.exe` : bloquée sur « Video autodetection phase I ». PMODE/W lit les 51 modes VBE (4F01), puis saute dans du code invalide (`FF FF` en `1008:133D`, puis 600 000 INT 06h) ; ce n'est PAS la longueur de la liste (essai à 24, 32 et 40 modes : même saut ; 12Bh est le 20e de la liste) ni `WinFuncPtr` (mis à 0 : même saut) ; `--vbe1` : la démo s'arrête dès 4F00 (exige VBE 2). Son texte exige du 320×240×16 (modes 12Bh/136h présents). Écartés aussi (même saut) : bit LFB des attributs, PhysBasePtr à 0, pages d'image à 0, masques de couleur absents, mémoire annoncée de 1 à 16 Mo. Reste : désassembler l'exécutable PMODE/W pour remonter à l'instruction qui mène en 1008:133D, appel de l'interface protégée 4F0A (jamais appelée ici). Archive entière `ms98_demo.zip` : écartée (règle `~`, traitée exécutable par exécutable).
- **coffee** (CD 37, Takeover 98) : après « Accept » (MIDAS), écran noir 420 s à 200 MIPS ; la démo travaille (≈ 17 800 appels INT 10h 4F05h en 90 s, VBE 010Dh banqué, lectures de .tga). Le mode 010Dh est bon (test `vbe_15_bit_banked_mode`). Instruit le 2026-12-05 (900 s puis lectures mémoire) : la démo TOURNE (≈ 95 images/s, compteur d'effet à 112E32h, tables de sinus 815070h/872dd8h/6DE400h valides), « Vbe/PM » = gestion d'énergie 4F10h (normal) ; mais le tampon d'image (92C45Eh…, 320×200×2 octets) reste à zéro (`mov [eax+92C45Eh],bx` avec EBX=0) et le framebuffer n'a que 328 octets non nuls, tous après la fin de l'image (offset 128016) : le blit par banques fonctionne, ce sont les pixels calculés qui sont nuls. À instruire : pourquoi l'effet calcule 0 (entrée dépendante du temps ? `--stats` affiche maintenant les octets non nuls du framebuffer). Autres éléments à instruire du CD 37 : soepkip3 (0 scène), dossier `takeover98/in64`, reflex ; CD 40 : defcon1, orthicon. mindflow (touches par le port 60h) et vection (vidéo 2) réglés le 2026-12-05 ; vection : profil mis à jour dans `profiles.json`, `scan-cd37`/`scan-cd40` pas recomposés.
- **Cartes son des profils** (2026-12-05) : décision = GUS seule pour les profils DOS (`--gus`, sans `--also-sb`), pas de GUS pour les exécutables Windows (HX : SB16 seule ; aucune référence à la GUS dans 1 322 PE, scan des chaînes). Vérifié par échantillon : CD 27 (29 démos, 3 configs, seul FELLOW échoue en SB seule), 102 démos DOS en GUS seule (`gusseule-dos`), 8 suspects relancés un à un : identiques dans les 3 configs. Seule exception : CNT-OOC (`--also-sb`). Le SON n'a pas été comparé ; balayage complet jugé inutile.
- **orthicon « grayscale mode »**, mode 7 « (Grayscale) » d'anataus : vérifier les attributs VBE 4F01h
  (`write_mode_info`). → SUIVI, « Rescan des démos à une scène ».
- **reflex / in64** (même `demo.exe`) : figés sur « loading » 500 s sous HDPMI32. → même section.
- **korruptio, wamma « hei lopeta »** (PMODE/W, moteur usmp) : triple faute après « parts » ; exception 0Eh avec
  `--dpmi`. → SUIVI, « Rattrapage des 27 éléments ».
- **CLEANER** (CD 29/33) : diaporama ANSI bloqué sur le logo Fire Dream. → `docs/scope-cd.txt`.
- Démos DOS isolées relevées pendant les balayages (HJB_NEON, ATMOZ2 `INT 6Ch AX=0005h`, SYS4KX, RESNOW, MINDCTRL
  `F000:E862`, SNS_7GFN, HYPNO2 0 capture retenue, WIPE_N64 à comparer à sa vidéo de référence) : → SUIVI, chercher le
  nom de chaque démo.
- **INT 10h AH=6Fh**, IRQ 2–7 par défaut / `40:8E`, `INT 68h AX=4300h` (hypothèse VBE/AF probablement fausse) : petits
  manques du BIOS. → SUIVI (« À instruire : INT 68h ») et JOURNAL.
- **Avertissement MIDAS** « Unable to synchronize to display refresh » : à revérifier depuis le réglage du retour
  vertical. → SUIVI.
- **Shell intégré** : CHOICE, XCOPY, redirections pour les `.BAT` des démos ; `DIR`/`COPY` affichent les noms OEM
  (≥ 80h) en UTF-8 avec remplacement (cosmétique). → SUIVI, CD 28 (HLC-JRM).
- **Noms OEM** : d'autres démos extraites d'archives à noms accentués ont pu échouer comme HLC-JRM (chercher « fichier
  introuvable » sur un nom avec un octet ≥ 80h dans les balayages). → SUIVI, CD 28.
- **Démos dépendantes de la vitesse** (R_TV, immort, MISG, AGENTO…) : profils `--mips` en attendant le bridage pondéré.
- **Précalculs « interminables »** : d'autres démos peuvent relever de `--no-pit-yield` (`--stats` : `pit_yields` ≈
  lectures de 040h). → SUIVI, « CD 29 terminé ».
- **Mémoire vidéo passée à 16 Mo** : aucun balayage DOS refait depuis (à surveiller). → SUIVI, « DirectDraw, palettes ».
- **Restes mineurs du JOURNAL** (point 6) : polices chargées par les programmes, 8×8/8×14 ; Keen 4 sans EMS (détection
  `EMMXXXX0`) ; changement de CD à chaud non vu par UDVD2/SHSUCDX ; D: vide au lieu de « non prêt » après éjection.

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
- **taz_tac2-final** (Trax 2K, intro 64k, CD 57) : sort en 1 s la plupart du temps (une fois sur six : 61 s, 12 captures), avec l'ancienne comme la nouvelle `SB16.DLL`. → SUIVI, CD 28, « Seconde non-régression ».
- **Instables d'un essai à l'autre** (même installation) : kfresnel_final, kprincefinal (noirs par intermittence),
  ducktrination, plastique, tings33d, bitwise-array, history, kvasigen, taste. Cause inconnue (minutage ?).
- **Limites connues du fork** : messages à handle coupé sur 16 bits non récupérés hors `WM_ERASEBKGND` ; `WM_QUIT`
  rendu avant des messages postés plus tôt ; VBO agrandi qui change d'adresse ; `DrawIcon` ne dessine rien.
- **DLL absentes restantes** : msvcp50, msvcrt40, mfc40, dplayx, glide3x (virhe), RPCRT4 (weediz), `uiconsoles.dll`
  (tommy) ; Java de Microsoft (do_zen) hors de portée. `ChooseColorA`, ordinal 0x1A2 d'OLEAUT32 (une démo chacun).
- **Après publication** : proposer les correctifs du fork à l'amont (HX, wine9x) ; mention du support Win32 dans le
  README.

## 4. Outils et balayages

- **Autres CD : exécutables faibles signalés par `cdscan` (2026-12-05)** : CD 28/32 `vnt.exe` (M_MELONI, 1 scène), CD 32 `insomnia.exe` (NN97_64K, 1 scène), CD 29 `place/water/zoom` (WEG.ZIP, 2-3 scènes), `temp_isay_s3vbe20.exe` (ISAY, 0 scène) ; les `.com` aux noms aléatoires (`izxcppkm.com`…) et `#pitrlz#.exe` sont la publicité/des leurres connus (timeout), à écarter par des règles `~`. CD 37/38 : `rtm.exe` (0 scène).
- **Audit des démos cachées** (demandé le 2026-12-05) : `tools/nested-audit.py` (lecture seule ; dépaquette sans limite de profondeur ; liste les exécutables sans résultat). Fait pour le périmètre des CD 27 à 40 (282 archives) : seul le CD 36 cachait de vraies démos (`ms98/demo.zip`, `tg98/demo.zip` : 16 exécutables lancés, 12 retenus ; sinnsyk, mtest, insane réglés par profil). Les autres cas sont des extenders, des visionneuses (`look.com`, `*nfo.exe`), la pub connue `#pitrlz#.exe` et CLEANER (cas connu). Restent à regarder : `MRT-NKP.ZIP` → `inits.exe` (CD 29), `3_ARISE.ZIP` → `first.exe` (CD 33), `ONC.ZIP` → `gato8.com` (CD 33). À faire : relancer l'audit avec `--all` (archives HORS périmètre des CD 27 à 40, qui peuvent cacher des démos) puis les CD 41 et suivants ; ajouter une règle `~` (docs/scope-cd.txt) pour chaque doublon trouvé.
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
  (calcul, 99 % pendant 900 s), `am98/IN64.zip` → `2pi/2pikpeos.exe` (calcul, 75 %) et `prx_life` (boucle d'INT 06h : un défaut, pas une vraie charge).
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
