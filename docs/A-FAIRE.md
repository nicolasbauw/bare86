# Bare86 — points ouverts

Une ligne par point. Un point réglé est retiré d'ici. Ne traiter que sur demande.
Le détail (mesures, essais, adresses) est dans [A-FAIRE-archive-2026-12-29.md](A-FAIRE-archive-2026-12-29.md) (liste
d'avant le tri du 2026-12-29, figée), dans `SUIVI-RECHERCHE-DEMOS.md` et dans `JOURNAL.md` : y chercher le nom cité.

## 0. Release 1.0.0 (en pause)

- Essai sur le portable Intel puis publication : [handoff/release-1.0-essai-intel.md](handoff/release-1.0-essai-intel.md).

## 1. DOS : à traiter, par cause supposée (liens non prouvés)

### Lanceurs et extendeurs
- « Runtime error 200 » en mode protégé (`firsttry` ; attendre un autre cas).

### Son (MIDAS, GUS, SB)
- `summerencounter99/tequila_` : parties sautées (position MIDAS en retard sur le changement de mode).
- `jest` en Sound Blaster : hauteur à -69 cents (mesure du débit par la démo).
- `CLEANER` : bloqué sur le logo, le lanceur relance `fdream.com` en boucle.

### Gels et plantages
- `demonic` (Assembly 98, programme Visual Basic 5 + OpenGL 3Dfx sur notre Glide) : `GetRasterizerCaps` (GDI32) et 26 fonctions d'USER32 ajoutées dans `~/Dev/HX` (non publié, 2026-12-31). Restent pour `MSVBVM50` : 7 fonctions de tracé GDI32, 70 d'OLE32, 68 d'OLEAUT32 (les DLL de HX sont minimales) : il faudrait un vrai OLE, chantier à décider.
- Second Reality : triple faute rare, à revérifier.
- `shotgun` (Abduction 1995) : se fige ou plante encore (INT 06h en boucle, entre 44 s et la fin), malgré le correctif du 2026-12-31 (3051a39). Mesuré le 2027-01-02. Figée dans les 45 premières secondes : 5 fois sur 42 avant 81df020, 8 sur 42 avec c4efe00 (4 sur 30 chacun dans la série la plus longue). Avec `survey.py` (`--no-realtime`), plantages : 1 sur 4 avant 81df020, 1 sur 6 avec 81df020, 1 sur 12 avec fef27f9, 11 sur 16 avec c4efe00, mais très inégal d'une série à l'autre (9 sur 10, puis 2 sur 6 contre 1 sur 6 pour fef27f9 côte à côte). Un effet de c4efe00 n'est ni prouvé ni exclu ; l'état du PC (session utilisée ou verrouillée) est une piste non vérifiée. Comparer seulement des versions lancées en même temps. La capture de la collection (2026-12-28) est complète.

### Vidéo
- **HX : version à recompiler et à publier** (versions groupées, décision du 2027-01-02) : fonctions de `demonic` (43508cb), verrou du chargeur (point 92, `ffwd_by_moppi`), région des fenêtres (point 93, `Venom 3dfx`), fichiers MIDI par MCI et changements d'instrument (point 94, `CTSLRW95`, `land300k`, 9d7f8a9), deux sorties DirectSound (point 95, `epi-ra10`, `konputer`, af6791b). La .67 déjà compilée (`~/Dev/hx-build/rel67-assets`) n'a pas les points 94 à 98 (96 : `vortex`, `labil`, `rushhour`…) : tout recompiler, ajouter le nouveau `DPLAYX.DLL` au lot (sources : 51fc21f) et retirer `dplayx.dll` du `runtime-pack` du Seagate. Le runtime installé reste en .66. Point 97 : lecture DirectShow construite à la main (`outerspace`). Point 98 : décodeurs ACM, MP3/WAV par MCI, DirectInput 8 par COM, images à l’envers, liste des modules du chargeur (**`DPMILD32.EXE` à recompiler aussi**), alignement de `VirtualAlloc`.
- **`122-vpitrod` (CD 61)** : la musique saute parfois ; vu seulement machine chargée (bloc DMA de 8 Ko rejoué), pas au calme (sans écran réel). La musique finit 8 s avant la démo, à 450 comme à 1000 MIPS (216 s contre 224) : sans doute d'origine, à confirmer par une vidéo.
- `phakedx` : va au bout à 25 MIPS (2026-12-31). Parties 3D (« PHONG », « GOURAUD »…) noires chez nous, sous QEMU et sous 86Box (Pentium 133, S3, vrai BIOS) : sans doute la démo ou une carte précise. Les particules après « BUMP-MAPPING » durent une vingtaine de secondes sous 86Box, quelques secondes chez nous, et manquent à la capture de la collection.

### Autres démos sans résultat (cause non cherchée)
- `vcowboy` : programme Windows, non comparable sous DOS.
- Fichiers inutilisables : `yawn` (Rush Hours 98), `silje`, `ost_bs`, `m18` (Romantica 98) : archives abîmées sur scene.org même, sans autre copie sur Demozoo (2026-12-30). Captures retirées du scan 1998, marquées « écartée » dans l'index.
- Autres archives abîmées à la source, effet non vérifié : `pls_eyes`, `unk_flas` (1996), `shit.arj` (1997), `dfc_boar`, `exs_stef`, `snqbaard` (1998). `pls_eyes`, `unk_flas`, `dfc_boar` et `snqbaard` tournent quand même : conservées (décision du 2027-01-02).
- NSSI (outil, abandonné) : MSR inconnus à lire à 0.

### DOS/32A intégré (remplaçant de DOS4GW.EXE)
- Étudié le 2026-12-30 : `initrg42` (bruit, menu de son absent, 610 Ko lus sur 4,7 Mo), `fuctory` et `dimen` (faute de protection) échouent pareillement dans DOSBox avec DOS/32A : incompatibilité de l'extendeur, pas un bogue Bare86 (`spussy`, `hazh` : même groupe, non comparés). Remède : un vrai `DOS4GW.EXE` à côté.
- Fork exploré puis écarté (2026-12-30, `~/Dev/dos32a`, `port/build.sh` : se reconstruit avec JWasm) : `fuctory`, `dimen`, `spussy` exigent le chargeur de DLL de DOS/4G (paquet `LINEXE_LOADER`, cherché par la liste des modules à `gs:[42h]`), que DOS/32A n'a pas ; `hazh` (MIDAS « Undefined error ») et `initrg42` : causes non cherchées.
- Vrai DOS4GW 1.97 (identique à `bld/redist/dos4gw` d'Open Watcom) : fait tourner `hectic`, `gazh`, `xzn`, `infy2rel`, `3s-hocus`, `mbrobot`, `fuctory`, `dimen`, `spussy`, `qubla`, `twelve` (recapturées le 2026-12-30). Téléchargement par `--install-runtime` depuis Open Watcom écrit le 2026-12-31 (jamais inclus dans Bare86 ; `--dos32a` pour `ft`, `moonwalk`, `spspot`, `gaspode`).
- Fin de projet, « pour la beauté du geste » (question de l'utilisateur, 2026-12-30) : reprendre le fork. Commencer par les écarts sans DLL (musique MIDAS non chargée : `twelve`, `qubla`, `hectic`, `gazh`), puis seulement le chargeur de DLL de DOS/4G. Le vrai DOS4GW 1.97 fait tourner `dimen` et `spussy` (essai du 2026-12-30) : référence pour comparer.
  - Point d'arrêt convenu (2026-12-30) : si le chargeur de DLL s'enlise, s'en tenir à la première étape (écarts sans DLL).
  - Méthode pour le chargeur : DOS4GW 1.97 comme référence. D'abord l'observer en marche (journal des appels, points d'arrêt, mémoire avant et après le chargement d'un module), puis désassembler seulement là où cela ne suffit pas.
  - Limite : comprendre le comportement puis écrire notre propre code, sans rien recopier de DOS4GW (sinon le fork n'est plus libre). Décompilation pour interopérabilité admise sous conditions en Europe ; non vérifié pour notre cas.
- Collection 1995-1998 recomparée avec le vrai `DOS4GW.EXE` (2026-12-31, 88 démos à amorce Watcom) : 79 équivalentes à l'œil ; recapture gardée pour `mir_nvas`, `kmmrvnkk`, `osho`, `m8d_mean`, `kran` (plus complètes). Reculs avec DOS4GW, anciennes captures gardées : `ft` (s'arrête au démarrage), `moonwalk` (rien), `spspot` et `gaspode` (plus courtes). DOS/32A reste donc nécessaire en repli.

## 2. Émulation : vitesse, performance, fiabilité

- Bridage `--mips` pondéré (x87, VRAM) : écarté pour l'instant ; démos à profil de vitesse (`R_TV`, `immort`, `MISG`…).
- `MINDSIEGE` : relief plat entre 190 et 250 MIPS ; `COREDUMP` et `immort` calés avant le correctif du bridage, à revoir à l'œil.
- `--sb pro2` + WINMM de HX en 8 bits : FUSED plante.
- Rendu Glide synchrone : IRQ 0 retardées.
- Instables d'un essai à l'autre : `kfresnel_final`, `kprincefinal`, `ducktrination`, `plastique`, `tings33d`, `bitwise-array`, `history`, `kvasigen`, `taste`.
- `adrenalin` : chargement très lent (un appel hôte par petite lecture).
- Tests : blocage rare d'un test clavier ; `vram_mapping_strategy` intermittent.
- `--video` : réécoute d'`ai-melon-final-v2.mkv` à faire par l'utilisateur.
- FreeDOS : changement de CD à chaud non vu.

## 3. Windows (HX, wine9x) : publiés HX .66 et wine9x .7

À retrier en rejouant les démos : plusieurs points ci-dessous datent de versions anciennes de HX.

### Direct3D, DirectDraw, OpenGL
- **wine9x : publier** (sources poussées jusqu'à 3dfa5b7) : projection de Direct3D 5 (`cosmic`) `FindDevice` au format DirectX 5 (`Venom 3dfx`, avec HX .67) et `WM_ACTIVATE` après un `CreateDevice` plein écran de Direct3D 8/9 (`fr-015`, `kapital`). Le runtime installé ne les a pas encore.
- wine9x : même faille probable pour la projection fixée par les « execute buffers » (Direct3D 3, `executebuffer.c` et `SetMatrix`) ; vue dans le code, aucune démo connue.
- `addlib2` : SIGSEGV dans Mesa (ne pas forcer `GALLIUM_THREAD=0`).
- `neveragain` trop rapide ; `flush` (exception vers 86 s) ; `rzr-fn2` (triple faute intermittente).
- Boîtes d'erreur ou écran noir : `engine_goes_bananas`, `kapital`, `shapes`.
- glide2x : table NCC des fichiers `.3df` YIQ lue sur 64 octets au lieu de 80 (vu dans les sources de Glide) ; format non rendu par l'hôte, aucun programme connu.
- D3DRM : `604` (erreur 87 ; la version `and-604_fixed` va au bout, code de sortie 138) et `f_circ` (Paradox 2001) ; `f_circ` passe son initialisation avec HX .67, mais reste noire.
- Direct3D 7 en fenêtre à repasser (correctif `CombineRgn`) ; `CombineRgn` sans DIFF ni XOR.
- `fr-020` : quitte sans image. `lbt` : à revérifier.

### Médias
- DivX par DirectShow ou lecteur propre : non traité ; `ffmpeg` requis pour l'AVI, à documenter dans le README.
- Son rejoué : `3s-h3o` (CD 56), 5 essais sur 15 (dix démos en même temps), autant avec HX .67 qu'avec le point 94 ; `sprite` (CD 62), presque à chaque essai. Cause non cherchée ; compter d'abord les IRQ 8 (comme `ast-beta`).
- Son à vérifier à l'écoute : `china`, `herbst77`, `kml_strb`, `breeze`, `mushca`.

### Fenêtres, boîtes de dialogue, système
- Fenêtres de réglages grises ou non dessinées : `oror-faded`, `metropol_final`, `obs_blee`, `obs_ray`, `vcowboy`, `naturesuxx` (CD 59 : après Entrée sur « Config not found! »), lanceurs du CD 61.
- `illusion`, `stoerfall_ost` (intros 4K) ; boucle de #GP par le stub des IRQ 4/5 non détectée.
- Sorties ou plantages non élucidés : `plastorama2000`, `lunix-leitmotiv`, `pavit-paradisio`, `anti`, `destroy`, `flo`, `flt-r0x`, `sprite`, `3s-money`, `anonymou`, `pilsdemo`, `gods`, `n_squeezed`, `shit`, `japotek-mylove`.
- `ana_ana`, `trial_error`, `scorpion`, `cocoon_rapsody` (registre à la main), `p` (bandes noires), `noexit` (lanceur à 0,5 cœur).
- DLL absentes : `msvcp50`, `msvcrt40`, `mfc40`, `glide3x`, `uiconsoles`, `ijl15` (licence), Glide (`demonic_`).
- Branche Bare86 `longname-search` non fusionnée (demande une non-régression DOS).
- Limites du fork : handles 16 bits, `WM_QUIT` trop tôt, `DrawIcon` vide, VBO qui change d'adresse.
- Upstreams : essayer les PR wine9x (#23, #29, #30) ; suivre HX et JWasm.

## 4. Collection et outils

- Collection demoscene : balayage manuel de 1998 par l'utilisateur, puis 1999 et 2000.
- **Démos Windows encore bloquées (deux rejeux, 2027-01-02)** : 138 restantes sur 195, avec les points HX 94 à 98 (57 réparées ou recapturées, voir l'archive). Causes relevées :
  - **OpenGL** : `shapes` (CD 73) : `glMapControlPointsNV` (courbes NVIDIA, non annoncées) ; `parallel_nature` (CD 73) : quitte sans message après sa première image.
  - `kwlahcmc` (CD 82) : images noires au hasard parmi les captures, avant comme après les ajouts OpenGL du 2027-01-02.
  - Fonctions absentes de HX : fenêtre de la console (`dd_ttd`, 2 versions), `BeginPath`/`EndPath`/`FillPath`/`StrokePath` (`nttl`), stockage OLE (`evolution`), `VarBstrFrom…` (`karamell`).
  - DLL ou composants absents : `MSVCR70` (`salmiakki`), `MSVCR71` (`luxo_w32`), `glide3x` (`VIRHE`, `radioactivity`), machine Java de Microsoft (`DO_ZEN_B`). `fiaskfix` : réunir avec `fiasko.zip` (`brutal.xm`).
  - Plantages : `cybernet` (dans la copie d'image de `DGDI32`, +2897h), `cf-simple` (`glu32`), `plastkir_final` et `plastisk_kirurgi`, `359dot60`, `konsum`, `centric-64k`, `r02` (pile), `pavit-paradisio` et `em_power` (exceptions Delphi), `dilemma-zero`, `exd-spot`, `frs!54`, `peyote` (la version `patched_for_xp` va au bout), `morjen` (triple faute vers 45 s). `quarantino` : exception après 340 s de démo, peut-être à la sortie.
  - Arrêtées en plein chargement : `toxic_final` (CD 83) : reste sur « LOADING, PLEASE WAIT », même après 9 minutes à 1500 MIPS, cause inconnue ; `woodtower` (slach02, CD 82) : son programme d’installation (AlambikViewer) est un EXE sans relocations que HX ne peut pas charger.
  - `land300k` (CD 61) : plante parfois au démarrage (lecture hors du terrain, `land_ogl.exe`+2894h), 1 fois sur 42 lancements directs, avec le HX d’avant le point 98.
  - `forsaken` (CD 73) : très au ralenti, encore aux crédits d'ouverture après 840 s. `biohazard` (CD 76) : deux logos puis image fixe. `sap-trip` (CD 76) : écran noir, sans son. `monkeys_n_chihuahuas` : rayures. `orion-amour` et `se2ksense_demo` : quittent après l'introduction. `bypass-squarelight` (CD 76) : tourne, mais motifs répétés et longs noirs, à comparer. `bx-0_fix` : « IVS_RAW ERROR: Failed to load file ».
  - Le reste (écran vide ou image fixe) n'est pas classé.
- Démos Win32 des CD 71-83 « noir » ou « peu de scènes » (176) non classées par cause.
- Démos Win32 à une scène du CD 51 (23).
- `scan-win-complet` à reprendre à partir du CD 36 ; `nested-audit.py --cds 53-83` après la complétion Win32.
- Lancer chaque exécutable des archives à plusieurs ; dépaqueter les archives imbriquées classées hors sujet.
- Vérifications CD 37 à 40 et cas « à confirmer » de `scope-cd.txt`.
- CLIP + OCR ; catalogue et site de captures (non décidé) ; seconde phase d'optimisation CPU.

## 5. Démo aux cochons (close), archives à retrouver, idées

- Archives corrompues ou tronquées à chercher ailleurs : `PHOENKY`, `NN97_64K`, `kohtuu_b`, `f_-_by_painkillers`.
- CD manquants : 24 à 26, 2003-2004.
- Idées : `--cpu`, `--cores`, IPX, image « PC fin 90 », S3/PCI, Voodoo ; traduction des messages, crates.io, lanceur en vraie fenêtre.
