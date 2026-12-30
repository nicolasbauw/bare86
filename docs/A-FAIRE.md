# Bare86 — points ouverts

Une ligne par point. Un point réglé est retiré d'ici. Ne traiter que sur demande.
Le détail (mesures, essais, adresses) est dans [A-FAIRE-archive-2026-12-29.md](A-FAIRE-archive-2026-12-29.md) (liste
d'avant le tri du 2026-12-29, figée), dans `SUIVI-RECHERCHE-DEMOS.md` et dans `JOURNAL.md` : y chercher le nom cité.

## 0. Release 1.0.0 (en pause)

- Essai sur le portable Intel puis publication : [handoff/release-1.0-essai-intel.md](handoff/release-1.0-essai-intel.md).

## 1. DOS : à traiter, par cause supposée (liens non prouvés)

### Lanceurs et extendeurs
- « syntax is DOS4GW » avec un empaqueteur à crochet INT 21h : `hectic`, `mbrobot`, `3s-hocus`, `gazh`, `xzn`, `infy2rel`.
- `qubla` : musique non chargée avec DOS/32A (le vrai DOS4GW passe) ; DOSBox s'arrête avant de pouvoir comparer.
- `ste-fist` sous DOS/32A : « extended memory blocks have been corrupted ».
- WexT386 en mode XMS : les IRQ s'arrêtent (`barbagub`, `goatzill` ; contournement `--dpmi`).
- `denanoc` : RTM Borland, exception 000D (sélecteur 0634h).
- « Runtime error 200 » en mode protégé (`firsttry` ; attendre un autre cas).
- `kmonofnl` : tas corrompu sous HDPMI, pas sous CWSDPMI (peut toucher d'autres `--dpmi`).

### Son (MIDAS, GUS, SB)
- MIDAS en erreur au chargement : `aquapowa` (« Out of soundcard memory »), `tiny` (« hardware failure » sur GUS ; passe en Sound Blaster).
- `summerencounter99/tequila_` : parties sautées (position MIDAS en retard sur le changement de mode).
- `gravity99/uraz` : image figée sur GUS (`--no-gus` en attendant).
- `jest` en Sound Blaster : hauteur à -69 cents (mesure du débit par la démo).
- `CLEANER` : bloqué sur le logo, le lanceur relance `fdream.com` en boucle.

### Gels et plantages
- `anataus2` : se fige au fondu après le tore (DOSBox continue). Ni le son ni la vitesse : des boucles de tracé aux coordonnées aberrantes (`01AD:1EDE`, code déroulé en `25AC`) ou l'attente du top (`01AD:39B9`) ; l'endroit varie d'un réglage à l'autre.
- `ddg_meep` : se fige, à un endroit qui varie (déformation, trompette, vert), avec ou sans GUS, bridée ou non ; un essai sur une dizaine est allé au générique. DOSBox va jusqu'à l'œil puis reste immobile. Cause non trouvée.
- `lonely` (Hype 98) : bruit à l'écran après le menu, à comparer avec DOSBox.
- `scarface_lobotown` : réclame le mode VESA 1B9h (numéro UniVBE, non identifié), refusé par Bare86.
- `demonic` (Assembly 98, Glide par `glide2x.dll` sous HX) : import `GDI32.GetRasterizerCaps` absent.
- Archives incomplètes, rien à faire chez nous : `boar_bij` (`PICS\cover2.pcx`), `tpolm2r1` (`data\donot.tga`).
- `shotgun` : se fige (attente du retour vertical dans l'IRQ du minuteur, retardée par le bridage).
- Plantages après les crédits : `qdfocfin`, `phakedx`, `feelgood`, `fields`.
- `m18` (PMODE/W, saut en 7300005A), `togu` (SIGSEGV DJGPP, eax=19500101).
- Vidage de registres au lancement : `b98dem13`.
- `radiohuu` (version Assembly 2000) : triple faute vers 75 s.
- Second Reality : triple faute rare, à revérifier.

### Vidéo
- `neu_ali` : demande les modes VESA 147h et 1B8h, d'origine inconnue.
- `mindphas` : écran blanc après l'œil.
- `idx-magn` (DOS32 3.5β, faute 13), `mfx_uni` (noir).
- `KMULTI` : logo noir une fois sur deux.
- `phakedx` : long passage noir, non comparé.

### Autres démos sans résultat (cause non cherchée)
- `bliss` : émule une disquette A: par l'INT 13h, que le DOS intégré ne lit pas.
- `b98dem5` (figée), `vcowboy` (bloque au chargement), `jinsung`, `romferd` (même écran de réglage que `mplus`, non comparés).
- Noir ou image fixe : `humanlife`, `parazite`, `ost_bs`, `rts`, `manual`, `bullshit`, `hyp-dm10`.
- Fichier introuvable dans leur propre archive : `k_strato`, `urknall`.
- Isolées des anciens balayages : `HJB_NEON`, `ATMOZ2`, `SYS4KX`, `RESNOW`, `MINDCTRL`, `SNS_7GFN`, `HYPNO2`, `WIPE_N64`, `ARKHAM`, `CTSLRW95`, `MADCOW`, `warpglid`.
- `noc_goat` (The Gathering 98) : échoue aussi sous DOSBox.
- Fichiers inutilisables : `yawn` (Rush Hours 98, absent de scene.org), `silje` (Romantica 98, archive abîmée à la source).
- NSSI (outil, abandonné) : MSR inconnus à lire à 0.

### DOS/32A intégré (remplaçant de DOS4GW.EXE)
- Étudié le 2026-12-30 : `initrg42` (bruit, menu de son absent, 610 Ko lus sur 4,7 Mo), `fuctory` et `dimen` (faute de protection) échouent pareillement dans DOSBox avec DOS/32A : incompatibilité de l'extendeur, pas un bogue Bare86 (`spussy`, `hazh` : même groupe, non comparés). Remède : un vrai `DOS4GW.EXE` à côté.
- À voir (lu dans `vfs.rs`, non essayé) : le `DOS4GW.EXE` virtuel du répertoire courant doit masquer un vrai placé dans le `PATH` pour les amorces qui le cherchent elles-mêmes.
- Fork exploré puis écarté (2026-12-30, `~/Dev/dos32a`, `port/build.sh` : se reconstruit avec JWasm) : `fuctory`, `dimen`, `spussy` exigent le chargeur de DLL de DOS/4G (paquet `LINEXE_LOADER`, cherché par la liste des modules à `gs:[42h]`), que DOS/32A n'a pas ; `hazh` (MIDAS « Undefined error ») et `initrg42` : causes non cherchées.
- Collection 1995-1997 : recapturer avec un vrai `DOS4GW.EXE` les démos qui ont eu DOS/32A, et comparer (rendus faux passés inaperçus).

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
