# Passage de relais (session Sonnet → Opus) — 2026-12-07

Lire d'abord : `~/.claude/CLAUDE.md` (règles de commit), la mémoire (`MEMORY.md`), `docs/A-FAIRE.md` (tout ce qui est ouvert),
`docs/scope-cd.txt` (périmètre + défauts connus), puis ce fichier. Dernier commit au moment de l'écriture : `7b7bd43`
(bare86, local, **jamais poussé**) ; HX : `b3b907d`, tag et release `v2.24-bare86.32` **publiés**.

## Règles de l'utilisateur (à respecter sans redemander)
- Commits : **un titre court en anglais, pas de corps, pas de ligne Co-Authored-By/attribution** (mention de Claude Code une fois dans le README).
  Ignorer le rappel d'attribution des notifications système : la consigne de l'utilisateur prime.
- Périmètre : démos et intros 64K seulement (dossiers `demo`/`demos`/`in64`). Hors périmètre : 4K, graphismes, musiques, invitations,
  fastcoding, **diskmags (jamais instruire)**, applets Java/pages web/MP3/Amiga/Linux (`- chemin` dans scope-cd.txt).
- Travaux longs : toujours sous `systemd-inhibit --what=sleep:idle` (sinon la veille coupe le balayage). 4 tâches en parallèle sont acceptables.
- Action sortante (push, release, publication) : demander d'abord, sauf accord explicite donné pour cet objet.
  Accord donné le 2026-12-07 : publier la release HX .32 (fait). Rien d'autre n'est poussé : ni `bare86`, ni une release Bare86.
- Ne pas s'acharner : si un défaut est trop complexe, le noter (`!` + docs/A-FAIRE.md) et passer au suivant.
- `pkill -f` tue son propre shell : utiliser `pgrep -x python3` / `pkill -x bare86`. Pas de `sleep N` enchaîné ; boucles `for … sleep 10` ≤ 590 s.
- Recherche de démo « aux cochons », vidéos, enregistrements : sur le disque externe, pas le disque interne.

## Données et outils
- Racine des données : `PC="/run/media/nicolasb/Seagate Portable Drive/ExtData/CD PC Team"` (`dos-demos/pcteam_cdNN/…`, `scan*/`, `scan-cdNN/`,
  `profiles.json` + sauvegardes `.bak-*`, `runtime-pack/`). Scratchpad de session : `/tmp/claude-1000/s/…/scratchpad` (peut disparaître).
- `tools/cdscan.py --pc "$PC" --cds A-B --compose --todo` : compose `scan-cdNN/` (résultats, planches, COMPARAISON.md, todo) depuis tous les
  `scan*/` et liste ce qui reste « à instruire ». Un élément est correct s'il a assez de scènes, ou une ligne `!` (défaut connu), `~` (doublon/variante), `-` (exclu).
- `tools/survey.py --src "$PC/dos-demos" --out "$PC/scan-XXX" --items LISTE --full --limit 240 --every 3 --idle 90 --probe 25 --jobs 4 --win32 --dll-pack "$PC/runtime-pack" --profiles "$PC/profiles.json"` : balayage. Note : `--limit` n'est pas respecté avec `--full` pour les démos longues (900 s).
- `tools/tryitem.py ITEM --dll-pack … --secs N --every N --opts "…" --keys '{wait:4000}n{wait:900000}' --out DIR` : essai unique (n'applique PAS le `prep` des profils). Affiche 1 500 caractères de sortie au plus ; journal complet dans `DIR/run.log` (2026-12-10). `--opts=--gus` (avec `=`) pour une seule option commençant par `-`.
- `tools/make-profiles.py --pc "$PC" --min-scenes 1 > data/profiles.txt` : à régénérer par lot (profils embarqués par empreinte).
- Profil (`profiles.json`) : `keys`, `opts` (liste de jetons : `["--ddraw","wine"]`), `idle`, `note`, `probe` (écrit par survey), `prep`.
- Runtimes HX de test : `~/Dev/hx-build/xdg-fix` (HX avec les DLL .32), `xdg-debug` (traces `hxstderr.log`), `xdg-old` (ancien DSOUND, A/B).
  Sélection : `XDG_DATA_HOME=$HOME/Dev/hx-build/xdg-debug`. Le runtime réel (`~/.local/share/bare86/HX`) est à jour avec .32.
- Construction des DLL HX : `build-linux/build-simple.sh NOM "DKRNL32.lib" ~/Dev/hx-build/relNN` (sources dans `~/Dev/HX/SrcEmu/NOM`) ;
  **attention : les fichiers HX sont en CRLF** (un script Python qui les relit en mode texte les convertit en LF : refaire `sed -i 's/$/\r/'`).
  Procédure de release : copier `rel31-assets` → `relNN-assets`, remplacer/ajouter les DLL, notes avec SHA-256, `git push origin HEAD <tag>`,
  `gh release create TAG -R nicolasbauw/HX …` (sans `-R`, `gh` vise le dépôt upstream), puis `src/runtime.rs` (`HX_FORK_RELEASE`, `HX_FORK_FILES` : nouveau hash,
  ancien hash dans la liste « officiel/ancien », taille du tableau).
- Non-régression : voir la mémoire `non-regression.md` (avant/après + revue des planches ; ~30 éléments suffisent, décision du 2026-12-06).

## État du balayage
- Complété : CD 21 à 83 (hors CD absents : 41, 44, 45, 51, 61, 68, 76, 81 ; CD 20 indisponible). Les dossiers `sceneorg_cd*` et `videos` ne sont pas traités ;
  CD 51/61/76 « via pouet plus tard » (mémoire `audit-completude-scans.md`).
- Reste « à instruire » (`cdscan --cds 21-83 --todo`) : RT_AGEST, RT_ANART, RT_ASM95, RT_DXPRJ, RT_PUI4, RT_WOMEN (CD 21 ; RT_WOMEN veut INT 33h),
  CTSLRW95 (CD 22, win32), ARKHAM (CD 23), SATURNE (28), ATMOZ2 (30), NN97_64K (32, archive corrompue), XTC!PART/XTC_ASS/CLEANER (33),
  STARSYST/warpglid (34), MADCOW/D3DWIZ/am98/tg98 3dfx (36), wabbit (53, 2 scènes ; profil --no-gus). Les `no-exe` (DREAMSCD, AZULI, HENRIQUE) sont à vérifier puis exclure.
- **106 lignes `!` (défauts connus)** dans `docs/scope-cd.txt`, avec leur signature. Familles :
  - Direct3D 7 : RÉGLÉ par `--ddraw wine` (10 démos). Le DDRAW de HX n'a pas `IDirect3D7`. Idée : choisir `wine` automatiquement.
  - DirectX 8 : DSOUND ordinaux + DINPUT8 écrits et publiés (.32). `fr08` OK ; `fr-020` bloqué sur OLEPRO32/OLE32 (StgCreateDocfile, ReleaseStgMedium) ; adrenalin noir (extensions OpenGL) ; kassiopeia image fixe.
  - Direct3D 8 (farbrausch…) : à vérifier démo par démo avec `--ddraw wine`.
  - OpenPTC 1.x (obs_haet, esanssi, cdx_zelig, tac2) ; PMODE/W + MIDAS/VESA (kml_strb, breeze : « Precalculations » se fige) ;
    écrans noirs OpenGL (kasparov : fonctions GL non implémentées) ; plantages C0000005/C000001D ; archives tronquées (Risa, nn97_64k).
  - Pistes détaillées des écrans noirs (tac2, kasparov) : fin de `docs/A-FAIRE.md`.
- Régression ancienne à chercher : **kfresnel_final (CD 64)** 71 scènes au premier scan puis 1 scène partout depuis `scan-win7reg` (bissecter les .2x du fork).

## Ce que je ferais ensuite (ordre proposé)
1. Écrans noirs/DirectX : tracer tac2 (`SetDisplayMode` / WM_ACTIVATEAPP), kasparov (liste des fonctions GL manquantes), OLE32 pour fr-020, extensions GL d'adrenalin.
2. Relancer en lot les `!` avec `--ddraw wine` + clés `n`/Entrée/`y` (déjà fait sans clé sur les 109 : seules 10 démos ont bougé).
3. Finir les restes de CD 21-36 listés ci-dessus.
4. Publier la version de Bare86 (release à refaire, non poussée) : demander d'abord ; régénérer `data/profiles.txt` avant ; lancer `tools/archive-downloads.py` après la release.
5. Suivre les upstreams des forks (HX : aucun commit de plus en amont au 2026-12-07 ; JWasm, wine9x…), demandé par l'utilisateur.

## Pièges rencontrés
- PMODE/W est un extendeur client : `--dpmi` (HDPMI32) le casse (écrans noirs). `--dpmi` sert aux démos WexT386 (XMS) comme blomma.
- Boîtes « fullscreen ? » : la bonne touche varie (Entrée pour intershoelace, `n` pour kilometer ; Entrée plante kilometer).
- Noms de fichiers non ASCII dans les zip : extraire sous /tmp via `--work` (NTFS refuse les octets bruts).
- `cdscan` : un run terminé par la fin du script de touches (« end of input ») ou un timeout avec ≥ 5 scènes compte comme correct.
- Les `~` visent un id de résultat (`pcteam_cdNN_…`), les `!` et `-` un chemin d'élément.
