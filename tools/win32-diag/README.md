# Outils de diagnostic des démos Win32 sous HX (2026-11-25)

Écrits pendant la session du 2026-11-25 ; scripts jetables, mais ils ont servi à établir les causes.

- `winprobe.py` : lance chaque élément (zip ou dossier) dans un dossier temporaire avec un clavier scripté, 6 en parallèle, et note les messages de HX
  (`DPMILD32:`, `dkrnl32:`, exceptions), la luminosité de l'écran final et si la limite de temps a été atteinte. Variables : `BARE` (binaire), `PACK` (DLL à copier),
  `KEYS` (clavier). Arguments : `SCRATCH LISTE.txt SORTIE.jsonl`. Piège : sans touche l'élément reste en attente ; une touche peut le faire quitter (et planter à la décharge d'une DLL).
- `win_imports.py` : DLL importées par l'exécutable de chaque élément, par groupe de résultats (lit `results.jsonl` et le diagnostic).
- `hx_rebase.py` : rebase des DLL de HX (relocations appliquées, bases 0x60000000 + 4 Mo × n, signature `PX` de DKRNL32 comprise), pour libérer 0x10000000 avec `DPMILDR=1024`.
- `dpmi_alloc_test.c`, `loadlib_test.c` : petits programmes Win32 (clang `--target=i686-pc-windows-msvc`, sans bibliothèque C) : `INT 31h AX=0504h` à une adresse donnée ; `LoadLibraryExA` et adresse obtenue.
- `dpmi_client32.S` : client DPMI 32 bits en `.COM` (GNU as) : même appel `0504h` depuis un segment 16 bits, comme le chargeur de HX. À lancer avec `--dpmi`.

## Runtime de débogage de HX (2026-12-06) : DDRAW et DUSER32 tracées

`tools/hx-build/make-debug-runtime.sh` reconstruit tout, hors `/tmp` (défaut `~/Dev/hx-build`, variable `HX_BUILD`) : JWasm, JWlink, HXDEV,
`DDDRAW.DLL` et `DUSER32.DLL` compilées avec `-D_DEBUG` (chaque appel et son code retour dans `hxstderr.log` du dossier du programme), et un
répertoire de données de remplacement `$HX_BUILD/xdg-debug` (liens vers l'installation ordinaire, sauf ces deux DLL). Usage :

    XDG_DATA_HOME=~/Dev/hx-build/xdg-debug  target/release/bare86 --dpmi … programme.exe ; lire hxstderr.log

(`tryitem.py` passe l'environnement : `XDG_DATA_HOME=… python3 tools/tryitem.py …`). Contrôle : `luminance` (CD 55) écrit `DirectDrawCreate(…)=00000000`.
Si `hxstderr.log` reste vide, le programme n'a pas encore appelé DirectDraw : le problème est avant.
Point d'arrêt sur une instruction fautive : `BARE86_HWBP=adresse_linéaire` + `--debug` (commandes `g`, `r`, `ul32`, `dl`).
Sources attendues : `~/Dev/HX` (le fork) ; Open Watcom (`WATCOM=~/Dev/open-watcom-v2/rel`) pour `wrc` (ressources de DUSER32).
Les anciens scripts de ce dossier citent des chemins `/tmp/claude-1000/…` (jetables) : ne pas s'y fier.
