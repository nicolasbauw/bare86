# Bare86 — points ouverts

Une ligne par point. Un point réglé est retiré d'ici. Ne traiter que sur demande.
Le détail (mesures, essais, adresses) est dans [A-FAIRE-archive-2026-12-29.md](A-FAIRE-archive-2026-12-29.md) (liste
d'avant le tri du 2026-12-29, figée), dans `SUIVI-RECHERCHE-DEMOS.md` et dans `JOURNAL.md` : y chercher le nom cité.

## 0. Release 1.0.0 (en pause)

- Essai sur le portable Intel puis publication : [handoff/release-1.0-essai-intel.md](handoff/release-1.0-essai-intel.md).

## 1. DOS : à traiter, par cause supposée (liens non prouvés)

### Lanceurs et extendeurs
- Amorce Watcom et `dos4gw.exe` du dossier courant (réglé le 2026-12-30, Bare86 pose `DOS4GPATH`) : restent `b98dem13` (pile d'interruption 08h saturée avec DOS4GW, faute sous DOS/32A) et `humanlife` (noir après la bannière).
- `denanoc` (exige MMX), laissée le 2026-12-30 : le lecteur S3M de MIDAS appelle le pilote de son par un pointeur invalide (`call far [gs:si+5Eh]`, segment 4 en 13F4h ; sélecteur 0734h en SB16, 0634h en GUS ; « Runtime error 216 » en SB Pro). Cause du pointeur non cherchée ; sous DOSBox (MMX), blocage en mode texte. Même échec sous 86Box (2026-12-31).
- « Runtime error 200 » en mode protégé (`firsttry` ; attendre un autre cas).

### Son (MIDAS, GUS, SB)
- `summerencounter99/tequila_` : parties sautées (position MIDAS en retard sur le changement de mode).
- `jest` en Sound Blaster : hauteur à -69 cents (mesure du débit par la démo).
- `CLEANER` : bloqué sur le logo, le lanceur relance `fdream.com` en boucle.

### Gels et plantages
- `anataus2` : se fige au fondu après le tore (DOSBox continue). Ni le son ni la vitesse : des boucles de tracé aux coordonnées aberrantes (`01AD:1EDE`, code déroulé en `25AC`) ou l'attente du top (`01AD:39B9`) ; l'endroit varie d'un réglage à l'autre.
- `ddg_meep` : se fige, à un endroit qui varie (déformation, trompette, vert), avec ou sans GUS, bridée ou non ; un essai sur une dizaine est allé au générique. DOSBox va jusqu'à l'œil puis reste immobile. Cause non trouvée.
- `lonely` (Hype 98) : capturée avec `--dpmi` ; sans lui, bruit sans fin avec la GUS alors que DOSBox réussit. Cause approchée dans le suivi (IF=0 après VBE 4F00h) ; reste à savoir ce qui rétablit IF sous DOSBox.
- `bigmista` (1996) : GUS, faute de page après le logo (marche jusqu'au logo avec la Sound Blaster, puis reste figée) ; DOSBox quitte aussi (« attempt to free not allocated block ») (2026-12-30). Même échec sous 86Box (2026-12-31).
- `a_innu` (1996) : noire après « partying », comme sous DOSBox (2026-12-30). Sous QEMU (FreeDOS, GUS) : même noir après les questions GUS, port, IRQ, DMA (2026-12-31). Même échec sous 86Box (2026-12-31).
- `voodka` (1996) : instruction invalide après le chargement (noire avec `--dpmi`) ; ne démarre pas non plus sous DOSBox (2026-12-30). Sous QEMU, instruction invalide aussi, avec Jemm386 comme sans aucun pilote. Même échec sous 86Box (2026-12-31).
- `elf_why` (1996) : des carrés de bruit jaune, coupés en deux, vers la 46e seconde (début du générique) ; DOSBox en montre aussi, mais en deux carrés à côté du « e », là où le nôtre couvre presque tout l'écran (2026-12-31, cause non cherchée).
- `demonic` (Assembly 98, Glide par `glide2x.dll` sous HX) : import `GDI32.GetRasterizerCaps` absent.
- Archives incomplètes, retirées de la collection le 2026-12-31 : `boar_bij` (`PICS\cover2.pcx`), `tpolm2r1` (`data\donot.tga`) ; `flight` (abîmé) aussi.
- `shotgun` : se fige par intermittence (attente du retour vertical dans l'IRQ du minuteur, retardée par le bridage) ; la capture de la collection est complète.
- `qdfocfin` (PMODE/W) : joue en entier, puis `InternalError` à la sortie (CS=0008, saut dans le vide).
- `feelgood` : joue en entier, puis instruction invalide pendant sa sortie (EMS rendue, vecteurs rétablis, mode texte, saut en 11CE:6023). Sous DOSBox elle reste sur l'écran uni final, même après Échap (2026-12-31).
- `togu` : SIGSEGV DJGPP (eax=19500101) après l'écran de son, au même endroit sous DOSBox (2026-12-30). `m18` retirée : `M18.EXE` est abîmé dans l'archive de scene.org. Sous QEMU, même SIGSEGV (même adresse). Même échec sous 86Box (2026-12-31).
- `radiohuu` (version Assembly 2000) : triple faute vers 75 s.
- Second Reality : triple faute rare, à revérifier.

### Vidéo
- `neu_ali` : dessine dans la mémoire texte, comme sous DOSBox ; accepter les modes 147h et 1B8h ne change rien et aucun appel VESA n'est tracé (2026-12-30). Même échec sous 86Box (2026-12-31).
- `mindphas` : avec la GUS en 220h (en 240h, écran blanc après l'œil) elle avance jusqu'après la planète, puis instruction invalide répétée (INT 06h, 2026-12-31).
- `idx-magn` (DOS32 3.5β, faute 13), `mfx_uni` (noir).
- `KMULTI` : logo noir une fois sur deux.
- `phakedx` : va au bout à 25 MIPS (2026-12-31). Parties 3D (« PHONG », « GOURAUD »…) noires chez nous, sous QEMU et sous 86Box (Pentium 133, S3, vrai BIOS) : sans doute la démo ou une carte précise. Les particules après « BUMP-MAPPING » durent une vingtaine de secondes sous 86Box, quelques secondes chez nous, et manquent à la capture de la collection.

### Autres démos sans résultat (cause non cherchée)
- `shm2` : la partie en fichier batch se déroule, mais l'intro qui la précède annonce « sound initialization ... failed! » (cause non cherchée).
- `bliss` : émule une disquette A: par l'INT 13h, que le DOS intégré ne lit pas.
- `vcowboy` (programme Windows, non comparable sous DOS), `romferd` (instruction invalide sous 86Box aussi), `noc_goat` (quitte aussitôt sous 86Box aussi) (2026-12-31). `b98dem5` marche chez nous : sa capture s'était arrêtée après la première image.
- Fichier introuvable dans leur propre archive : `urknall`.
- Isolées des anciens balayages : `HJB_NEON`, `ATMOZ2`, `SYS4KX`, `RESNOW`, `MINDCTRL`, `SNS_7GFN`, `HYPNO2`, `WIPE_N64`, `ARKHAM`, `CTSLRW95`, `MADCOW`, `warpglid`.
- `noc_goat` (The Gathering 98) : échoue aussi sous DOSBox.
- Fichiers inutilisables : `yawn` (Rush Hours 98), `silje`, `ost_bs`, `m18` (Romantica 98) : archives abîmées sur scene.org même, sans autre copie sur Demozoo (2026-12-30). Captures retirées du scan 1998, marquées « écartée » dans l'index.
- Autres archives abîmées à la source, effet non vérifié : `pls_eyes`, `unk_flas` (1996), `shit.arj` (1997), `dfc_boar`, `exs_stef`, `snqbaard` (1998).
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
- `cosmic` (Evoke 98, Direct3D 5) : aplats gris (couleur des sommets seule). Les textures sont créées et envoyées à OpenGL avec leur contenu (code INLINE `40Ah` de la trace) : chercher à l'application (état des étages, texture incomplète, coordonnées).
- `addlib2` : SIGSEGV dans Mesa (ne pas forcer `GALLIUM_THREAD=0`).
- `neveragain` trop rapide ; `flush` (exception vers 86 s) ; `rzr-fn2` (triple faute intermittente).
- Boîtes d'erreur ou écran noir : `engine_goes_bananas`, `kapital`, `superstar`, `604` (D3DRM, erreur 87), `shapes`, `warpglid`, Venom 3dfx.
- Direct3D 7 en fenêtre à repasser (correctif `CombineRgn`) ; `CombineRgn` sans DIFF ni XOR.
- `adrenalin`, `fr-020`, `lbt` : quittent sans image (à revérifier).

### Médias
- DivX par DirectShow ou lecteur propre : non traité ; `ffmpeg` requis pour l'AVI, à documenter dans le README.
- Muettes : `TRANSCEN`, `ascii4ever_by_antoche`, `cnf-style`, `epi-ra10`, `ffwd_by_moppi`, `naturesuxx`, `konputer`, `land300k` (MIDI).
- Son à vérifier à l'écoute : `china`, `herbst77`, `kml_strb`, `breeze`, `mushca`.

### Fenêtres, boîtes de dialogue, système
- Fenêtres de réglages grises ou non dessinées : `oror-faded`, `metropol_final`, `obs_blee`, `obs_ray`, `vcowboy`, lanceurs du CD 61.
- `illusion`, `stoerfall_ost` (intros 4K) ; boucle de #GP par le stub des IRQ 4/5 non détectée.
- Sorties ou plantages non élucidés : `plastorama2000`, `lunix-leitmotiv`, `pavit-paradisio`, `anti`, `destroy`, `flo`, `flt-r0x`, `sprite`, `3s-money`, `anonymou`, `pilsdemo`, `gods`, `n_squeezed`, `shit`, `japotek-mylove`.
- `ana_ana`, `trial_error`, `scorpion`, `cocoon_rapsody` (registre à la main), `p` (bandes noires), `noexit` (lanceur à 0,5 cœur).
- DLL absentes : `msvcp50`, `msvcrt40`, `mfc40`, `dplayx`, `glide3x`, `RPCRT4`, `uiconsoles`, `ijl15` (licence), Glide (`demonic_`).
- Branche Bare86 `longname-search` non fusionnée (demande une non-régression DOS).
- Limites du fork : handles 16 bits, `WM_QUIT` trop tôt, `DrawIcon` vide, VBO qui change d'adresse.
- Upstreams : essayer les PR wine9x (#23, #29, #30) ; suivre HX et JWasm.

## 4. Collection et outils

- Collection demoscene : balayage manuel de 1998 par l'utilisateur, puis 1999 et 2000.
- Démos Win32 des CD 71-83 « noir » ou « peu de scènes » (176) non classées par cause.
- Démos Win32 à une scène du CD 51 (23).
- `scan-win-complet` à reprendre à partir du CD 36 ; `nested-audit.py --cds 53-83` après la complétion Win32.
- Lancer chaque exécutable des archives à plusieurs ; dépaqueter les archives imbriquées classées hors sujet.
- Vérifications CD 37 à 40 et cas « à confirmer » de `scope-cd.txt`.
- Reporter les profils (`data/profiles.txt`, sans écraser par `make-profiles.py`).
- CLIP + OCR ; catalogue et site de captures (non décidé) ; seconde phase d'optimisation CPU.

## 5. Démo aux cochons (close), archives à retrouver, idées

- Archives corrompues ou tronquées à chercher ailleurs : `PHOENKY`, `NN97_64K`, `kohtuu_b`, `f_-_by_painkillers`, `flop`.
- CD manquants : 24 à 26, 2003-2004.
- Idées : `--cpu`, `--cores`, IPX, image « PC fin 90 », S3/PCI, Voodoo ; traduction des messages, crates.io, lanceur en vraie fenêtre.
