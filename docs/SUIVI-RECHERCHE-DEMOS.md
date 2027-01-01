# Démo aux cochons : pistes

**TROUVÉE le 2026-12-12 : AI-MELON (Rage 97, CD 29, `pcteam_cd29/RAGE97/DEMOS/AI-MELON.ZIP`, `ai-melon.exe`).**
Retrouvée par l'utilisateur en parcourant les résultats. Il avait déjà vu les captures ; c'est la musique qui l'a certifiée à 100 %.
Bare86 la fait tourner en entier : `scan-cd29`, 84 captures, 339 s, profil `--mips 200 --gus`. La recherche est close ; la suite de ce document est l'historique.
Idée pour plus tard : une sélection de démos, faite par l'utilisateur, sur une image ou téléchargée depuis scene.org par un script.

## Ce qu'on cherche (souvenirs de l'utilisateur, ~30 ans)
- Démo DOS, pas française, petite (pas une 64k), VGA, pixel art.
- Cochons stylisés ; « don't smoke » écrit sur une image.
- Musique « chip tune » + samples (dont un sample « don't smoke »).
- Pas de « pig » dans le titre (à peu près sûr), fin 90 – début 2000.

## Où on a cherché
Sources : CD PC Team 27 → 63 (sept. 1997 – déc. 2000), section demoscène extraite
dans `/run/media/nicolasb/Seagate Portable Drive/ExtData/CD PC Team/dos-demos/pcteam_cdNN/`
(32 CD ; sans section demoscène : 41, 44, 45, 51, 61). Script : `CD PC Team/fetch_cds.py`.

Fait (2026-11-19), sans résultat :
- Texte (nfo/diz/txt, zips imbriqués) : pig, pork, swine, oink, cochon, porc, schwein, smok…
  → rien de net (« pig » n'apparaît que comme pseudo ou nom de musique).
- Noms d'instruments / octets des modules et exécutables : « don't smoke », oink, piggy…
  → rien de net (fausses pistes : off_by_d.zip, LABEL-SK.ZIP, i_want_t.zip).
- OCR (tesseract, ×3) sur les 4 363 images des archives : seul « smokeSome » (Plastic,
  CD 53), démo Windows, pas la bonne.
- Tri des images VGA par proportion de rose : surtout des visages, aucun cochon.
- Candidats déjà récupérés et écartés par l'utilisateur : `~/Dev/dos-progs/scene/pigs/`
  (flypigz, pig, piglet, pigs, smoke2, smokesome).

## Piste restante : balayage visuel (OUTILS PRÊTS le 2026-11-21, pas encore lancé)
Lancer chaque démo dans bare86 sans fenêtre, capturer des images à intervalles réguliers,
puis regarder des planches (soi-même, et/ou par un modèle de vision local).
- Si on retrouve la démo, l'image « don't smoke » est sans doute dans un fichier de
  données propriétaire ou compressé (invisible aux recherches de texte/OCR sur archives) :
  seul le balayage visuel peut la montrer.

### Ce qui est prêt (dépôt bare86, commits 319246b et 195c3f7)
- `bare86 --shot F.png --shot-every S` : captures `F-SSSS.png` toutes les S secondes.
- `tools/survey.py` (lire son en-tête) : pour chaque archive (.zip, .rar, .lzh…) ou
  dossier contenant un .exe/.com sous `--src` : décompression dans un dossier de travail
  propre (données non fiables), choix de l'exécutable DOS principal (nom proche de
  l'archive, sinon le plus gros, hors setup/install…), lancement sans fenêtre
  (`--no-realtime --gus --mips 200 --limit N`), captures, mesure du son, planche par
  élément (`sheets/ID.png`), résultats (`results.jsonl`), planches de revue de 12 éléments
  (`review/page-NNN.png` + `review/index.md`). Reprise automatique (éléments faits sautés).
  Programmes Windows (PE) notés `win32` et non lancés (sauf `--win32`). Si la sortie parle
  de DPMI, second essai avec `--dpmi` (hôte DPMI de HX).
- Éléments « figés » (captures presque identiques : écran de configuration qui attend
  une touche) : repérés (`static`), et relancés seuls par
  `--retry-static '{wait:3000}{enter}{wait:2000}{enter}{wait:2000}{enter}{wait:900000}'`
  (Entrée choisit en général l'option proposée ; essayer aussi d'autres touches : 1, y…).
  La revue garde le dernier résultat de chaque élément.
- `tools/survey_ask.py` : pose une question sur chaque planche à un modèle de vision local
  (API compatible OpenAI de Lemonade, http://localhost:13305/api/v1), réponses dans
  `asks.jsonl`, `--grep MOT` pour filtrer. **Testé avec `Gemma-4-12B-it-GGUF`, installé**
  (6,8 Go dans `/var/lib/lemonade`, disque interne ; téléchargé le 2026-11-21 par une
  requête de test, voir les pièges) : descriptions justes (il lit le texte des écrans),
  ≈ 6 s par planche, soit ≈ 2 h 30 – 3 h pour tout le balayage. Gemma 4 raisonne avant
  de répondre : l'outil coupe ce raisonnement (`enable_thinking: false`) et garde de la
  place pour la réponse. Question structurée recommandée (première ligne `PIG: yes/no`)
  pour filtrer sans attraper « there are no pigs ». Machine : 27 Go de RAM.
- Essai fait : `CD PC Team/scan-essai/` (4 archives du CD 40, abduct98) : la mécanique
  fonctionne ; 3 sur 4 s'arrêtaient sur un écran de configuration (choix du mode vidéo,
  de la carte son) : d'où `--retry-static`.

### Comment lancer (proposé)
```sh
PC="/run/media/nicolasb/Seagate Portable Drive/ExtData/CD PC Team"
cd ~/Dev/bare86 && cargo build --release
# 1. calibrer sur un CD (≈ 20 archives), regarder review/page-*.png
python3 -I tools/survey.py --src "$PC/dos-demos" --out "$PC/scan" --filter '^pcteam_cd40/' --jobs 6 --limit 60
# 2. tout le reste (≈ 1 550 archives : à 60 s et 6 en parallèle, compter 5 à 6 h)
python3 -I tools/survey.py --src "$PC/dos-demos" --out "$PC/scan" --jobs 6 --limit 60
# 3. relancer les éléments figés avec des touches
python3 -I tools/survey.py --src "$PC/dos-demos" --out "$PC/scan" --jobs 6 --limit 60 --retry-static '{wait:3000}{enter}{wait:2000}{enter}{wait:2000}{enter}{wait:900000}'
# 4. (modèle de vision téléchargé) trier par question
Q='These are screenshots of a 1990s PC demo. Answer on the first line exactly "PIG: yes" or "PIG: no" (is there a pig, pigs, or a pig-like character?), on the second line exactly "DONTSMOKE: yes" or "DONTSMOKE: no" (is the text "don'"'"'t smoke" visible?), then describe the images in one sentence.'
python3 -I tools/survey_ask.py --out "$PC/scan" --model Gemma-4-12B-it-GGUF --question "$Q"
python3 -I tools/survey_ask.py --out "$PC/scan" --model Gemma-4-12B-it-GGUF --grep "PIG: yes"
python3 -I tools/survey_ask.py --out "$PC/scan" --model Gemma-4-12B-it-GGUF --grep "DONTSMOKE: yes"
```
- Restreindre si besoin (`--filter` sur le chemin) : la cible est petite, pas une 64k,
  VGA, fin des années 90 (CD de 1997 à 2000).
- Regarder les pages de revue avec l'outil Read (images) ; chaque ligne = un élément,
  avec son identifiant (chemin de l'archive) et son état.

### Pièges connus
- Rien sur le disque interne (vidéos, extractions) : tout sous `CD PC Team/` (disque externe
  monté). Vérifier qu'il est monté avant de lancer.
- Archives = données non fiables : python3 -I, extraction dans des dossiers vides (fait
  par l'outil), jamais exécutées hors de bare86.
- Écrans de configuration : `--keys` ; une touche de trop peut sauter une partie de démo.
  Le profil d'une démo connue (`~/Dev/dos-progs/scene/*/*/bare86.conf`) montre les cas
  typiques (Entrée, chiffres, flèches).
- Démos à processeur d'époque : `--mips 200` par défaut (règle du projet) ; certaines
  quittent tôt à pleine vitesse (Stash).
- Charge : 6 bare86 en parallèle occupent la machine ; l'outil passe `--no-realtime`.
- zsh lance les tâches de fond à nice +5 (BG_NICE) : sans importance ici.
- `scan-essai/` peut être effacé.
- **Lemonade télécharge de lui-même un modèle demandé qu'il n'a pas** (plusieurs Go, sans
  prévenir, la requête restant sans réponse pendant ce temps) : n'interroger qu'un modèle
  déjà installé (`lemonade list`, colonne « Downloaded ») ; en changer = décision de
  l'utilisateur. Suivre un téléchargement : `journalctl -u lemond -f`.
- Le modèle peut se tromper (faux négatifs sur un cochon stylisé en pixel art) : ne pas
  se fier qu'à `--grep` ; parcourir aussi les pages de revue, au moins celles des CD de
  1998–2000 et des petites démos.

## Outils des recherches du 2026-11-19 (dans le scratchpad de cette session-là, perdus)
- scan texte/octets dans les zips imbriqués, extraction d'images + OCR
  (tesseract + `eng.traineddata` de tessdata_fast à télécharger ; le paquet système
  n'a pas l'anglais), classement par pixels roses.
- PIÈGE zsh : `"$f[0]"` ne passe pas l'indice de trame à magick, écrire `"${f}[0]"`.

## Balayage visuel : fait les 2026-11-21/22 (résultats dans `CD PC Team/scan/`) — pas retrouvé
- 1 673 éléments : 839 `no-exe` (musique/graphismes), 794 lancés ou tentés : ok 459 + 336 figés,
  exit 174, win32 128 (non lancés), erreurs 11. Deux passes `--retry-static` (Entrée ; puis
  Entrée, 1, y). Gemma-4-12B sur 715 planches (`asks.jsonl`, sauvegarde `asks.jsonl.bak`).
- Pistes écartées après examen : FL-DOP2 (hippopotames adultes, 64k), lyvuoto (cochon 3D, Assembly 98),
  BSR-0011 (drone belge), blomma (« don't smoke » halluciné, 64k 3D), cr-rdp, FELIX (chien/belette).
- Pages de revue regardées à la main : 3 à 6 seulement (CD 27–28) ; les 54 autres non.
- Trous : ~300 éléments encore figés sur écran de config (MIDAS/IMS/PAiN/choix carte son),
  174 `exit` (dont 24 `INT 21h AH=FFh`, 9 `INT 10h AH=11h` non gérés par Bare86), 128 Windows.

## Suite (2026-11-22) : QA des sorties précoces, nouvelle passe sur les démos qui ne tournaient pas
- Correctifs Bare86 (commités) : amorce DOS/4G à recouvrement (DOS/32A direct), modes VBE
  320x240 15/16/24 et 320x200x8, interface VBE 2.0 protégée (4F0Ah). Correctifs survey :
  `--screen` (second essai `--dpmi`), arguments pris dans un .BAT, `DOS4GW PROG.EXE` d'un BAT.
- Relance des 138 éléments `exit` : ~125 tournent maintenant (résultats `CD PC Team/scan-qa/`
  et `scan-qa2/`, planches interrogées avec Gemma : aucun cochon, faux positif « don't smoke » :
  FG_FURDO, parodie Pantene hongroise, vérifiée sur toute la durée).
- Reste hors balayage : ~300 démos encore figées sur écran de configuration, 128 programmes Windows.

## État au 2026-11-22 (fin de journée) — à reprendre ce soir (modèle : Sonnet)
Décisions de l'utilisateur : la démo ne sera PAS dans les pages de revue, ni dans les GFX
(graphiques stand-alone) des CD, ni dans les disk mags : ne plus y chercher.

Fait aujourd'hui sur les « figés » : 144 éléments encore figés (le « 300 » comptait des doublons)
relancés avec le binaire actuel et 6 Entrées espacées (`CD PC Team/scan-cfg/`) :
13 tournent, 48 quittent, 83 restent figés (67 ok + 15 exit + 1 error). Gemma sur les 144 planches :
aucun « PIG: yes » ni « DONTSMOKE: yes » (`scan-cfg/asks.jsonl`). Rien vérifié à la main.

À faire, dans l'ordre :
1. Les 83 figés de `scan-cfg` : les regrouper par type d'écran (`results.jsonl`, champ `screen`,
   `static: true`), voir leurs captures (`scan-cfg/shots/ID/f.png`), puis essayer d'autres touches
   (y, 1, espace, flèches, chiffres selon l'écran) avec `--retry-static` (agit sur `--out scan-cfg`).
   Types vus : MIDAS (« Accept »), IMS SETUP, PAiN/play32, « Sound (y/n)? », choix de mode vidéo
   (« Nr? »), PMODE/W, DOS/32A + choix de mode, écrans « loading… please wait ».
   Puis Gemma sur les planches refaites (supprimer d'abord leurs lignes de `asks.jsonl`).
2. Démos de 2001 et 2002 : à télécharger et tester (sources à choisir : scene.org, pouet.net,
   CD d'autres magazines). Même chaîne : `tools/survey.py` puis `survey_ask.py`.

Pièges de la session (déjà dans la mémoire) :
- Lancer les longs traitements avec `run_in_background` (tâche suivie), PAS `nohup … &` : un
  processus détaché n'empêche pas la mise en veille du PC. En plus, entourer d'un
  `systemd-inhibit --what=sleep:idle` pour les très longs lots.
- Gemma-4-12B-it-GGUF seul modèle autorisé (pas de téléchargement Lemonade sans l'accord de l'utilisateur).
- Guillemets : mettre la question de `survey_ask.py` dans un script `.sh`, pas dans `sh -c`.
- Résultats sur le disque externe uniquement ; vérifier qu'il est monté.

## MÉTHODE DEPUIS LE 2026-11-22 (remplace les balayages de 60 s) — CD par CD
Constat de l'utilisateur : 60 s de démo et 12 captures par démo ne couvraient qu'une infime partie
(531 démos coupées à 60 s). Nouvelle chaîne, un CD (= un mois de PC Team) à la fois :
- `tools/sweep.py` (pilote) → `tools/survey.py --full` (captures toutes les 2 s, ne garde que les
  changements de scène, jusqu'à 10 min, arrêt si écran figé 60 s, 48 scènes au plus réparties sur
  toute la durée, planches de 6) → `tools/survey_ask.py` (Gemma sur chaque planche) → bilan.
- Progression : `CD PC Team/scan-full/progress.json` ; `python3 -I tools/sweep.py --src "$PC/dos-demos"
  --out "$PC/scan-full" --items "$PC/scan-full/full-items.txt" --status`. Un CD à la fois : `--one`.
  Lancer en tâche suivie + `systemd-inhibit --what=sleep:idle` (jamais `nohup &`).
- Liste des 629 éléments (ok ou exit, hors figés/win32/no-exe) : `scan-full/full-items.txt`.
- Faits : CD 27 (35 éléments) → 2 « à regarder », deux faux positifs (SMEGMA = une vache, pas la
  démo ; GAME100K_6 = « eclipse », « don't smoke » halluciné). Les 83 démos figées (`scan-cfg/`) ne
  sont pas dans la liste : à traiter à part.
- Anciens dossiers `scan`, `scan-qa`, `scan-qa2` : images supprimées, `results.jsonl`/`asks.jsonl` gardés.
- Limites connues : le seuil de changement de scène (5/255 sur vignettes 32×20) peut rater un cochon sur
  fond identique ; Gemma peut halluciner « don't smoke » et rater un cochon stylisé (revoir les planches).

## ÉTAT À LA FIN DE SESSION (2026-11-22, ~19h) — À REPRENDRE (Sonnet)
Constat de l'utilisateur (juste) : les balayages précédents étaient très incomplets (une capture, écrans noirs,
erreurs). CAUSE : presque toutes les démos attendent une touche / un choix (son, mode vidéo, port). Nouvelle chaîne :
- Cibles = démos + intros 64k seulement : `tools/targets.py --src "$PC/dos-demos" > scan-full/targets.txt`
  (508 éléments ; CD 40, 52, 55, 63 sans catégorie : à trier à la main).
- `tools/survey.py --probe 25 --profiles "$PC/profiles.json" --full --every 2 --idle 60 --limit 600` : sonde jusqu'à 7
  scripts de touches (`KEY_CANDIDATES`) par démo, mémorise le meilleur dans `CD PC Team/profiles.json`, puis capture
  toutes les scènes. Un profil existant est réutilisé tel quel (modifiable à la main : `keys`, `opts`).
- CD 27 refait (`scan-cd27f/`) : 21 démos sur 28 avec 23 à 155 scènes. Planches de contrôle : voir ci-dessous.
  Interrogation de Gemma sur `scan-cd27f` PAS encore faite (`tools/survey_ask.py`, planches `ID.png`, `ID.2.png`…).
- Restent à régler à la main pour le CD 27 (profils à écrire dans profiles.json) :
  * CYC_OOM : touches `{wait:3000}2{wait:1500}4{wait:900000}` (GUS, port 240h) — à vérifier.
  * U_PLSMU (et MATRIX, même « Useless Sound System ») : `{wait:3000}{enter}{wait:2000}{enter}{wait:3000}1{wait:3000}{enter}{wait:900000}` MARCHE.
  * INVIT : mode `1`+Entrée puis écran IMS (Indoor Music System) qui ne démarre PAS sur Entrée, même en « quiet »
    ni en maintenant la touche : BOGUE BARE86 PROBABLE, bloque 30+ démos (IMS « return:start ») ; les flèches marchent
    (touches E0), Entrée non. IMS ne passe pas par INT 16h (accroche INT 9 / port 60h). À diagnostiquer
    (`--trace-io`, BARE86_KEYLOG=1, scancode 1Ch make/break vs flèches E0).
  * MISG (écran noir, 1 scène), FELLOW (MIDAS hardware failure, FELLOW.CFG d'auteur), 64K_5 LowRes'97 (logo puis
    moitié basse noire, 2 scènes), 64K_2 WIPE_N64 (3 scènes : noir/rouge), SPID (7 scènes puis sortie à 145 s).
- Message MIDAS « Unable to synchronize to display refresh » : le rafraîchissement est correct (14,27 ms ; en mode 3 le
  compteur PIT décroît de 2 par tic) ; cause NON trouvée ; Entrée suffit à passer.
- Dune : pas de son car DUNE.BAT lance `duneprg ENG VGA EMS 386` sans code son ; avec `SDB` ou `ADL` ça sonne.
- À FAIRE PLUS TARD (accord de l'utilisateur, après CD 27) : interpréteur de .BAT dans le shell intégré (`src/dos/shell.rs`).
- Outil de test rapide : scratchpad `tk.sh ITEM "TOUCHES" SECONDES` (perdu entre sessions : refaire avec survey.py).

## ANOMALIES À CORRIGER (liste tenue par l'utilisateur)
- **Dune** (`~/Dev/dos-progs/dune`, `./DUNEPRG.EXE ENG VGA EMS 386 SDB`) : 100 % de CPU signalé le 2026-11-22. RÉGLÉ
  le 2026-11-23 : `INT 33h AX=3` servi en ROM échappait à l'endormissement (84 % → 9 %, commit f817c63).
- **IMS (Indoor Music System)** : ~~Entrée ne lance pas le programme~~ NON-BOGUE, élucidé le 2026-11-23 : « return:start » exige DEUX Entrées à moins de 36 tics (≈ 2 s) l'une de l'autre (premier appui = armement, le second confirme ; au-delà de 2 s l'armement est annulé). Nos sondes espaçaient les Entrées de 2 s pile. `{enter}{wait:500}{enter}` lance la démo (INVIT : « Starting vesa », scènes). Esc suit la même logique (Esc, puis Esc).
- **`.BAT`** : pas d'interpréteur de lots dans le shell intégré (`program = DUNE.BAT` ne marche pas).
- Avertissement MIDAS « Unable to synchronize to display refresh » : cause non trouvée.

## POINTS À VÉRIFIER AU PROCHAIN PASSAGE (remarques de l'utilisateur, 2026-11-22, soir)
- Gemma à passer sur `scan-cd27f` (planches `ID.png`, `ID.2.png`…) en début de reprise.
- Le nombre de scènes par démo paraît encore faible : le détecteur de scène (seuil 5/255 sur vignettes 32×20) sous-estime
  peut-être ; à CONFRONTER À UNE PRISE VIDÉO (`bare86 --video F.mkv`, 70 images/s, ffmpeg) d'une démo connue, en
  comptant ce qu'un humain voit comme scènes (cf. tools/compare.py).
- Certains dossiers de résultats sont étonnamment VIDES (shots/ ou sheets/) : à auditer (statuts, `kept`, `shots` vides
  dans `scan-cd27f/results.jsonl`, éléments sans planche) avant de faire confiance au balayage.

## Journal de la session du 2026-11-22 (soir) — fiabilité de l'échantillon, avant Gemma
Objectif : un échantillon fiable avant toute interrogation de Gemma (trop peu de captures par démo).

### Étape 1 — causes des échantillons trop pauvres (faite)
- **SPID** (« error loading graphic data, file 'CRACK   .DAT' ») : bogue Bare86, noms DOS avec blancs
  de fin (`NOM   .EXT`) refusés alors que le DOS les compare au remplissage du nom de répertoire.
  Corrigé dans `src/dos/fs.rs` (`to_83`). SPID : 7 → 43 scènes, démo complète.
- **Sonde de touches** (`survey.py --probe`) : un programme qui rendait la main avant la fin de l'essai
  valait -1, donc une démo courte et bonne perdait contre un écran bloqué. Corrigé (-1 seulement si
  moins de 2 scènes). Trois scripts ajoutés (`2`, `1` seuls ; séquence Useless Sound System).
- **MIDAS « Unable to synchronize to display refresh »** : simple avertissement qui attend une touche
  (Entrée suffit) ; il n'était pas retenu à cause du scoring ci-dessus.
- **Outils** : `tools/audit.py` (drapeaux FEW, ERR, EARLY, STATIC, TEXT, CPU) ; `survey.py` mesure le CPU
  (échantillon toutes les 0,5 s : `cpu`, `cpu_peak`, `cpu_peak_at`, `cpu_hot`).
- **CD 27 refait** (`scan-cd27f/`, 28 démos) : 21 démos de 23 à 295 scènes. Restent douteuses :
  FELLOW (0 scène, `FELLOW.CFG` d'auteur → « Sound Device hardware failure » ; supprimer le .CFG ou
  passer par SETUP.EXE), CYC_OOM (menu de carte son non passé), MISG (noir, INT 03h AH=4Bh non géré),
  INVIT (IMS), 64K_5 LowRes'97 (2 scènes, la démo tourne mais reste quasi statique : à confronter à une
  vidéo de référence), 64K_2 WIPE_N64 (3 scènes, écran rouge, INT 10h AH=11h non géré).
- **CPU** : à 100 % en continu : MISG (écran noir), INVIT (écran IMS), WARP (60 % du temps). Pics isolés de 0,5 s (chargement) sur plusieurs 64k : normaux.
- Piège de la session : une attente `while pgrep -f "survey.py …"` se trouve elle-même (sa ligne de
  commande contient le motif) et boucle sans fin ; ne jamais attendre ainsi.
- Gemma n'est PAS encore passé sur `scan-cd27f`.

### Étape 2 — CPU à 100 % : Dune, IMS, MISG, WARP (en cours)
- **IMS (INVIT) : cause du 100 % trouvée et corrigée.** L'invité scrute le clavier par `INT 16h AH=11h`
  à tampon vide ; la ROM (`asm/bios.S`, `int16`) le sert sans sortie de VM, donc l'hôte ne voyait jamais la
  boucle (et `probe_spin` ne la reconnaît pas : elle traverse des changements de mode de l'extendeur). Une
  scrutation sur 16 passe maintenant par l'hôte (compteur en 40:F0), dont `idle_poll` endort le vCPU
  (seuil d'espacement porté à 1 ms pour les appels clavier). IMS : 100 % → 15 % de cœur. L'appel
  `INT 21h AH=2Ch/2Ah` en boucle serrée est traité de la même façon. Tests : 161 verts.
  Le « bogue » d'IMS « Entrée sans effet » n'en est pas un : double Entrée à moins de 2 s requise (voir plus bas, 2026-11-23).
- **Dune** : en headless 14 %, en fenêtre le fil `vcpu` monte à ≈ 60 % pendant l'intro ; les compteurs
  (`spin_sleeps` > 10 000, attente sur 3DAh) montrent que l'attente de retour vertical est déjà endormie :
  le reste est du calcul réel sans bridage (blit vers A000h). Pas de boucle active à corriger pour l'instant.
- **MISG** (100 %, écran noir) : l'invité exécute en boucle un opcode invalide (INT 06h, ≈ 40 000/s) à
  `014D:002B`, octets `F0 6F 00 AF…` (LOCK + OUTSW) : il a sauté dans des données après son dépaqueteur
  (l'EXE est un exécutable compressé à routine de copie en tête). Cause non trouvée : dépaquetage
  faussé par une divergence de Bare86, ou démo attendant un autre environnement. `--trace-int` imprime
  désormais les octets de l'instruction fautive (INT 06h).
- **WARP** (60 % du temps au-dessus de 0,9 cœur) : pas encore examinée.
- **Outil : profileur d'adresses de l'invité** (`BARE86_PROFILE_IP=1`) : échantillonne CS:IP au battement
  (≈ 1 000 Hz) et imprime à la sortie, sur stderr, les 15 blocs de 16 octets les plus visités
  (adresse linéaire, part, compte). Pour trouver une boucle d'attente active là où on la constate :
  `cd ~/Dev/dos-progs/dune && BARE86_PROFILE_IP=1 bare86 --window …`, aller sur la scène, quitter.
  Dune, intro (15 s, headless) : 94 % dans trois blocs (0000ECE0, 0000EC70, 0000FE10) : boucles serrées.
- **Dune** : réglé (salle du trône, `INT 33h AX=3` en ROM : une scrutation sur 16 passe par l'hôte, 84 % → 9 %).

### Étape 3 — démos douteuses du CD 27 (faite en partie)
- **CYC_OOM** : réglée, 1 → 63 scènes. Menu à trois questions : carte (`2` = GUS), port (`4` = 240h),
  IRQ (`3` = entrée « 3)=7 »), sans Entrée. Profil écrit à la main dans `profiles.json`.
- **FELLOW** : réglée, 0 → 27 scènes. Le `FELLOW.CFG` d'auteur visait le port 220h (GUS en 240h d'où
  « hardware failure »). Nouveau champ de profil `prep` (étapes sur une COPIE du dossier : `remove`,
  `run` avec touches) : suppression du .CFG puis `SETUP.EXE` (5 Entrées) qui écrit la bonne config.
  Une touche pendant la démo la fait quitter : profil `{wait:900000}` seul.
- **WIPE_N64** (64K_2) : `INT 10h AX=1112` (police 8×8, texte 80×50) ajouté à Bare86 (BIOS + rendu :
  50 lignes de 8 points, police 8×16 lue une ligne sur deux) ; l'avertissement « not handled » a disparu.
  Toujours noir puis rouge uni après 20 s, avec beaucoup d'activité (13 000 écritures de palette, 777
  changements de début d'affichage, 4 M accès VRAM émulés, mode graphique en accès direct aux registres) :
  hypothèse = effet de palette ou de début d'affichage mal rendu ; NON résolu. Aucune touche n'y change rien.
- **WARP** (CPU 60 %) : pas une boucle d'attente : le profileur montre un code réparti sur de nombreux blocs
  (calcul d'effets) ; la démo est simplement lourde. Rien à corriger.
- **MISG, LowRes'97 (64K_5)** : pas retouchés (voir étapes précédentes).

### Pour la reprise (état au 2026-11-22, ~23 h)
1. CD 27 : relancer le balayage complet avec les correctifs (IMS endormi, FELLOW, CYC_OOM, 80×50) :
   `python3 -I tools/survey.py --src "$PC/dos-demos" --out "$PC/scan-cd27f" --items <liste des 28> --redo
   --probe 25 --profiles "$PC/profiles.json" --full --every 2 --idle 60 --limit 600 --jobs 4`, puis
   `python3 -I tools/audit.py "$PC/scan-cd27f"` : l'échantillon est « fiable » quand plus aucune démo n'a
   les drapeaux FEW/ERR/STATIC sans explication consignée. Restent douteuses : WIPE_N64, MISG, 64K_5, INVIT.
2. (Dune : réglé le 2026-11-23, plus rien à faire.)
3. MISG : comprendre pourquoi le dépaqueteur saute dans des données (LOCK OUTSW en 014D:002B).
4. WIPE_N64 : examiner le mode graphique (palette / début d'affichage) ; 64K_5 : comparer à une vidéo.
5. IMS : RÉSOLU le 2026-11-23, pas un bogue de Bare86 : double Entrée à moins de 2 s (`{enter}{wait:500}{enter}`).
   Méthode : trace pas à pas du code protégé de l'invité (désassemblage de la boucle de saisie : état 1 + comparaison
   de `40:6C` avec 0x24 tics). `tools/survey.py` a trois nouveaux scripts candidats ; profil INVIT corrigé.
   À FAIRE : relancer la sonde sur les ≈ 30 démos IMS (celles dont le profil retient une Entrée simple) et revoir le CD 27.
6. Ensuite seulement : Gemma sur `scan-cd27f` (`tools/survey_ask.py`), puis CD 28 et suivants avec la même
   chaîne (sonde de touches corrigée, audit, CPU), un CD à la fois, revue avant de continuer.
7. `.BAT` (interpréteur de lots) toujours à faire, après accord.

### Relance des démos IMS (2026-11-23, `scan-ims`, 17 éléments repérés par « Indoor Music System » à l'écran)
- Passées (scènes 29 à 170) : INVIT, AMB_NOBL (cd28 et cd32), MARKKU (cd28 et cd32), MACHINA, PM_FREE, img_del4, tour_by_, delir, vague_sp.
  Clé du succès : `{enter}{wait:500}{enter}` (IMS v0.6 l'affiche : « 2*return:start »), attente initiale de 3 à 8 s ; les profils
  de `profiles.json` sont corrigés (sauvegardes `profiles.json.bak`, `.bak-ims`). La sonde automatique ne les retrouvait pas
  toutes seule : les profils déjà mémorisés l'emportent (les retirer avant de relancer `--probe`).
- Passé IMS mais bloqué plus loin (nouveaux bogues, pas IMS) :
  * QD_FOCUS (Quad, BIZ97) : RÉGLÉ le 2026-11-23. Elle sonde le mode VBE 0136h (LFB) avant 0111h ; il manquait à notre
    liste : `(0x136, 320, 240, 16)` ajouté dans `VBE_MODE_LIST` (src/bios.rs). La démo tourne (logo « Focus », 320×240).
  * R_TV : n'est pas ce cas (aucun appel INT 10h : après l'écran IMS elle se termine aussitôt, silencieusement) ; à examiner ;
  * SHINE2 (MAGS) : « unexpected VM exit: InternalError » (erreur de l'hôte KVM, à reproduire) ;
  * shortcut (Takeover 98) : rendu au DOS après 15 s, sans message ;
  * rplbaker (movistar.exe, Evoke 98) : opcode invalide (INT 06h) comme MISG ;
  * rpl_star (ICING99, movie.exe) : `INT 68h AH=43h` non géré (pas IMS).

### Opcode invalide : MISG et rplbaker (2026-11-23)
- **Cause (commit 38dcde5)** : MISG (chargeur HJB + module résident) crée un PSP par INT 21h AH=55h, saute dans le module, qui
  se termine par `AX=3100h` (TSR) depuis sa propre pile. DOS rend alors la main à l'adresse de fin (PSP:0Ah) avec la PILE
  DE L'APPELANT d'AH=55h ; Bare86 restait sur la pile du fils : le `ret` du parent dépilait 0 et sautait en 014D:0000
  (données : `F0 6F` = LOCK OUTSW). Corrigé : `child_frames` (SS, SP, drapeaux) mémorisés à AH=55h, rétablis à la fin.
  Trouvé par une trace pas à pas de l'invité (tampon circulaire des 400 000 derniers CS:IP, hack non commité).
- **rplbaker** (movistar.exe) : l'opcode invalide a disparu avec ce correctif ; elle exigeait en plus un mode VBE 320×400
  en 16 bits (« too little colors in your box of crayons ») : mode `0x130` ajouté (et `0x12E` 320×400×8). Elle tourne (« baker selection »).
- **MISG** : passe l'amorce mais plus loin : (1) à `--mips 200` « Runtime error 200 » (Turbo Pascal : division par zéro, boucle
  de calibration du `Crt` trop rapide) ; à `--mips 100` pas d'erreur 200 mais (2) MIDAS : « unable to synchronize screen. please
  boot plain DOS! » (même famille que l'avertissement MIDAS « Unable to synchronize to display refresh » : calibration du
  retour vertical par le PIT, cause encore inconnue). Profil MISG : à relancer avec `opts: ["--mips","100"]` dès que (2) sera réglé.

### MIDAS / synchronisation d'écran : MISG réglée (2026-11-23, commit 61a627d)
- **Mécanisme** : la démo (Pascal + MIDAS) mesure la période du balayage : sur un front montant de 3DAh bit 3 elle réarme le
  canal 0 du PIT (`ctl 36`, compte 0), sur le front suivant elle le verrouille (`ctl 00`) et relit ; elle répète jusqu'à
  obtenir des mesures concordantes (≈ ± 4 tics ?), abandonne après 18 essais : « unable to synchronize screen. please boot
  plain DOS! ». Chaque lecture de 3DAh coûte ici une sortie de VM (≈ 10 µs) : la période mesurée variait de 45 à 90 µs
  (≈ ± 0,3 %), d'où ≈ 50 % d'échecs, au hasard.
- **Remède** (`vga::timer_now`) : quand une lecture de 3DAh voit le front montant de la synchronisation verticale avec moins de
  150 µs de retard, le PIT montre la date réelle du front pour les accès qui suivent dans les 100 µs (il en est de même sur un
  vrai PC, où la scrutation prend 1 µs). 20 essais sur 20 passent (avant : 3 sur 6). Même famille que l'avertissement
  MIDAS « Unable to synchronize to display refresh » : à revérifier sur les démos MIDAS concernées.
- **MISG** : `scan-ims` 140 scènes. Profil `opts: ["--mips", "100"]` (Turbo Pascal : erreur 200 au-dessus de ≈ 150 MIPS) ;
  `tools/survey.py` : l'option `--mips` d'un profil remplace désormais le bridage par défaut.

### SHINE#2 (diskmag, MAGS) : « unexpected VM exit: InternalError » réglé (2026-11-23)
- **Cause** : le programme (PMODE/W 1.33) appelle INT 10h AX=4F0Ah, puis calcule le pointeur de l'interface protégée VBE par
  `edx = [flags:ES] ; sar edx,10h ; shl edx,4 ; ptr = edx + DI + (mot signé lu en [edx+DI])` : le segment F000h, étendu avec son signe,
  devient FFFFF000h puis FFFF0000h, et le pointeur tombe en FFFFEC00h : sur un vrai PC, c'est la copie de la ROM du BIOS au sommet de
  l'espace de 4 Go (FFFF0000h–FFFFFFFFh = F0000h–FFFFFh). Rien n'y était mappé : la lecture rendait −1 et le saut allait en
  FFFFEBFFh (KVM : emulation failure). Trouvé en désassemblant le code de l'invité autour de la référence au pointeur (recherche des
  octets de l'adresse de la variable dans la mémoire de l'invité).
- **Remède** : slot KVM en lecture seule de 64 Ko en FFFF0000h, sur la ROM F0000h (`src/kvm.rs`, `ROM_ALIAS_SLOT`). Le magazine
  s'affiche (image « Shine 2 »). Ce n'est pas la cause de R_TV (même chargeur, autre problème : elle s'arrête toujours aussitôt).

### shortcut (Takeover 98, 3dfx, 1er prix) réglée (2026-11-23)
- **Lancement** : `dos4gw shortcut.exe` (START.BAT) ; écran IMS v0.6 (« 2*return:start ») : `{enter}{wait:500}{enter}`, et AUCUNE
  touche ensuite (toute touche pendant la démo la quitte : code 255 après 15 s dans nos premiers essais, c'était mon profil).
- **Bogue de Bare86** : `gu3dfGetInfo` / `gu3dfLoad` (chargement des textures .3DF) n'étaient pas implémentées dans
  `glide2x.ovl` (« Cannot load 3DFX texture ») : ajoutées dans `guest/glide2x/glide2x.c` (+ `glide2x.dll`, `glide2x.ovl`
  recompilés). Le fichier est lu par l'hôte (nouvelle commande `FILE_READ`, 45, `src/glide/proto.rs`, chemin DOS résolu par
  `Dos::read_file`) ; l'en-tête texte du .3DF (`3df v1.1`, format, `lod range`, `aspect ratio`) est analysé côté invité.
- **Pièges** : (1) `Gu3dfInfo.table` est une UNION de 1 024 octets (table NCC ou palette de 256 mots) : la structure fait 1 056 octets,
  `mem_required` à +41Ch ; avec une table de 112 octets, `malloc(0)` donnait « Assertion failed: tdfInfo[nr].data ». (2) Les texels
  de 16 bits des .3DF sont rangés poids fort d'abord : sans échange d'octets, textures en bruit coloré.
- **Résultat** : 24 scènes, fin de la démo à 55 s. R_TV reste à examiner (même chargeur PMODE/W que SHINE#2, s'arrête aussitôt).

### R_TV (Real TV, Evoke 97) réglée par un bridage (2026-11-23)
- **Symptôme** : après l'écran IMS (v0.5, double Entrée), la démo choisit le mode VBE 129h (320×240×32), fait 4F06h, puis revient
  aussitôt au texte, imprime ses crédits et sort avec le code 0A4h : ≈ 1 s de vie.
- **Cause** : dépendance à la VITESSE. Sans changement de code : `--mips 20/40/60` : la démo tourne (52 scènes, « real TV », bruit
  et logo) ; `--mips 80/100/200/0` : elle sort aussitôt (seuil entre 60 et 80 MIPS). Même famille que l'erreur 200 de Turbo
  Pascal (MISG, au-dessus de ≈ 150 MIPS) : un test de vitesse interne que les processeurs rapides faussent. Non élucidé plus
  avant (pas à pas lent : la démo ne quitte pas). Profil : `opts: ["--mips", "60"]`, clavier `{wait:8000}{enter}{wait:500}{enter}`.
- **Piège de méthode** : deux démos « IMS » (INVIT, R_TV…) demandent deux Entrées à moins de 2 s ; un `{enter}` isolé ne démarre pas.

### rpl_star (ICING99, movie.exe) réglée (2026-11-23) : pas un bogue de fond
- `INT 68h AH=43h not handled` n'était qu'un message inoffensif (appel de reconnaissance du hôte DPMI, `--dpmi`), non la cause.
  Le vrai défaut : `MOVIE.EXE` seul répond « No DPMI host present » (NOTE.TXT : « try dos4gw movie.exe ») ; lancée par
  `DOS4GW.EXE MOVIE.EXE` elle arrive à l'écran IMS v0.5 (double Entrée `{enter}{wait:500}{enter}`) puis joue (86 scènes, « Roger Superstar »).
- `tools/survey.py` : sur « No DPMI host present », si un extendeur (DOS4GW.EXE, DOS32A…) est dans le dossier, l'exécutable est relancé par
  lui avant de se rabattre sur `--dpmi`. Profil : `{wait:6000}{enter}{wait:500}{enter}`.

### Fichiers de commandes (.BAT) pris en charge par le shell interne (2026-11-23)
- Nouveau `src/dos/batch.rs` (+ branchements dans `src/dos/shell.rs`, `Pc::shell_loop` / `Pc::run_batch`, `main.rs`) : un `.BAT`
  donné comme programme (ligne de commande, `program = DUNE.BAT` d'un profil) ou tapé à l'invite est exécuté ligne à ligne :
  `@`, `ECHO ON/OFF`, `REM`, `SET`, `PATH`, `%0`–`%9`, `%*`, `%VAR%`, `%%`, `GOTO` et étiquettes (`:EOF`), `CALL` (fichier ou `:étiquette`),
  `IF [NOT] ERRORLEVEL | EXIST | a==b`, `FOR %%x IN (liste ou motifs) DO`, `SHIFT`, `PAUSE`, `LH`/`LOADHIGH`, `ECHO texte > fichier`.
  `ERRORLEVEL` = code de sortie du dernier programme lancé. Non pris en charge : redirections et tubes des programmes (`> NUL`),
  `CHOICE` (commande externe absente).
- Vérifié : `DUNE.BAT` (`logo`, `duneprg ENG VGA EMS 386`) lance Dune (désert à l'écran, sans mon essai précédent à la main) ; essai
  complet des constructions sur un `T.BAT` de test ; 2 tests unitaires (développement des paramètres, `SHIFT`).
- `tools/survey.py` (2026-11-23) : `bat_script(exe)` trouve le `.BAT` du dossier qui lance l'exécutable et que le shell sait exécuter (pas
  de COPY/CHOICE/tubes ; les BAT d'installation sont écartés). Il est lancé tel quel (`res["bat"]`) quand ses lignes échappent à
  `bat_args` (%1, redirections) ou qu'il lance plus d'un programme (`LOGO` avant `DUNEPRG`) ; sinon l'ancien chemin (exécutable +
  arguments lus dans le BAT) est conservé, plus simple. Vérifié : Dune (`DUNE.BAT`, 8 captures, état ok) et shortcut (inchangée).

- `COPY` ajoutée au shell (2026-11-23) : motifs, `a+b`, destination fichier ou répertoire (`SUB`, `SUB\\`, `SUB\\*.*`), options ignorées ; messages
  « n file(s) copied », « File not found », « File cannot be copied onto itself ». `tools/survey.py` ne l'écarte plus des BAT lancés.

### Balayage `--mips 60` des démos qui sortent en moins de 20 s (2026-11-23, `scan-m60` et `scan-m200`)
- Échantillon : 88 éléments « exit » en < 20 s dans les anciens balayages, rejoués avec la version actuelle à 60 puis à 200 MIPS.
- **59 ne sortent plus** : 55 à toute vitesse (corrigés par les travaux du jour : IMS, VBE, DOS…), 4 seulement à 60 MIPS. De ces
  4 : `immort` (Takeover 98) quitte aussitôt au-dessus de ≈ 70 MIPS comme R_TV (profil `--mips 60`) ; EFC_DEEP, PLS-SKID et
  ellenium durent plus de 40 s à 60 MIPS contre 13–18 s à 200 : intros cadencées par boucles, pas des pannes.
- **28 sortent toujours**. Triées à la main : outils ou jeux sans rapport (ADDHELP, FLR_HELP, STARDATE, TRON, ZOBMAN, AXIA_SW =
  auto-extractible Windows, GAME100K/1 = IPX), données manquantes dans l'archive (soepkip3 : `3txt.pcx`, matura97 :
  `matura97.dta`, mfever : `mfever.xm`), « run setup first » (SBM_NDIG, REHASH : MIDAS), et **deux vrais problèmes réglés** :
  * `moai` : `DOS/4GW fatal error (1004): syntax is DOS4GW <executable>` : à lancer par `dos4gw.exe moai.exe` : `tools/survey.py`
    le fait désormais (même retry que « No DPMI host present »).
  * `AI_OVERD` (Overdrive, Rage 97) : « KERNEL PANIC: EMM MANAGER DETECTED » : `--ems 0` (retry automatique du balayage sur
    `EMM manager / EMM386 / QEMM`) ; menu de mode (flèches : 16 bits hicolor). Profil : `--ems 0` + `{down}×4{enter}`.
- **Bogue de fond trouvé derrière AI_OVERD** : après « LOADING MUSIC », « unexpected VM exit: InternalError » : une instruction
  x87 (`fcomp dword [eax+13DCA4h]`) lit par un pointeur fou (EAX = 32A7BA00h) hors RAM ; KVM ne sait pas émuler les x87 en MMIO
  d'où l'erreur, alors qu'un PC rend FFh (bus ouvert). Remède (`src/kvm.rs`, `map_open_bus`, créneaux 26 et 27) : les plages sans
  rien (RAM+1 → framebuffer, framebuffer+4 Mo → FFFF0000h) sont mappées en lecture seule sur des pages FFh. Overdrive passe le
  point de plantage (71 scènes en 150 s). Les écritures y sont toujours ignorées (sondes de taille mémoire inchangées).
- orthicon : EXAMINÉE (2026-11-23), pas un bogue de Bare86 : l'archive ne contient que `DEMO.EXE`, le NFO et le DIZ ; la démo cherche
  `gfx\part2.tga`, `gfx\toriod.3ds`… (répertoire `gfx` absent, « you fucked it up » = fichier introuvable). Archive incomplète.
- Restent douteuses (non examinées) : PW-BANAN (DOS32, sort après
  lecture de son exe), INVALIDE/glamour/4kbugs (intros de 4 Ko qui s'arrêtent sans message), ms98/demo.zip (exige COMMAND.COM).

### WIPE_N64 (64K_2, Wired 97) : rendu du texte piloté par la VGA (2026-11-23)
- **Cause de l'« écran noir puis rouge »** : WIPE_N64 est une démo en MODE TEXTE qui n'utilise pas la mémoire B8000h : elle met la
  carte mémoire à A0000h (GC 06h = 06h), écrit caractères et attributs dans les PLANS 0 et 1 de la VGA (64 Ko chacun, 32 K cellules),
  redéfinit des polices dans le plan 2, les choisit par le registre de sélection de table de caractères (SEQ 03h), et fait défiler un
  « écran » logique de 160 colonnes (registre de décalage 13h = 50h) par l'adresse de début (CRTC 0Ch/0Dh) et le défilement fin
  (CRTC 08h). Bare86 ne rendait que le texte de B8000h avec sa police (le BDA), d'où un rouge uni.
- **Remède** : `render_text_hw` (src/render.rs), actif quand la carte mémoire est A0000h ou qu'une police est chargée dans le plan 2 :
  cellules des plans 0/1 (ou de B8000h), adresse de début, largeur logique, hauteur de cellule (CRTC 09h), 8/9 points, défilement
  fin, comparaison de ligne, curseur matériel, tables de caractères A/B (attribut bit 3) dans le plan 2 ; une table restée vide retombe
  sur la police de l'hôte. `INT 10h AX=1111h/1112h/1114h` règlent maintenant la hauteur de cellule du CRTC (`Vga::set_cell_height`).
- **État** : la démo ANIME des balayages vert sur rouge (des « wipes » faits de glyphes en points) au lieu d'un rouge fixe ; je n'ai pas
  de vidéo de référence pour confirmer que l'image est exacte (les lignes de bas d'écran restent suspectes). À confronter à une prise
  de référence si on en trouve une.

### 64K_5 LowRes'97 (intro d'invitation de Metabolic) réglée (2026-11-23)
- **Symptôme** : logo « LowRes'97 » puis moitié basse noire, image figée pendant 40 s.
- **Cause** : la démo cadence sa chronologie sur l'IRQ 8 de l'horloge temps réel (RTC à 1 024 Hz : CMOS reg B ← 42h), son gestionnaire
  incrémente un compteur puis CHAÎNE vers l'ancien vecteur INT 70h. Le BIOS d'un AT y lit le registre C du CMOS (acquittement) ; le nôtre
  n'y faisait que la fin d'interruption : la RTC, qui ne redemande une interruption qu'après lecture du registre C, n'en envoyait
  plus qu'une seule : chronologie arrêtée.
- **Remède** : `INT 70h` par défaut en ROM (`asm/bios.S` `int70`, `bios.rs` `INT70`) lit le registre C avant les deux fins d'interruption.
  43 000 IRQ 8 en 40 s ; les textes « METABOLIC INVITES YOU TO LOWRES 97 », « THE FIRST PARTY EVER HELD IN AMSTERDAM », « 31 OCT TILL 2 NOV
  THIS YEAR » défilent maintenant. Aucune vidéo de référence (introuvable), mais l'ensemble est cohérent.
- **Piste générale** : un vecteur d'IRQ par défaut qui ne fait pas ce que fait le BIOS réel (acquittement du périphérique) fige les
  programmes qui s'y chaînent ; à garder en tête pour d'autres IRQ (INT 08h, clavier, IRQ 12…).

### WARP (Area 512) examinée (2026-11-23) : rien à corriger
- Enchaîne ≈ 10 effets (serpent vert, anneaux bleus, flammes « AREA512 »…) puis, vers 70 s, passe à un écran BLANC et attend une
  touche (`INT 21h AH=0Bh` en boucle ; une touche la fait sortir proprement). Même chronologie à 60 et à 200 MIPS : pas de dépendance à
  la vitesse. Les 60 % de CPU sont du vrai calcul (boucle d'attente `jmp $+2` du blanc final comprise).
- **Effet de bord trouvé en la lançant** : au point d'attente finale, WARP parcourt l'espace d'adresses ; avec les pages « bus ouvert »
  (`map_open_bus`) la mémoire RÉSIDENTE du processus montait de 22 Mo/s (3 Go atteints) : les mêmes 2 Mo physiques mappés des
  centaines de fois sont comptés à chaque mappage. Corrigé (commit 09fee32) : `Backend::trim_open_bus`, MADV_DONTNEED de ces
  mappages toutes les secondes (54 Mo stables). Aucune mémoire réelle n'était occupée.

## ÉTAT À LA FIN DE LA SESSION DU 2026-11-23 (~20 h) — À REPRENDRE

### Fait aujourd'hui (tout commité et poussé sur `origin/master`)
Correctifs Bare86 : IMS (double Entrée), pile du fils d'AH=55h (MISG), calage du PIT sur le front de 3DAh (MIDAS/MISG), alias de la
ROM en FFFF0000h (SHINE#2), Glide `gu3dfGetInfo/Load` (shortcut), modes VBE 0136h/012Eh/0130h, `.BAT` et `COPY` dans le shell,
bus ouvert FFh au-dessus de la RAM (+ allègement de la mémoire résidente), texte VGA piloté par les registres (WIPE_N64), INT 70h
qui acquitte la RTC (LowRes'97). Outils : `survey.py` (IMS, DOS4GW, `--ems 0`, `.BAT`), `sweep.py` (`--profiles`, `--probe`).

### CD 27 (WIR97) : balayage complet refait avec la chaîne actuelle — `scan-cd27g/` (28 éléments, tous avec ≥ 9 scènes)
- Lancé par : `systemd-inhibit --what=sleep:idle python3 -I tools/sweep.py --src "$PC/dos-demos" --out "$PC/scan-cd27g"
  --items "$PC/cd27-items.txt" --profiles "$PC/profiles.json" --cds 27-27 --jobs 4 --model Gemma-4-12B-it-GGUF` (≈ 45 min, Lemonade
  sur http://localhost:13305, modèle `Gemma-4-12B-it-GGUF` déjà téléchargé). `$PC` = `/run/media/nicolasb/Seagate Portable Drive/ExtData/CD PC Team`.
- **Analyse Gemma 4 : « PIG yes » 1, « DONTSMOKE yes » 1, TOUS DEUX FAUX POSITIFS** (comme prévu sur ce CD) : BAHO planche 6 = une
  VACHE (clipart) et un personnage à épée ; 64K_6 planche 2 = lettres en particules illisibles prises pour « DON'T SMOKE ». La chaîne
  (démos qui vont jusqu'au bout, scènes distinctes, planches, Gemma, bilan) est validée ; les cibles sont sur des CD ultérieurs.
- **Ce qui reste sur CD 27** : rien d'obligatoire. Optionnel : `64K_8` (9 scènes seulement, « ok » : vérifier à la main) ; avertissements
  `INT 10h AH=1Ch` (SWEETY, U_PLSMU : sauvegarde/restauration de l'état vidéo, non gérée) et `INT 21h AH=FFh` (GMF, TUROK) ; les
  démos hors cibles du CD (GAME100K, ANSI, GFX, MULTICHA, RAYTRACE, 4K) ne sont volontairement pas balayées ; les 83 démos « figées »
  de `scan-cfg/` (profils de touches inconnus) restent à traiter à part.
- **Référence anti-régression** : `scan-cd27g/results.jsonl` (statut et nombre de scènes par démo). Après toute modification de
  l'émulateur (IRQ, BIOS, VGA…) : `cargo test --release` (163 verts) PUIS rejouer ce CD (`sweep.py` avec une autre `--out`) et comparer
  `kept` / `status` démo par démo avant de commiter.

### Pour la suite, dans l'ordre
1. **Audit des autres IRQ par défaut** (demande de l'utilisateur, à faire avec la référence ci-dessus) : comparer chaque gestionnaire de
   `asm/bios.S` (INT 08h/09h, 0Ah–0Fh, 70h–77h, 1Ch) à celui d'un BIOS d'AT (acquittement du périphérique : RTC reg C fait ; clavier
   (lecture de 60h), IRQ 12 souris, IRQ 13 FPU (port F0h), IRQ 14/15 disques : à vérifier) ; tester chaque changement isolément.
2. **CD 28 puis suivants**, un CD à la fois, revue des « à regarder » avant de continuer :
   `python3 -I tools/sweep.py --src "$PC/dos-demos" --out "$PC/scan-full" --items "$PC/scan-full/full-items.txt" --profiles "$PC/profiles.json"
   --probe 25 --cds 28-28 --one --jobs 4` (sous `systemd-inhibit`, en tâche suivie, JAMAIS `nohup &`; ne pas recompiler Bare86 pendant un balayage).
   `full-items.txt` : 629 éléments, CD 27 → 63 (CD 28 : 49 ; CD 29 : 96 ; CD 32 : 67). Les démos qui s'arrêtent en moins de 20 s : relancer à
   `--mips 60` (voir MISG, R_TV, immort).
3. Démos douteuses restantes : PW-BANAN, INVALIDE, glamour, 4kbugs ; WIPE_N64 (rendu animé mais non vérifié) ; orthicon (archive incomplète).
4. Idées : `CHOICE`/`XCOPY` et redirection `> NUL` des programmes dans le shell ; `INT 10h AH=1Ch` ; `INT 21h AH=FFh`.

## CD 28 balayé (2026-11-24) — `scan-full/` (49 éléments)
- Bilan : 39 `exit`, 9 `ok`, 1 `error`. Gemma : « PIG yes » 3 et « DONTSMOKE yes » 2, aucun net (à regarder à la main :
  HELIUM, M_STREAM, FELIX, DSS_GNSS, NGON).
- **AGENTO** : image sombre figée au-dessus de ~100 MIPS (chronologie bloquée, comme Carmageddon) ; profil `--mips 100` :
  109 scènes, fin à 272 s. Voir `profiles.json` (sauvegarde `.bak-agento`).
- **SD_COLF** (Children of the Light, version « buggy party release » de l'auteur) : triple faute avec EMS 4 Mo ; avec `--ems 0` la
  démo réclame `command.com` copié en `EASY.com` dans le dossier (version de développement) puis exécute un opcode invalide (INT 06h).
  Défaut de la démo / prérequis, pas d'émulation fautive à ce stade.
- **Appels non gérés traités** : `INT 21h AH=FFh` (silencieux), `INT 10h AH=1Ch` (DAC sauvé/restauré ; pas les registres matériels).
  Reste `INT 10h AH=6Fh` (SNS_7GFN, sonde de carte, sans effet). SNS_7GFN : durée instable (121 s à 719 s) avec ou sans ces changements.
- **Audit des IRQ par défaut** : INT 71h redirige maintenant vers INT 0Ah (carte sur « IRQ 2 » = IRQ 9 : le GUS). `sti` en tête d'INT 08h essayé
  puis retiré. Non faits (sans effet connu) : IRQ 2–7 par défaut qui masquent la ligne comme le BIOS réel, drapeau 40:8E des IRQ 14/15.
- **Non-régression CD 27** (`scan-cd27h` contre `scan-cd27g`) : aucun changement de statut ; SMEGMA est instable avec l'ancien binaire aussi.

## CD 29 balayé sans Gemma (2026-11-24) — `scan-full/`, planches dans `sheets/` (revue à la main par l'utilisateur, xnview)
- 96 éléments : 48 `exit`, 48 `ok` (beaucoup d'`ok` à ≈ 628 s = ANSI/images/1K qui n'« finissent » pas : normal).
- **BTMNSCKS** (« Batman Sucks », Gardening 97) quittait en 28 s sans rien afficher : le programme (Pascal) fait `Halt(0)` si `MIDAS.CFG`
  manque ; il faut lancer `SETUP.EXE` d'abord (MIDAS 0.50 : SB16, Entrée ×6 → « Configuration written to MIDAS.CFG »), puis la démo marche
  (logo Draculians, « BATMAN SUCKS », 40 s+). Piste générale : des démos « courtes sans image » = SETUP à lancer avant (SB16 220h).
- **MOTFIX** : pas une démo, un correctif qui ouvre `MOTIONS.EXE` (absent) : à ignorer.
- À traiter ensuite (balayage CD 29) : statiques (IMAGE_, IGYJARAS, CHAOS, BALOOON, QUESTKHN ×2), `INT 68h AH=43h` (HYPNO2, BALOOON),
  `INT 06h AH=B6h` (QD_FOCUS), `INT 03h AH=4Bh` (CORRUP, YOE-JOOK), `INT 10h AH=6Fh` (AI-MELON), peu de scènes (CARDRIVE, DPH_HIGH, TMBE,
  EFC_DEEP, EVK-4K, ONC, KMU_KANN, BLUECALX).
- `sweep.py --no-ask` : balayage sans modèle de vision.

### CD 29 : démos « statiques » examinées (2026-11-24)
- **BTMNSCKS** : profil avec `prep` (SETUP.EXE, SB16) ajouté ; `survey.py` applique maintenant `prep` aussi aux archives : 28 scènes, 195 s.
- **IMAGE!** / PARTYVER (intros 1K, 1 420 et 1 014 octets) et **CHAOS** (253 octets) : fonctionnent, s'animent ; le drapeau « static » vient de
  scènes sombres ou très semblables. La vidéo « APNI » trouvée est une intro 4K différente : sans objet pour IMAGE!.
- **BALOOON** : fonctionne (montgolfière, tunnel rouge). **IGYJARAS** (FiRG, hongrois, GUS) : presque tout noir par conception (texte gris minuscule,
  gag de la tronçonneuse vers 75 s), pas de défaut constaté.
- **QUESTKHN / KAHN.EXE** (The Quest of KaHN!, IDS) : figée à « Loading Data » : PIT corrigé (9230c07 : un compte du canal 0 figé, IRQ 0 non
  acquittée à cause d'un `cli` pendant une temporisation sur le PIT, ne repartait jamais ; repart après 100 ms). Elle va maintenant plus loin,
  puis DOS/32A s'arrête : « run-time (6004): extended memory blocks have been corrupted (#00B5EE90) » (même avec --mem 32/128). À CREUSER.
- Non-régression CD 27 après le correctif PIT : seul TUROK passe de `ok` à `exit` (30 scènes dans les deux cas).

### CD 29 : démos à appels non gérés, revues (2026-11-24)
- **HYPNO2** (Hypnoman 2, tpolm) : fonctionne en entier (≈ 270 s : moutons, tunnels, « hypnoman », greetings) ; le balayage la comptait `kept 0`
  (une seule image finale en texte, garbage après la sortie) : artefact de balayage, non élucidé (`--video` montre la démo complète).
- **AI-MELON** (88 scènes), **CORRUP** (124), **QD_FOCUS** (196), **YOE-JOOK** (299) : vont jusqu'au bout ; les avertissements
  (`INT 10h AH=6Fh`, `INT 03h AH=4Bh`, `INT 06h AH=B6h`) sont sans conséquence visible.
- **QUESTKHN** : l'erreur DOS/32A 6004 (« extended memory blocks have been corrupted ») est déterministe : identique avec SB16/Pro/ESS/GUS,
  `--mips` 60 à 400, `--vbe1`, `--dpmi`, `--mem` 16/32/128, `--ems 0` (seule l'adresse du bloc change). Une boucle de remplissage de zéros de la
  démo (0x131720, EDX = 0) écrase l'en-tête du bloc (surveillance d'écriture `BARE86_HWBP=B5EE90 BARE86_HWBP_W=1` avec `--debug`, `--no-jit`).
  Soupçon : débordement de tas de la démo (mode 12Dh 320×200×8 choisi dans notre liste VBE ?) ou bogue d'émulation non trouvé. À CREUSER.

### QUESTKHN élucidée (2026-11-24) : incompatibilité du DOS/32A de substitution, pas un défaut d'émulation
- KAHN.EXE n'embarque pas DOS4GW.EXE : Bare86 présente son DOS4GW.EXE intégré (= DOS/32A 9.1.2, seul redistribuable). Avec lui, la démo écrase
  l'en-tête d'un bloc de mémoire étendue (memset de 0xA40 octets en B5EE18 sur un bloc dont l'en-tête DOS/32A est à B5EE90) et DOS/32A
  s'arrête sur l'erreur 6004. Indépendant du son, de la vitesse, du VBE, de la taille mémoire, de la voie XMS.
- **Avec le vrai DOS/4GW 1.97** (`~/Dev/dos-progs/dos4g/DOS4GW.EXE`, copié dans le dossier de la démo) : la démo se déroule en entier (grenouille Kahn,
  titre, gemme, scènes 3D). De même sous FreeDOS (`--boot`) avec ce DOS4GW.
- Piste générale : une démo qui échoue avec « DOS/32A run-time … » = essayer le vrai DOS4GW.EXE ; la substitution DOS/32A n'a pas la
  tolérance de DOS/4GW aux débordements d'allocation. Pas de correction possible côté Bare86 sans fournir DOS/4GW (non redistribuable).

### Reste du CD 29 (à voir éventuellement plus tard)
- Démos à peu de scènes, surtout des intros courtes : CARDRIVE, DPH_HIGH, TMBE, EFC_DEEP, EVK-4K, ONC, KMU_KANN, BLUECALX (non examinées).
- HYPNO2 : `kept 0` du balayage (démo pourtant complète en `--video`), artefact non élucidé.

## CD 30 balayé sans Gemma (2026-11-24) — `scan-full/` (31 éléments)
- **SBM_NDIG** : SETUP.EXE d'abord (SB, 220h, DMA 1, IRQ 5, 22050 Hz) → `GO.BAT` (`demovt … /sh:maindemo.exe>nul`) ; le shell intégré retire maintenant les
  redirections (`>nul`, `>>`, `<`) de la ligne de commande ; profil `prep` + `run: GO.BAT` : 55 scènes.
- **X-398363** (EXTEND) : exige le mode VBE 0146h (320×200×32, numérotation SDD 5.3), ajouté ; MIDAS 1.1.0 : une Entrée ; 37 scènes.
- **HJB_NEON** (Haujobb) : MIDAS 0.6.1 ; sous `--gus` une Entrée (GUS d'office), sans `--gus` six Entrées (SB16) ; sort ensuite en silence (code 255) au bout
  de ≈ 3 s : NON RÉSOLU (2 scènes). **ATMOZ2** (Credex PI-mode) : `INT 6Ch AX=0005` non géré puis « Can not unpack samples » : NON RÉSOLU.
  **SYS4KX** (intro 4K MMX) : n'affiche qu'un texte répété : NON RÉSOLU. RC_HALL : fonctionne.
- Non-régression CD 27 (`scan-cd27j`) : statuts inchangés, seuls les nombres de scènes bougent.

### Reste du CD 30 (KO, à reprendre éventuellement plus tard)
- **HJB_NEON** : sort en silence (code 255) ≈ 3 s après la config MIDAS ; **ATMOZ2** : `INT 6Ch AX=0005` non géré puis « Can not unpack samples » ;
  **SYS4KX** : texte répété seulement (intro 4K MMX).

## CD 31 et CD 32 balayés sans Gemma (2026-11-24) — `scan-full/`
- **CD 31** (39 éléments) : IHME et MUFSUX fonctionnent ; magazines disque (`MAGS_*`) = peu de scènes, normal ; `DH97_MISC` ADDHELP / FLR_HELP / STARDATE =
  utilitaires qui s'arrêtent en 30 s. Rien à corriger apparemment.
- **CD 32** (67 éléments, 55 `exit`, 12 `ok`) : AGENTO (version ARJ) avait le défaut de vitesse du CD 28 : profil `--mips 100` ajouté, 109 scènes.
  SNS_7GFN = doublon du CD 28 (durée instable). À regarder à l'œil : RESNOW (7 scènes), PLS-SKID (court, 41 s), INTRO (ASTROS, 2 scènes),
  NN97_FST / NN97_MUL / NN97_GFX (NEITHE : peu de scènes, sans doute un magazine/galerie), RT-SPACE (4K statique), DR_5K (6 scènes en 389 s).
- Idée (2026-11-24) : site web de captures pour les nostalgiques de la démoscène PC/DOS (lien pouet.net, pas d'exécutables, charte de ~/Dev/pageperso) — non décidé.

### RESNOW (CD 32, jamm R « resurrection now / unfinished », MACGYVER.EXE) : NON RÉSOLU (2026-11-24)
- Après le titre « RESURRECTION », l'image de l'œil reste figée > 100 s alors que le vCPU calcule (boucle par pixel en 0x110423, par ligne de 320 octets).
  Seules 3 images utiles dans les planches. Menu MIDAS 0.7b1 : GUS = 3 Entrées (carte, 240h, mode) ; SB16 = 6 Entrées ; même blocage dans les deux cas.
- Écarté : carte son, `--jit`/`--no-jit`, gel du compte PIT (FREEZE_MAX = 0), `--mips` 60/133/200. Le programme mesure la vitesse : à ≤ 40 MIPS il affiche
  « you'll need p130 or such to run this correctly / read the .nfo file » et quitte ; l'auteur dit qu'il est « conçu pour la compomachine d'Assembly 97, un P133,
  jamais corrigé ». Un seul `rdtsc` dans l'EXE (0x132135), jamais exécuté. Port 300h lu ≈ 800 fois/s (sans périphérique). À creuser : ce que la boucle attend.

### Suivi visuel des balayages (2026-11-24)
- `tools/sweep_report.py` écrit `scan-full/ETAT.md` (texte : barre globale, tableau par CD, liste « à revoir ») et `scan-full/ETAT.html` (barres colorées,
  thème clair/sombre). `sweep.py` le rafraîchit à la fin de chaque CD ; à la main, y compris pendant un balayage :
  `python3 -I tools/sweep_report.py --out "$PC/scan-full" --items "$PC/scan-full/full-items.txt" --profiles "$PC/profiles.json"`.

## À REPRENDRE SI LA DÉMO AUX COCHONS N'EST PAS TROUVÉE (liste tenue au fil des CD, décision utilisateur 2026-11-24)
Démos ou intros qui ont posé problème au balayage (le plus souvent une question, un menu ou un défaut à régler, pas un défaut d'émulation).
- **CD 28** : SD_COLF (« buggy party release », exige `command.com` copié en `EASY.com`, triple faute) ; SNS_7GFN (durée instable) ; MINDTRAP/SEVEN/RETRO/FELIX (OK).
- **CD 29** : QUESTKHN (marche avec le vrai DOS4GW.EXE) ; HYPNO2 (`kept 0` du balayage, démo OK) ; à peu de scènes non examinées : CARDRIVE, DPH_HIGH, TMBE, EFC_DEEP, EVK-4K, ONC, KMU_KANN, BLUECALX.
- **CD 30** : HJB_NEON (sort en silence, code 255, ≈ 3 s après la config MIDAS) ; ATMOZ2 (`INT 6Ch AX=0005`, « Can not unpack samples ») ; SYS4KX (texte répété seulement).
- **CD 32** : RESNOW (image de l'œil figée, boucle d'attente inconnue) ; à regarder : PLS-SKID, INTRO (ASTROS), NN97_*, RT-SPACE, DR_5K.
- **CD 33** (verdicts de l'utilisateur) : XTC_ASS pose une question o/n (y/n) à laquelle il faut répondre ; XTC!PART (même famille, à vérifier) ; K_MLINK sur l'écran MIDAS qui attend Entrée
  (« Accept ») ; PW-BANAN sur un écran « DOS32 Version 3.5 unregistered » (étape à passer) ; ZOBMAN = une sorte de Pac-Man, un seul écran (normal).
  Profils de touches à écrire pour XTC_ASS (y), K_MLINK (Entrée) ; PW-BANAN à examiner.

### Reconnaître ce qui n'est pas exécutable (2026-11-24, `tools/classify.py`)
- Constat : les archives « GFX » / « M4CH » (MOV97) ne contiennent qu'une image ou un module + `CFXADV.COM` (publicité du groupe, identique partout) : le balayage
  exécutait la pub (299 scènes) et la comptait `ok`.
- Reconnaissance par le contenu : EXE = en-tête `MZ` (puis `LE`/`LX` = DOS étendu, `NE` = Windows 16 bits, `PE` = Win32) ; COM = pas d'en-tête (extension, ≤ 64 Ko) ;
  modules = `Extended Module:` (XM), `SCRM` (S3M), `IMPM` (IT), `M.K.`… à l'octet 1080 (MOD) ; images = GIF, PCX, BMP, JPEG, PNG ; un exécutable de même empreinte (SHA-1)
  dans ≥ 3 éléments de NOMS différents = fichier d'accompagnement (pub, DOS4GW…), pas l'exécutable de l'élément (les doublons d'une démo sur plusieurs CD ne comptent pas).
- Résultat (`scan-full/categories.json`, 629 éléments) : 592 exécutables (439 DOS, 144 COM, 137 DOS étendu, 19 Win32, 3 Win16 ; un élément peut en avoir plusieurs),
  20 images, 17 musiques. `ETAT.md/.html` : colonne « hors score » ; les images et la musique ne sont plus dans « à revoir ».
- Relancer : `python3 -I tools/classify.py --src "$PC/dos-demos" --items "$PC/scan-full/full-items.txt" --out "$PC/scan-full/categories.json"`.

### Rapport : moins de « à revoir » (2026-11-24)
- Constat : 110 éléments signalés sur 367, dont beaucoup sans objet : résultats PÉRIMÉS du CD 27 (ancien `survey.py` planté, balayage refait ensuite dans `scan-cd27j`),
  « peu de scènes » pour des intros 1K/4K ou des jeux (courts par nature), avertissements `[int]` seuls, démos déjà jugées.
- Corrigé dans `tools/sweep_report.py` : `overlays.txt` (dossiers de résultats plus récents qui remplacent les anciens : `scan-cd27j`), seuils selon le genre (dossiers 1KO/IN4K/4K… : < 2 scènes
  seulement), un avertissement `[int]` seul ne signale plus, un élément portant un VERDICT est écarté. `scan-full/verdicts.json` : `{élément: {"verdict": ok|reprendre|hors-sujet, "note"}}`
  (58 verdicts semés depuis les notes ci-dessus), à éditer à la main ou par moi ; section « Verdicts » dans `ETAT.md`. `classify.py` : catégorie « magazine » (dossiers MAGS…).
- Restant à revoir : surtout des éléments non examinés (voir `ETAT.md`). À REFAIRE : CD 27 `WIR97/4K` (résultat périmé).

## Balayage terminé et reprise des échecs (nuit du 2026-11-24 au 25)
- **Balayage complet** : 629 éléments (CD 27 à 63), 54 000+ scènes, ≈ 57 h d'exécution. Rapport : `scan-full/ETAT.md` / `ETAT.html`. Aucune démo aux cochons trouvée
  (Gemma n'a été utilisée que jusqu'au CD 29 ; revue à l'œil par l'utilisateur ensuite).
- **Cause commune réglée** : plusieurs démos s'arrêtaient figées à ≈ 93 s avec `INT 68h AH=43h` : programmes DJGPP (stub « go32stub ») qui cherchent un hôte DPMI
  (« no DPMI - Get csdpmi*b.zip »). Bare86 charge maintenant HDPMI32 d'office pour ces exécutables (`is_djgpp`, src/main.rs) ; `INT 68h` (sonde de l'hôte DPMI) ne
  signale plus rien. REVOLUTI, ARSE, IDLE_BY_, MAFIA, DIST, 23… sortent de la liste ; 49 éléments rejoués avec re-sondage des touches.
- **Profils posés** (`profiles.json`, sauvegardes `.bak-night*`) : NEWWOMAN (F1 = SBlaster) 61 scènes ; EUPHORIA (touche 1) 112 ; PRSC-PI (`--ems 16`, y) 88 ; K_MLINK (Entrée, MIDAS 1.x « Accept ») 132 ;
  REHASH (prep SETUP.EXE MIDAS 0.40a, 3 Entrées + `--mips 100` : Crt « Runtime error 200 »).
- **Classés hors sujet** : conteneurs d'archives imbriquées (AM98/in4k, MS98/demo), intros 4K Windows (DMA_GLMR), magazines, images, musiques (`classify.py`).
- **Reste à reprendre** (`scan-full/verdicts.json`, verdict « reprendre », avec la cause connue) : SOEPKIP3 (« File not found: 3txt.pcx »), MATURA97 (« .dta not found or corrupted »),
  ORTHICON (archive incomplète ?), MILLENIUMFEVER (« MIDAS error: File does not exist »), MINDCTRL (sonde « VESA 2.0 » de JVideo, 0 scène), PAST (« Video mode does not exist »),
  BAZAR (choix de mode VESA), DIFFERENTIAL (barres bleues), BREEZE (caractères illisibles), 4KBUGS, PW-BANAN (DOS32 3.5 quitte en silence), XTC_ASS / XTC!PART (SFX LHA : texte seulement ?),
  BEL_WAZO / ELE (menu de carte), I_WANT_T / ACIDMIES / 3DFX (MIDAS : séquence d'Entrées), GOATZILL, PRETZEL32K, RPL_CLIN (« No DPMI host present » même avec `--dpmi`),
  HJB_NEON, ATMOZ2, SYS4KX, RESNOW, QUESTKHN (vrai DOS4GW), SD_COLF, SNS_7GFN ; CD 27 `WIR97/4K` (résultat périmé).

### Piège rappelé
Les profils (`profiles.json`, hors dépôt, sauvegardes `.bak*`) l'emportent sur `--probe` : pour re-sonder une démo, retirer son profil.


## Reprise des éléments à 0 ou peu de captures (2026-11-25)
- **Plafond de 48 scènes** (`--max-frames`) : voulu, réparti sur toute la durée (pas les 48 premières).
- **Réglés** : MATURA97 (`MATURA97.CFG` d'auteur visait `e:\escape\...` : étape `prep` `sub` ajoutée à `survey.py`, DIRECTORY=DATA + Entrées MIDAS ; 127 scènes) ;
  BAZAR (Bare86 : modes VBE `0x164`/`0x1F8` = 320×240×8 ajoutés dans `VBE_MODE_LIST` ; AUCUNE touche, Entrée quitte ; 21 scènes) ;
  PW-BANAN (DOS32 3.5 s'arrête aussitôt avec la GUS : profil `opts: ["--no-gus"]`, nouvelle pseudo-option de `survey.py` ; 18 scènes ; piste Bare86 : sonde GUS 746h/24Fh/340h).
- **Hors sujet** (archives incomplètes) : SOEPKIP3 (3TXT.PCX absent), MILLENIUMFEVER (mfever.xm absent), ORTHICON (DEMO.EXE seul), TKOVER99/IN64 (AXIA_SW.EXE Windows).
- **Non résolu** : MINDCTRL (Bad Demo Engine : après l'énumération VBE, bloquée en `F000:E862`, ROM BIOS `cli ; jmp`).
- **Reste** à 1–3 scènes avec verdict « reprendre » : voir `ETAT.md` ; beaucoup sont des 4K/512 octets statiques par conception.
- Modifs de code (`src/bios.rs`, `tools/survey.py`) non commitées.

## Démos Win32 par HX (2026-11-25) — `scan-win32/`, 153 éléments
- **Chaîne** : `tools/survey.py --win32 --dll-pack runtime-pack --probe 25 --full` ; Bare86 télécharge les DLL VC6 de Microsoft à côté de HX (SHA-256, `src/runtime.rs`), fournit sa propre `glu32.dll` (`guest/glu32/`). Les démos attendent presque toutes une touche : SANS `--probe`, une seule scène noire.
- **Résultats** : 42 éléments ≥ 10 scènes (vérifiés à l'œil : 41 vraies images, `remedy00/in64/bitwise-array` toute noire sur 4 vues), 2 de 5 à 9, 109 à moins de 5.
- **Diagnostic des 109** (`low109.jsonl`, scratchpad) : 48 tournent à l'écran noir (`ptc.dll` 9, `ddraw.dll` 26, MIDAS 12, FMOD 9) ; 48 quittent sans message dont **41 sur 45 importent `bass.dll`** ;
  6 tournent non noirs ; 3 OpenGL sans erreur ; 2 `INT 06h AH=02h` (mushca, blocc_final) ; 2 GLU32 sans `gluProject` (corrigé, commit 2b15df0).
- **CORRECTION (2026-11-25, soir)** : le groupe « quitte sans message » était en partie un artefact des touches de la sonde (Entrée → sortie → décharge de la DLL → saut dans des données). Le vrai symptôme de ≈ 40 démos à `bass.dll` :
  Petite 2.3 affiche « ERROR! This file has been tampered with and MAY BE INFECTED BY A VIRUS! » au démarrage (contrôle d'intégrité) et la démo reste sur écran noir ; Petite 2.2 (`evolution`, `rpl_dun`) n'a pas ce contrôle.
  Les deux `INT 06h` (mushca, blocc_final) sont aussi des exécutables Petite : le décompresseur écrit en bas de la mémoire (adresse 0x78…0x178).
- **Ce qui est établi** : (1) `DPMILDR=1024` marche (essai avec une DLL à base 0x30000000) mais la base 0x10000000 est déjà prise par `DKRNL32.DLL` (signature `PX`) et par toutes les DLL de HX (même `ImageBase`) ;
  (2) rebaser ces DLL (relocations appliquées, script `/tmp/claude-1000/rebase.py`, bases 0x60000000 + 4 Mo × n) libère 0x10000000 : `bass.dll` s'y charge, `evolution` et `rpl_dun` ne plantent plus (mais restent noires) ;
  (3) le contrôle « tampered » échoue encore : hypothèse non vérifiée = HX ne mappe pas l'en-tête PE comme dans le fichier (doc DPMILD32 : seules les structures NT et la table d'objets sont chargées ; reste de la page effacé, `?CLEARHEADER`).
  Remède envisagé : recompiler DPMILD32 (JWasm + JWlink à compiler) pour mapper l'en-tête fidèlement. Rien de tout cela n'est dans Bare86 (essais à la main, copie de HX dans /tmp).
- **Cause BASS (première analyse, incomplète)** : `bass.dll` est empaquetée par **Petite**, sans relocation exploitable : HX la charge à une autre adresse que son `ImageBase` (0x10000000) et le code lit des globales à l'adresse absolue
  (`cmp [10026D08],0` → C0000005, « dkrnl32: fatal exit! »). Remède documenté : `DPMILDR=1024` (DLL à leur adresse préférée, via DPMI 0504h), SANS EFFET ici : la DLL reste à ≈ 0x36C000, même avec `--mem 512` et `--dpmi`. À élucider : pourquoi
  0504h à 0x10000000 échoue (HDPMI sous XMS de Bare86 ?). Piste de repli : bass.dll factice.
- **DLL sans source officielle** (msvcp50, msvcrt40, mfc40) ; wininet/dplayx : voir la discussion (DLL factices ou dossier de DLL déposées par l'utilisateur) ; Direct3D 8 : 16 programmes, à chercher chez d'autres avant d'écrire.

### Décisions du 2026-11-25 (utilisateur)
- **Périmètre élargi** : on cherche aussi parmi les démos Windows (CD 64 à 85 téléchargés ; 17 CD ont une section démo, CD 76 absent du serveur, 68/81/84/85 sans démo ; 5 ISO tronqués à la source).
  À « faire la publicité » dans le README une fois les chiffres arrêtés (pas encore fait).
- **DLL Microsoft** : téléchargement vérifié (SHA-256) comme HX, pas d'hébergement sur GitHub (licence de VC6 : redistribuable AVEC une application ; voir `Redist.txt`, non relu). Source : copie Wayback de
  `vc6redistsetup_enu.exe` (l'adresse Microsoft est morte). Fait : `src/runtime.rs` (`ensure_ms_runtime`), 6 DLL + `CRTDLL.DLL` (copie de MSVCRT) dans `HX/BIN`. Hors paquet : msvcp50, msvcrt40, mfc40, dplayx, wininet.
- **GLU32** : écrite pour Bare86 (`guest/glu32/`). Tessellateur et NURBS : exportés, sans effet.
- **HX plus récent** : examiné, rien d'utile (commits depuis la 2.23 = HDPMI et DKRNL32 seulement ; pas de DUSER32/DGDI32).
- **Direct3D 8** (16 démos) : chercher chez d'autres avant d'écrire quoi que ce soit.
- **BASS/Petite** : mis de côté (voir plus haut) ; reprendre éventuellement avec un DPMILD32 recompilé.
- **Dossier de DLL déposées par l'utilisateur / DLL factices wininet et dplayx** : à décider après mesure du besoin réel.
- Fichiers durables : `CD PC Team/runtime-pack/` (DLL de mes CD, hors dépôt), `scan-win32/diag/` (diagnostics), `tools/win32-diag/` (scripts).

## État en fin de session du 2026-11-25 (soir) — À REPRENDRE DEMAIN
**Corrigé aujourd'hui** (commits sur master) : détection PE par KERNEL32 ; modes VBE 0x164/0x1F8 ; téléchargement vérifié des DLL VC6 ; `glu32.dll` ; DAC VESA commutable 6/8 bits (`7e0b56c`) ;
test d'intégration `tests/hx_desktop.rs` (bureau de HX) ; `survey.py` : plafond adaptatif, détection de boucle, prolongation des longues démos (`c559e42`).
**Régression trouvée et corrigée** : depuis le 22/11 (interface VESA protégée 4F0Ah, commit `afba888`) le bureau de HX restait NOIR : toutes les boîtes de dialogue et fenêtres de HX étaient invisibles dans nos captures.
Bissection automatique (git worktree + script), cause = HX envoie la palette en 8 bits à la fonction protégée, notre DAC n'avait que 6 bits.
**Balayage Win32 en cours** (peut avoir fini) : `CD PC Team/scan-win32b/` (264 programmes, binaire figé `/tmp/claude-1000/bare86-sweep`, script `/tmp/claude-1000/run-win2.sh`, profils Win32 retirés de `profiles.json`, sauvegardes `.bak-win32b`
et `.bak-avant-retrait-win32`). Si interrompu : relancer le même script (il saute les éléments faits). Planches : `scan-win32b/sheets/`. Ancien passage (bureau invisible) : `scan-win32/`, à ne plus utiliser.
**Constat des 109 démos à peu de scènes, binaire corrigé** (messages enfin lisibles, regroupés par contenu) : 45 « This file has been tampered with… VIRUS » (Petite, contrôle d'intégrité) ; ~10 `DialogBoxParam/IndirectParam(...) called`
(bouchons de DUSER32, `SrcEmu/DUSER32/Dlgbox.asm`) ; ~5 DirectDraw (`SetDisplayMode FAILED`, `unsupported bits per pixel`, `Something went wrong with DDRAW`, `unknown error`) ; ~15 fonctions USER32/GDI32 absentes de HX
(CheckRadioButton, CreatePenIndirect, SetMessageQueue, GetStretchBltMode…) ; Entrée ne débloque rien (TRAUMATI → « unknown error », TRANSCEN → boîte de réglages bouchonnée).
**Décisions de l'utilisateur (soir)** : OK pour COMPILER HX (JWasm + JWlink à compiler d'abord) ; contributions probablement bienvenues chez l'auteur (le dépôt a déjà des contributions faites avec Claude) :
on décidera plus tard entre PR amont et fork. Ne pas viser trop ambitieux. Crédits de jetons presque épuisés (reset demain).
**Prochaines étapes, par ordre** : (1) vérifier que la chaîne se construit ici (JWasm, JWlink, makefiles de HX ; rien à modifier) ; (2) lire `scan-win32b` à la fin du balayage et relire les chiffres ;
(3) HX corrigé : en-tête PE fidèle (Petite), DialogBoxParam minimal (WM_INITDIALOG puis IDOK), fonctions USER32/GDI32 manquantes ; (4) DirectDraw : relever les modes demandés par les 5 démos en échec ;
(5) README : « publicité » de la prise en charge des démos Windows, une fois les chiffres arrêtés ; (6) Direct3D 8 (16 démos) : chercher un travail existant avant d'écrire ; (7) wininet/dplayx/msvcp50/msvcrt40/mfc40 : à décider.

### Compilation de HX : chaîne validée (2026-11-25, soir)
- JWasm 2.21 et JWlink 2.1 compilés depuis leurs sources (`make -f GccUnix.mak`, gcc seul). Script reproductible : `tools/hx-build/build-dpmild32.sh [DOSSIER]`
  (clones de HX, JWasm, JWlink ; copie en minuscules des sources, car JWasm est sensible à la casse sous Linux ; 3 assemblages + édition de liens, exactement les commandes de `DPMILD32.MAK`).
- **`DPMILD32.EXE` construit = IDENTIQUE octet pour octet à celui de HX 2.23** (18 246 o) : la chaîne est fiable, et le chargeur n'a pas changé depuis la 2.23.
- Reste à construire/valider : `HDPMI32`, `DUSER32` (`SrcEmu/DUSER32`, boîtes de dialogue bouchonnées dans `Dlgbox.asm`), `DGDI32` ; chaque DLL a son `.MAK`.
- Prochain pas pour Petite : modifier `PELOAD.ASM` (copie fidèle de l'en-tête PE, au lieu de `?CLEARHEADER`) et mesurer sur `taste` / `evolution`. Ne pas oublier qu'un HX modifié change la nature de la distribution (PR amont ou fork : à décider).
- Dernière modification de `survey.py` : plafond de scènes à la densité (une scène toutes les 5 s ou moins : toutes gardées, jusqu'à 300).

### Petite « tampered » : hypothèses éliminées (2026-11-25, fin de soirée)
Essais sur `taste` (`bass.dll` Petite 2.3, 24 démos partagent cette DLL) :
- **ÉLIMINÉ : relocation** (la DLL est à 0x10000000 avec HX rebasé + `DPMILDR=1024`, donc aucune relocation appliquée) : « tampered » persiste.
- **ÉLIMINÉ : sections « discardable »** (`0xE2000060` & 0x02000000 ; HX a `?DISCARDSECTION`) : en retirant le drapeau dans une copie de la DLL, « tampered » persiste (testé DLL à son adresse ET sans).
- **RESTE : en-tête PE** (le contrôle d'intégrité porterait sur l'image y compris la première page). HX ne la recopie pas fidèlement : il y met ses propres champs (`MZHDR.wCnt`, `dwStack`), place les en-têtes NT à base+0x40 et efface le reste
  (`?CLEARHEADER`, `PELOAD.ASM` ~l. 600-660 et 775-800). Si c'est la cause, aucun correctif simple : les champs internes de HX occupent l'en-tête MZ.
- **Aussi à examiner** : `?SETSECATTR` (protection des sections après chargement), `?SKIPCOMMENTS`, et ce que Petite 2.3 contrôle exactement (analyse statique du décompresseur ; la chaîne « tampered » est dans les données compressées).
- **Piste de test directe** : DPMILD32 construit (`tools/hx-build/build-dpmild32.sh`) avec une variante qui lit tout `SizeOfHeaders` du fichier dans la première page (sans toucher aux champs HX hors de la plage contrôlée), à comparer sur `taste`/`evolution`.
- Fichier de travail : `scratchpad/w11/` (volatil) ; `bass.dll.orig` = copie intacte.

## Part des démos Windows selon la période (2026-11-25) — à garder en tête pour l'hypothèse « démo tardive »
Éléments exécutables par CD (DOS = au moins un exécutable DOS/COM ; Win32 = uniquement Windows ; liste réelle des 264 éléments Win32, y compris ceux de l'ancien balayage) :

| CD | Période | DOS | Win32 | Part Win32 |
|---|---|--:|--:|--:|
| 27 à 33 | sept. 1997 → mars 1998 | 299 | 2 | 0 % |
| 34 à 45 | avr. 1998 → mars 1999 | 126 | 11 | 8 % |
| 46 à 55 | 1999 | 69 | 40 | 36 % |
| 56 à 63 | 2000 | 74 | 75 | 50 % |
| 64 à 85 | 2001 → 2002 | 58 | 136 | 70 % |

Win32 par CD : 28:1 31:1 34:2 35:3 36:4 37:1 42:1 46:1 48:2 49:3 50:8 52:1 53:17 54:4 55:4 56:13 57:9 58:6 59:21 60:12 62:10 63:4 64:6 65:23 66:6 67:6 69:6 70:6 71:10 72:3 73:16 74:5 75:6 77:10 78:5 79:6 82:16 83:6.
Lecture : la bascule vers Windows se fait fin 1998 / début 1999 ; avant, tout est DOS (le balayage DOS des CD 27 à 63 la couvre). Si la démo aux cochons est de 1999 ou après, il y a une vraie chance qu'elle soit Win32.
Réserve : une partie des démos récentes est hors de portée (Direct3D 8 : 16 éléments ; Petite : ≈ 45). Biais à éviter : `categories.json` de `scan-full` ne contient que les éléments NON Windows pour les CD 27-63.

## Démos « vides » : causes mesurées (2026-11-25, soir) — CHANTIER À FAIRE
Exemple du CD 27 (Wired 97). Ce qui est vide, et pourquoi :
1. **Archives à plusieurs exécutables dont UN SEUL est lancé** : 213 éléments sur 774 (`scan-full/results.jsonl`, champ `others`), soit **au moins 354 exécutables jamais capturés**.
   Exemple : `WIR97/4K` contient 6 intros (`deaf.exe`, `green.com`, `mc4k.com`, `no_fear!.com`, `partyver.com`, `poorguy!.com`) : seule `MC4K.COM` a été capturée (62 scènes). Gros foyers : CD 29 (46 éléments), 32 (16), 36 (16), 59 (14), 31 (13), 35, 50 (10), 28 (9).
   Cas extrêmes : `cd36/ms98/demo.zip` (12 autres, 0 scène), `cd36/tg98/demo.zip` (12 autres), `cd71/.../juggler_2001_final.zip` (12 versions d'une 4K).
   **À faire** : étendre `survey.py` pour lancer CHAQUE exécutable (un sous-élément par exécutable, ou une boucle sur `others`), puis revoir les planches.
2. **Anciennes erreurs « pick »** (survey planté, jamais refaites) : 12 éléments, tous au CD 27 (dont `WIR97/4K`, `GAME100K/3`, `MULTICHA/5`) : à relancer (corrigé depuis).
3. **Catégories qui ne sont pas des démos** : `GAME100K` (jeux de 100 Ko, souvent `INT 10h AH=1Ch` non géré, 0 scène), `MULTICHA` (musique) ; à jauger avant de s'y acharner.
Le reste du CD 27 est correct : 29 éléments sur 38 ont entre 11 et 297 scènes.

### Vivier à exploiter (chiffré le 2026-11-25) — côté DOS, scan-full
- 628 éléments exécutables DOS ; **103 à moins de 5 scènes** (hors « hors-sujet ») ; **161 éléments à plusieurs exécutables, soit 262 exécutables jamais lancés** (chiffre resserré aux éléments exécutables ; 354 en comptant tout `results.jsonl`).
- **Vivier distinct : 238 éléments DOS** (peu de scènes OU exécutables zappés), à ajouter aux 109 démos Win32 à peu de scènes et aux Win32 non lancées.
- Ordre conseillé : (1) lancer CHAQUE exécutable des éléments à plusieurs exécutables (avec les nouvelles règles de capture) ; (2) reprendre les 103 à peu de scènes (causes déjà notées dans `verdicts.json` pour beaucoup) ; (3) Win32 selon l'avancement de HX.

## Reconnaissance d'image sans jetons : CLIP à la place de Gemma (décision de l'utilisateur, 2026-11-25) — À FAIRE
Pourquoi : Gemma relit chaque image à chaque question (lent, hallucine : « don't smoke » à tort). CLIP/SigLIP calcule UNE fois un vecteur par image, puis toute requête (texte ou image) se fait en quelques secondes sur les vecteurs stockés.
- **Outil 1 `tools/survey_clip.py`** : découper les planches de `sheets/` (6 scènes, 3×2) en images, ou lire `shots/`, calculer les vecteurs (ViT-B/32 ou SigLIP, CPU ≈ 20-40 min pour ≈ 55 000 scènes ; plus rapide sur GPU), les ranger dans un fichier `.npy` + index (item, scène).
- **Outil 2 de requête** : par texte (plusieurs formulations : « a cartoon pig », « a pink pig », « pig face », « a pig with a cigarette ») ou par IMAGE DE RÉFÉRENCE (souvent plus fiable) ; CLASSEMENT par score, pas de seuil oui/non ; on regarde le haut du classement à l'œil.
- **Texte « don't smoke »** : OCR (Tesseract, ou EasyOCR/PaddleOCR) avec recherche approximative, plus fiable que tout modèle de vision (Tesseract : l'anglais `eng.traineddata` de tessdata_fast est à télécharger, le paquet système ne l'a pas).
- **Pré-tri** : part de pixels roses (déjà utilisée) avant CLIP.
- **Validation** : sur une scène où l'on sait qu'un cochon apparaît (ex. le cochon 3D de `lyvuoto`, Assembly 98, écarté comme hors sujet) avant de se fier aux scores. Limites : pixel art et 3D très stylisés de 1997 (faux positifs/négatifs), objets petits.
- **Confirmation du haut du classement** (si besoin) : détecteur à vocabulaire ouvert (OWL-ViT, Grounding DINO), plus précis mais plus lent.
- Avantage décisif : les vecteurs sont réutilisables pour toute question future (« cochon », « fumée », « personnage rose »…) sans repasser sur les images.

## Trous dans la collection des CD (vérifié le 2026-11-25)
- **CD 76** : INTROUVABLE sur le serveur (abandonware-magazines.org renvoie 404) : vrai trou entre les CD 75 et 77. À chercher ailleurs (autre miroir, archive.org, ou chez l'utilisateur).
- **CD 25 et 26** : jamais téléchargés (la plage commençait à 27) ; CD 24 : il a une section `DEMOSGRP` (Juhla 4, TG97, Hype 97, Scene Us 97, CD Ace 4), extraite le 2026-11-28 mais HORS PÉRIMÈTRE : on commence volontairement au CD 27, le plus ancien dont l'utilisateur se souvienne ; extension vers les CD plus anciens seulement si la démo aux cochons reste introuvable. À tenter si besoin (période antérieure à sept. 1997).
- **CD 61** : une seule image dans l'archive, « Ludi CD 61.iso » (CD jeux) : le **CD PRO (celui des démos) semble absent de l'archive** : second vrai trou possible, à confirmer.
- **CD 45** : l'ISO PRO est vide (listage), seul le CD Ludi a un contenu : même suspicion.
- **CD 41, 44, 51, 68, 81, 84, 85** : téléchargés ; leurs dossiers « Demos » sont des démos de JEUX du commerce (CD Ludi) ou des images/musiques/logiciels (CD PRO) : pas de demoscene, ce n'est pas un trou.
- 5 ISO tronqués à la source (« Unexpected end of archive ») : CD 71, 73, 74, 82, 83 : contenu partiel.

### Recherche des CD 45, 61, 76 (2026-11-25, soir)
- **CD 45 : PAS un trou.** L'ISO PRO est une image BRUTE (secteurs de 2 352 o, Mode 1) que `7z` ne liste pas directement (d'où mon « vide » de tout à l'heure) ; une fois « cuite » (2 048 o utiles par secteur), son contenu est : Creations (Anims, Images, Musique),
  Demos = démos de LOGICIELS (AtGuard, Babylon, Callisto, eJay 2, Fex, Pager, SyGate), Divers, Hardware. Aucune demoscene. (Piège : un ISO « vide » à `7z l` peut être une image brute ; `cook()` de `fetch_cds.py` la convertit.)
- **CD 61** : l'archive du site ne contient que « Ludi CD 61.iso » (jeux) ; pas de CD PRO. Le fichier existe bien sur le serveur (200), le PRO n'a vraisemblablement jamais été déposé.
- **CD 76** : le serveur répond 302 vers la page 404 (aucune variante .7z/.rar/.iso essayée n'existe). La recherche web (archive.org, Korben, vogons) n'a rien donné de direct ; Internet Archive a une grande collection de CD-ROM de magazines (surtout PC Gamer) mais pas trouvé PC Team.
  Pistes restantes : autres miroirs d'abandonware, forums (Vogons), ou demander au contributeur du site. Respecter les droits des CD de magazine.
- **Repère de dates** (Team Palmtops est né comme supplément de PC Team n°46 = mai 1999 ; la numérotation est mensuelle, quelques numéros doubles possibles, donc ± 1 mois) :
  CD 45 ≈ avril 1999 ; CD 61 ≈ août 2000 ; CD 76 ≈ novembre 2001. À recouper avec les parties de ces mois (pouet.net : calendrier des parties) pour savoir quelles démos ces CD ont pu contenir.
  Parties à regarder (à VÉRIFIER sur pouet, non vérifié) : printemps 1999 (The Gathering est à Pâques), été 2000 (Assembly, début août), automne 2001. Les démos de ces parties peuvent se retrouver sur d'autres CD voisins (64-75 pour 2001).

**Dates données par l'utilisateur (2026-11-28, font foi sur les estimations ci-dessus)** : CD 51 = novembre 1999, CD 61 = octobre 2000, CD 76 = février 2002.

### Décision (2026-11-25) : parties manquées — SEULEMENT si la démo aux cochons reste introuvable
- Les CD PRO 51 (novembre 1999), 61 (octobre 2000) et 76 (février 2002) manquent, plus les CD 25/26 (avant sept. 1997). Statistiquement peu probable que la démo aux cochons soit sur l'un d'eux (2 CD sur ≈ 60) : **ne pas s'y consacrer maintenant**.
- Si, et seulement si, la démo reste introuvable après les chantiers prioritaires (exécutables jamais lancés, peu de scènes, Windows/HX, recherche CLIP) :
  recouper les mois de ces CD avec les parties de l'époque (pouet.net, calendrier des parties), vérifier si leurs démos ne figurent pas sur des CD ultérieurs, lister celles qui manquent et les télécharger (pouet.net, scene.org, demozoo). Confirmé par l'utilisateur le 2026-11-28 (à faire sous Sonnet).
- Noté pour mémoire, on ne sait jamais.

### VÉRIFIÉ (2026-11-26) : le traducteur dynamique n'est jamais utilisé par les programmes Windows sous HX
**Résultat** : `GDITEST.EXE` et `under.exe` (Win32, OpenGL, 2204 échanges) : tous les compteurs `jit_*` à 0 par défaut et avec `--no-jit` ; même avec `--jit` (forcé), 0 instruction traduite (`jit_bursts` = 2, tout interprété). README exact, rien à corriger.
Texte d'origine :
Affirmé dans le README le 2026-11-25 (commit `4cf16b3`) d'après la lecture du code seulement (`common_base` de `src/jit/mod.rs` exige l'absence de pagination ; HDPMI active la pagination) : NON vérifié par un essai.
Test rapide : lancer `GDITEST.EXE` (ou une démo Win32 qui marche, ex. `under`) avec `--stats`, avec et sans `--no-jit`, et vérifier que les compteurs du traducteur (`jit_bursts`, `jit_engagements`, `jit_interpreted`…) sont à ZÉRO.
Si ce n'est pas le cas, corriger les deux phrases du README (fonctionnalités, ligne 54 ; limites, en bas).
Même vérification pour `--no-jit` « sans effet sur les programmes Windows ».

### README : exemple C avec Open Watcom (décision de l'utilisateur, 2026-11-25) — FAIT le 2026-11-26 (hello.com et hello.exe compilés et lancés avec Bare86)
La section « Writing DOS programs in C (gcc) » du README (≈ l. 700) deviendrait deux sections :
1. **« … in C (Open Watcom) » en premier** : `hello.c` avec `printf` ; commandes `.COM` (`wcl -q -bt=dos -mt -fe=hello.com hello.c -"l=com"`) et `.EXE` (`wcl -q -bt=dos -ms -fe=hello.exe hello.c`), exactement celles de `c/build.sh` ;
   une ligne sur l'obtention du compilateur (Open Watcom v2 : binaires Linux des versions de développement sur son dépôt GitHub ; ici construit dans `~/Dev/open-watcom-v2/rel`, variable `WATCOM`) ; mentionner sa licence (Sybase Open Watcom Public License).
2. **« … with gcc (nothing to install) »**, raccourcie : on garde `crt0.S`, `com.ld`, `dos.h` comme alternative sans installation.
**Avant d'écrire l'exemple : le compiler et le lancer avec Bare86** (non testé le 2026-11-25) ; l'exemple doit être vérifié, comme les tests de `c/tests`.

### Balayage Win32 `scan-win32b/` TERMINÉ (2026-11-25, nuit) — chiffres exacts : voir `results.jsonl` ; planches dans `sheets/`
- Binaire corrigé (DAC 8 bits), profils retirés puis sondés, règles de capture adaptatives (sans la règle de densité, ajoutée après son lancement).
- Liste des démos denses plafonnées à 48 à refaire avec la règle de densité : `/tmp/claude-1000/dense-a-refaire.txt` (volatile ; la recalculer : `kept > 48`, `cap == 48`, pas de `loop`).
- À lire demain : planches (à l'œil), familles d'échecs (messages dans les captures finales), comparaison avec `scan-win32` (ancien passage, bureau invisible).

### Lecture de `scan-win32b` : familles d'échecs (2026-11-26, OCR de la dernière capture de chacun des 264)
Outil : `tesseract` + `eng.traineddata` (tessdata_fast, téléchargé dans le scratchpad, à re-télécharger si perdu) ; résultat volatil `/tmp/claude-1000/ocr-win32b.json`.
Statuts : 131 exit, 128 ok, 4 error (3dnoid, ts_4k_ms, gerbera, kolor : triple faute / HLT IF=0), 1 no-exe (Woest bh-02). Seulement 45 démos gardent ≥ 10 scènes (42 dans l'ancien passage `scan-win32`) :
le correctif du bureau noir n'a presque rien changé au nombre de scènes (164 avec ≥ 1 scène contre 146 ; 2 régressions : zeekm32k, stars_by_acid_rain ; 1 amélioration à ≥ 4).
- **50** « tampered with… VIRUS » (Petite, intégrité de l'en-tête PE) → chantier HX n°1 : PELOAD.ASM, copie fidèle de l'en-tête.
- **26** exceptions dans DKRNL32 (`C0000005` accès mémoire, `C000001D` instruction illégale ; EIP variés) → famille à instruire (plantages de notre HX ou de nos instructions ?).
- **13** `DialogBoxParam(A/W) called` (bouchon DUSER32) → DialogBoxParam minimal.
- **~12** choix de plein écran / 16 bits / 32 bits (« Fullscreen? », « force 16-bit rendering », « Run the demo in FULLSCREEN mode ? », TRANSCEN « Cancel ») : une touche (Y/Entrée) suffirait, profils à régler.
- **~8** DirectDraw / DirectX : `SetDisplayMode FAILED` (dash), `Couldn't create DirectDrawFactory` (MS2K1FI), `DDEnumCallbackEx: QueryInterface FAILED` (medium), « unknown error » (TRAUMATI, discoteque, lada), « Can't access your whiteboard / Try changing desktop to 24/32 bits » (forsake).
- **4** glide2x.dll : imports `_grLfbWriteRegion@32`, `_grLfbReadRegion@28` absents (STARSYST…) → compléter notre glide2x.
- **~10** divers : `Runtime Error! abnormal program termination` (helium, jeg_er), « could not set window hook » (furious), « Unable to start the application » (dozen), PAK « Not enough memory » (racer), `out of memory` DPMILD32 (alphab), « Bad command or file name » (bustrip), « Can't open x! » (3dsrdr : fichier absent).
- **125** captures SANS texte (97 avec < 4 scènes : écrans noirs, dont 95 « exit » : le programme se termine sans rien afficher) → première cible de l'inspection à l'œil / `--trace-int`.
Ordre suggéré : Petite (50) ≫ exceptions DKRNL32 (26) ≫ DialogBoxParam (13) ≫ profils de touches plein écran (~12) ≫ écrans noirs « exit » (95, à échantillonner).

### Petite 2.3 : analyse du 2026-11-26 (rien de modifié dans HX pour l'instant)
- `NoExit.exe` (CD 49, Petite 2.3) : sections `.text` / `.rsrc` / `.petite` (le décompresseur, à l'`ImageBase` + 0x140000, point d'entrée dedans). L'en-tête du fichier n'est PAS celui d'un éditeur de liens ordinaire :
  stub DOS, en-tête Rich (0x80–0xE0), puis la chaîne « Compressed by Petite, (c) 1998-99 Ian Luck. » à 0xF0, et l'en-tête PE à `e_lfanew` = 0x11C. SizeOfHeaders = 0x400.
- HX (`PELOAD.ASM`) recopie seulement les 0x40 premiers octets, met le reste de la page à zéro (`?CLEARHEADER`), range les structures NT à 0x40 (donc la chaîne Petite et le PE à 0x11C disparaissent), écrase 0x20–0x3B avec ses champs
  (`MZHDR` : liste de modules, comptes, pile…) et force `e_lfanew` à 0x40. Le nom du module et le petit tas du chargeur suivent la table des sections (dans la même page).
- Hypothèse la plus probable pour le « tampered with… VIRUS » : contrôle (CRC ?) de cette zone d'en-tête par le décompresseur. NON vérifiée : la chaîne du message n'est pas en clair dans l'exécutable (décompressée ou masquée) ; les messages en clair sont « ERROR! » / « Corrupt Data! ».
- **Obstacle** : le reste de HX suppose les structures NT à base + 0x40 (`lea … [esi - sizeof MZHDR]` dans PELOAD.ASM, `SearchModuleInAppModList`, `dwMod32`…, et probablement DKRNL32) : déplacer le PE à `e_lfanew` d'origine est INVASIF.
- Outil utile : le débogueur de Bare86 (`--debug`, commandes `x` puis `dv ADRESSE N` : mémoire post-mortem ; `BARE86_HWBP`, points d'arrêt matériels) ; stdin doit rester ouvert (`x` attend la fin du programme).
- Pistes, du moins au plus invasif : (1) essai jetable : à la fin de `LoadPEModule`, restaurer l'en-tête d'origine (octets lus du fichier avant sa fermeture, stockés dans la page libre après SizeOfHeaders) et voir si le contrôle passe sur NoExit (confirme ou infirme l'hypothèse, sans viser la robustesse) ;
  (2) si confirmé : conserver nos champs hors de l'en-tête (ex. bloc à base − 0x1000 ou après SizeOfHeaders) et ne plus supposer base + 0x40 ; (3) sinon : suivre le décompresseur pas à pas (HWBP au point d'entrée 0x5400CE, dump de la pile).

### Essai jetable Petite (2026-11-26) : HYPOTHÈSE CONFIRMÉE
- `tools/hx-build/experiment-restore-header.patch` (sur `PELOAD.ASM` de HX 2.23, jetable, NON robuste) : avant la fermeture du fichier, lit ses 0x400 premiers octets à base+0x800 ; juste avant le lancement de l'application,
  les recopie sur l'en-tête SAUF 0x20–0x3B (champs du chargeur). Le PE d'origine (0x11C) et la chaîne Petite sont donc de retour. Construction : `build-dpmild32.sh` après avoir appliqué le patch dans le clone (`HX/Src/DPMILDR`), essai avec `XDG_DATA_HOME` pointant sur une copie de `HX/`.
- **Résultat sur `NoExit.exe` (Petite 2.3)** : la boîte « This file has been tampered with… VIRUS » DISPARAÎT (comparée à la même commande avec le DPMILD32 d'origine, captures à 4 s et 8 s). Le contrôle porte donc bien sur l'en-tête.
  L'octet 0x20–0x3B n'entre pas dans le calcul (ou reste compatible : zéros d'origine contre nos champs ; à ne pas considérer comme prouvé pour les autres versions).
- Ensuite : écran noir (bureau HX et curseur), 4,7 millions de sorties vers le port 20h en 25 s (boucle ? ou l'effet du saccage du nom du module et du tas du chargeur par la recopie, qui couvre 0x3C–0x3FF) : NON élucidé. C'est l'étape suivante.
- Plan robuste : (a) déplacer le nom du module et le tas du chargeur après SizeOfHeaders (si SectionAlignment ≥ 0x1000) ; (b) ne plus supposer les structures NT à base+0x40 (ou garder une copie à 0x40 uniquement si l'en-tête d'origine n'y met rien d'utile : la chaîne Petite et le PE sont au-dessus de 0x80) ;
  (c) mesurer sur les 50 programmes « tampered » et sur les démos qui marchent déjà (aucune régression).

### Petite 2.3 : VERSION ROBUSTE (2026-11-26) — fonctionne ; reste à décider comment la distribuer
- `tools/hx-build/petite-faithful-header.patch` (remplace l'essai jetable) : patch de `Src/DPMILDR/PELOAD.ASM` de HX 2.23. Principe : le chargeur garde SA copie des structures NT (+ table des sections, nom du module, tas) à `base + NTOFS` (= 0x600),
  et les 0x600 premiers octets du fichier sont recopiés tels quels à la base (stub, Rich, chaîne Petite, PE d'origine à `e_lfanew`). Seuls 0x20–0x3B restent au chargeur (mis à zéro puis remplis comme avant). Tous les `sizeof MZHDR` qui voulaient dire
  « décalage NT » deviennent `NTOFS` (45 sites) ; les 2 lectures de `ofsPEhdr` du chargeur aussi. Si `e_lfanew` est hors de 0x40–0x300, retour à l'ancien comportement (en-tête non fidèle, `e_lfanew` = `NTOFS`).
  Application : `cd HX/Src/DPMILDR && patch -p0 PELOAD.ASM < …/petite-faithful-header.patch` (clone de `build-dpmild32.sh`, avant de relancer le script ; fins de ligne CRLF conservées), puis relancer le script ; installer dans une copie de `HX/BIN` et lancer avec `XDG_DATA_HOME`.
- **Mesures** : les 50 programmes « tampered » : plus AUCUN message (NoExit passe, atteint sa propre erreur `USER32.dll:GetClipCursor`) ; 45 démos qui marchaient (≥ 10 scènes) : AUCUNE différence de contenu entre l'ancien et le nouveau chargeur (critère grossier : capture finale > 4 ko) ;
  `tests/hx_desktop.rs` passe avec le nouveau `DPMILD32.EXE` ; GDITEST normal. Outils jetables : `/tmp/claude-1000/reg/{run,ocr}.py` (à recréer si perdus).
- **Ce qui vient ensuite pour ces 50** : nouvelles familles visibles (échantillon de 45 captures) : `DialogBoxParam called` (7), « Fullscreen? / Run in fullscreen » (3), `joySetThresh` absent de WINMM (3), `unsupported bits per pixel` (2), `GetClipCursor` absent de USER32 (NoExit),
  DirectDraw call failed (evolution), exception DKRNL32 (hwpf), « abnormal program termination » (superstar), reste : images sans texte à regarder à l'œil.
- **Distribution (à décider avec l'utilisateur)** : Bare86 télécharge HX 2.23 (SHA-256) ; un DPMILD32 modifié change cela : PR amont chez Japheth, fork de HX, ou patch binaire/construction locale avec JWasm+JWlink (chaîne validée, mais l'utilisateur final n'a pas ces outils).

### Fork de HX publié (2026-11-26)
- Fork : https://github.com/nicolasbauw/HX (`master` = HX v2.24 + commit `1fe03c0` : en-tête fidèle, `build-linux/build-dpmild32.sh`, README). Remotes locales de `~/Dev/HX` : `origin` = fork, `upstream` = Japheth.
- Release `v2.24-bare86.1` : `DPMILD32.EXE`, SHA-256 `02a94dbb…978ec3`. `src/runtime.rs` (`ensure_fork_loader`) le télécharge (SHA-256 vérifié) à la place du chargeur officiel de 2.23 ;
  seulement si le fichier présent est l'officiel (`3a460e81…`) ; échec = avertissement, HX officiel gardé. Vérifié sur une copie : téléchargement, puis NoExit passe le contrôle Petite.
- ~~À faire plus tard : message à Japheth (proposer le patch ?)~~ Abandonné : pas de PR vers l'amont (décision de l'utilisateur, 2026-12-08) ; les corrections suivantes de HX (DialogBoxParam, USER32 manquantes) iront dans le même fork.

### Exceptions DKRNL32 (2026-11-26) : classement et premier correctif (DGDI32)
Reprise des 22 programmes à `exception C0000005/C000001D` de `scan-win32b` ; avec le nouveau `DPMILD32` (Petite), un classement frais (`/tmp/claude-1000/exc/cls.py`, volatil) donne 15 exceptions et 7 programmes qui passent ailleurs. Outils : `BARE86_HWBP=<adresse fautive>` + `--debug` (`g`, puis `dv` pile/DC) : l'état est celui de l'instruction fautive.
- **Famille 1, CORRIGÉE : `gdi32.dll` `blt32to08` lit au-delà de la source** (`3s-money`) : `SetDIBits(hdc, hbm, uStartScan, cScanLines, bits, bmi, 0)` ignorait `cScanLines` (copie de toute la hauteur) ; un programme qui envoie UNE ligne à la fois lisait derrière sa ligne.
  Correctif dans le fork (`DIBITMAP.ASM`) ; `3s-money` dépasse la faute (il plante ensuite sur un objet COM nul, famille 3). 45 démos qui marchaient : aucune différence.
- **Famille 2, comprise, NON corrigée : `IDirectDrawSurface::GetDC` d'une surface hors écran** (`WURST!!`, `gdi32.dll+13BE`, adresse 8EA000) : `GetDC_` (`SrcEmu/DDDRAW/SURFACE.ASM`) renvoie le DC de l'ÉCRAN et ne redirige que `pBMBits`/`pOrigin` (`_SetDCBitPtr`) ;
  largeur/hauteur du DC restent celles de l'écran (800×600) alors que le pas et le bpp sont ceux de la surface (256 px × 32 bits) : `BitBlt` croit pouvoir lire 600 lignes. Correction : `_SetDCBitPtr` doit aussi poser largeur, hauteur, pas et bpp de la surface.
- **Famille 3 : appel de méthode COM sur un pointeur NUL** (`demo.exe` de resurrection : `mov ecx,[eax]` avec EAX = 0 lit l'IVT, d'où l'adresse `F000000C` ; même signature `F0000050` (lgr), `F000000C` (tp64k), `F0000080` (3s-money après correctif)) : un objet DirectX (DirectDraw/Direct3D/DirectInput/DirectSound) n'a pas pu être créé, le programme ne le vérifie pas.
  À instruire par programme : quelle interface (voir `[ecx+N]` : N donne la méthode) et quelle création a échoué.
- **Autres** : `haetten` (`gdi32.dll+3582`, écriture à F0000140, non élucidé), 2 × `glut32.dll+F320` (adresse B4010300), 2 × `kernel32.dll` (DKRNL32 : `steam`, `timeloss`, pointeurs aberrants), 1 × « HLT with interrupts disabled » (`gerbera`), 2 × `C000001D` à `B7:13` (`cashcow`, `rpl_book` : saut à l'adresse 0x13).
- **Fork** : `DGDI32.DLL` reconstruit (script `build-linux/build-dgdi32.sh`, bibliothèques d'import de HXDEV224 vérifiées par SHA-256 ; différent d'un octet près entre deux constructions, horodatage) ; release `v2.24-bare86.2` (DPMILD32.EXE + DGDI32.DLL). `RASTERCAPS` (patch binaire de Bare86 jusque-là) est maintenant dans les sources du fork.
  `src/runtime.rs` (`ensure_fork_files`) télécharge les deux (SHA-256 vérifié) à la place des binaires officiels connus. ~~PR amont possible plus tard (assistée par LLM, à discuter avec l'utilisateur ; non préparée)~~ (abandonné : pas de PR vers l'amont, décision du 2026-12-08).

### Famille « GetDC » et objets DirectX nuls (2026-11-26)
- **Famille 2 (WURST) : l'hypothèse « GetDC de surface hors écran » était FAUSSE** (le programme n'importe que `GetDC` de USER32 et `StretchDIBits`, pas DirectDraw). Vraie cause : `StretchDIBits` (DGDI32, `STRETCH.ASM`) crée un DC compatible et ne remplace que bpp, pas et bits : largeur/hauteur restent celles de l'écran (800×600), donc `BitBlt` lit 600 lignes dans un bitmap de 256 ;
  de plus le pas n'était pas aligné sur un mot double et une DIB à hauteur positive (bas en haut) était dessinée À L'ENVERS. Corrigé dans le fork (largeur/hauteur de l'en-tête, pas aligné, drapeau `DCF_BOTTOM_UP`) : WURST affiche son image (256×256, à l'endroit).
  **Limite connue** : `StretchBlt`/`StretchDIBits` de HX ne REDIMENSIONNENT pas (« there is no stretch in size implemented as of yet ») : WURST demande 264×283 d'une image 256×256, on la voit à l'échelle 1. Une vraie mise à l'échelle (au plus proche voisin) serait utile à beaucoup de démos : à faire. La déclaration `RC_STRETCHBLT/RC_STRETCHDIB` de `RASTERCAPS` (patch de Bare86 pour Half-Life) est donc généreuse ; le README du fork le dit.
- **Objets DirectX nuls : interface manquante = DIRECT3D** (HX n'a AUCUNE interface Direct3D ; son DDraw accepte seulement `IDirectDraw`, `2`, `4`, `7`) :
  `resurrection` (`demo.exe`), `tp64k` (dxm-mental_excession) et `lgr` : `QueryInterface(IID_IDirect3D7 = F5049E77-4861-11D2-A407-00A0C90629A8)` renvoie `0x80004002` (E_NOINTERFACE), le programme ne vérifie pas et appelle une méthode sur un pointeur NUL (lit l'IVT : `F000xxxx`) ;
  `contour` : `IDirectDrawSurface::QueryInterface(IID_IDirect3DTexture2 = 93281502-8CF8-11D0-89AB-00A0C9054129)` → erreur, même issue. Les signatures `F000000C/F0000050/F0000080` (IVT + décalage de méthode) sont donc, pour ces programmes, un symptôme de Direct3D absent.
  **`3s-money` est différent** : aucun appel DirectX n'échoue ; un `Unlock` (méthode 32 de `IDirectDrawSurface`) sur le tampon arrière `0x2702C8` plante parce que la table virtuelle de cet objet vaut alors `F0000000` (objet écrasé ; le premier `Unlock` est valide). Cause de l'écrasement NON trouvée (les points de surveillance en écriture ne montrent, dans ce qui a été lu, que l'initialisation de DDraw).
  `flt-r0x` : `Restore()` renvoie `E_NOTIMPL` puis plante dans son propre code (adresse AC84BC), non instruit.
- **Méthode (réutilisable)** : DDRAW de HX reconstruite en mode trace (`-D_DEBUG`) ; la trace passe par `OutputDebugStringA` = `INT 41h AX=2`, que rien ne traite ici ; `tools/hx-build/dll-build-debug.sh` + `dbgstub.asm` réécrivent la macro `@trace` (copie locale de `MACROS.INC`) pour écrire sur la sortie d'erreur DOS : tout apparaît dans `hxstderr.log` du dossier du programme (chaque appel DirectDraw et son code retour).
  `tools/win32-diag/ddraw-trace.py` lance la liste des programmes en exception et décode les IID ; `iid.py` nomme les IID connus. Chemins `/tmp` en dur (outils de bureau, pas de produit). UPX : `upx-lx` (variante Linux de l'utilisateur) NE décompresse PAS les PE (« not packed by UPX »).
- **Fork** : release `v2.24-bare86.3` (DPMILD32 + DGDI32 avec `StretchDIBits`) ; `src/runtime.rs` la télécharge et met à jour les DGDI32 de la `.2` ; 45 démos qui marchaient : à re-vérifier avec cette DGDI32 si le temps le permet (le correctif `StretchDIBits` ne touche aucune des 45, qui n'appellent pas `StretchDIBits`).
- **Suite logique** : (1) mise à l'échelle de `StretchBlt` ; (2) Direct3D 7 : aucun travail existant sous HX trouvé, gros chantier (au minimum `QueryInterface` honnête ET un périphérique qui échoue proprement plutôt qu'un pointeur nul : les programmes qui testent le résultat s'arrêteraient avec un message au lieu d'un plantage) ; (3) `DialogBoxParam`.

### UPX officiel (2026-11-26)
`upx-lx` (UPX maison de l'utilisateur, Linux/amd64, multi-thread) ne gère pas les PE ; l'UPX officiel 5.3.1 est dans `~/.local/opt/upx-5.3.1/upx` (hors PATH) et décompresse les intros packées (`upx -d -o sortie.exe entree.exe`) : `lgr`, `tp64k`, `3s-money`, `flt-r0x` → analyse statique possible (`objdump -d`, mêmes adresses qu'en mémoire).
Premier résultat sur `3s-money` : le tampon arrière est dans la variable globale `0x431A08` ; le code à `0x40C73D` la remet à zéro (`andl $0,0x431a08`) avant de passer son adresse à `GetAttachedSurface` ; le `Unlock` fautif (`0x40C9BD`) la relit et la trouve à 0 : une réinitialisation a eu lieu, ou un chemin d'erreur est pris, sans que la trace DDraw montre de `Release` ou de second `CreateSurface` (piste : lire la fonction qui contient `0x40C72E`-`0x40C88F`).

### StretchBlt / StretchDIBits : mise à l'échelle FAITE (2026-11-26)
- Fork : `SrcEmu/DGDI32/STRETCH.ASM` (commit « StretchBlt and StretchDIBits scale »), release `v2.24-bare86.4` (DGDI32 `19674b98…25af3`). Plus proche voisin, `SRCCOPY`, sources de 8/16/24/32 bits : le rectangle source est rééchantillonné ligne par ligne dans un bitmap temporaire (taille de la destination, limitée à celle du DC destination) de MÊME orientation que la source, puis `BitBlt` le copie (la conversion de couleurs reste dans `BitBlt`) ; mêmes tailles, autre ROP, 1/4 bits, tailles ≤ 0 : `BitBlt` comme avant.
  `StretchDIBits` : l'origine du rectangle source d'une DIB de bas en haut est son coin inférieur gauche (Windows) ; converti en ordonnée depuis le haut.
- Test : `c/tests/win32/stretch.c` (+ `stretch.exe` versionné, construit par `c/build.sh` avec `wcl386 -bt=nt -l=nt_win`) et `tests/hx_stretch.rs` : image 4×4 32 bits étirée en 160×160, sous-rectangle 2×2 bas-gauche ; vérifie échelle, orientation et sous-rectangle. Le test ÉCHOUAIT avec la DGDI32 de la release `.3` (sans mise à l'échelle) et passe avec la `.4`. `hx_desktop` passe aussi.
- Les teintes sont fortement déformées par la conversion vers la palette 8 bits de HX (le rouge pur donne (16,0,0), le blanc (16,44,44)) : `_col24to8` de DGDI32 ou la palette du bureau ; NON examiné, à regarder si des démos paraissent ternes.
- WURST : l'image 256×256 remplit maintenant le rectangle 264×283 demandé. Les 45 démos de référence n'appellent ni `StretchBlt` ni `StretchDIBits` (imports vérifiés) ; non relancées avec la `.4`.

### Conversion de couleurs vers l'écran 8 bits : CORRIGÉE (2026-11-26) — fork `v2.24-bare86.5`
Symptôme (test `stretch.exe`/`px2.c`) : image 32 bits sur le bureau 8 bits aux couleurs fausses (rouge pur → (16,0,0), blanc → (16,44,44), gris → rouge clair). Quatre causes empilées, trouvées par dump de la table au point d'arrêt de `blt32to08` (`BARE86_HWBP`, `dv EBX`) :
1. **VESA32 (`Src/VESA32/SETPAL.ASM`)** : lecture de la palette par les PORTS du DAC : le rouge lu est gardé dans `bh` mais l'entrée est complétée par `mov al,bl` (l'INDICE) : composante rouge = indice, à partir de l'indice 10 (`GetSystemPaletteEntries` : `10  10 252  84`). Deux branches (DAC 6 et 8 bits), corrigées en `mov al,bh`. La palette système que DGDI32 réécrit au DAC au démarrage était fausse partout.
2. **DGDI32 `BitBlt` vers l'écran 8 bits** : la table de couleurs du DC est la palette STOCK par défaut (20 entrées, le reste à zéro : « ELAP » = `PALE` en tête de table, `cntEntries = 0x14`) ; `_col24to8` parcourt 256 entrées → noir ou les 20 couleurs statiques. Corrigé : on utilise `g_syspal.ColorTab` (256 entrées) pour un DC écran de 8 bits.
3. **Ordre R/B** : cette table est au format `PALETTEENTRY` (R,G,B) alors que `_col24to8` reçoit `00RRGGBB` (ordre DIB) et comparait rouge et bleu en croix. Variable `g_bPalPE` posée par `BitBlt` (1 si DC écran) : `_col24to8` échange alors les rôles. Les DC mémoire à DIB 8 bits (`RGBQUAD`, B,G,R) sont inchangés.
4. (aucune autre : le test donne maintenant R,G,B,W,gris,jaune,orange justes.)
- Constructions : `build-linux/build-vesa32.sh` (nouveau ; JWlink ne résout pas les noms courts du `.RSP` sur ces objets : exports écrits avec les noms décorés `_Nom@N` relevés dans les objets ; même taille que la DLL officielle, 9216 octets) ; `build-dgdi32.sh` inchangé.
- Test : `tests/hx_stretch.rs` exige maintenant (à ±8) rouge, vert, bleu, blanc purs ; il passe avec les fichiers téléchargés (release `.5`).
- **Non-régression** : 45 démos de référence relancées : 40 avec contenu avant et après ; comparaison fine des images finales : 12 identiques, les autres diffèrent surtout par l'animation ; `bitwise-array` (64k Remedy, ENTIÈREMENT NOIRE jusqu'ici, voir 2026-11-25) AFFICHE maintenant son logo « BITWISE » (gain réel). `sprite`, `101_by_xaos` : même scène à un autre instant.
- Release `v2.24-bare86.5` : DPMILD32 + DGDI32 (`d41ae9fc…`) + VESA32 (`710540d6…`) ; `src/runtime.rs` télécharge les trois (SHA-256 vérifié) à la place des officiels et met à jour les DGDI32 des versions précédentes.
- À revérifier plus tard : les ~125 captures « sans texte » de `scan-win32b` étaient peut-être en partie dues à cette palette : un nouveau balayage Win32 mesurerait le gain.

### DialogBoxParam : FAIT (2026-11-26) — fork `v2.24-bare86.6`
- `SrcEmu/DUSER32/Dlgbox.asm` : `DialogBoxParamA/W` et `DialogBoxIndirectParamA` n'affichaient qu'une boîte « called » ; maintenant : `WM_INITDIALOG` (avec le paramètre d'initialisation), puis `WM_COMMAND`/`IDOK`, puis `IDCANCEL`, puis `WM_CLOSE`, jusqu'à ce que la procédure appelle `EndDialog` ; la fonction renvoie le code de `EndDialog` (1 si jamais fermée, pour ne rien bloquer) ; `EndDialog` fonctionne, y compris pour des boîtes imbriquées (liste de `DLGSTATE` sur la pile des appelants ; le « handle » est un pointeur opaque).
  Il n'y a toujours ni gestionnaire de dialogues, ni gabarit lu, ni contrôles : `GetDlgItem` etc. renvoient 0 comme avant (les procédures qui exigent de vrais contrôles ne feront pas grand-chose). `CreateDialogParam` (non modal) inchangé (renvoie 0).
- Construction : `build-linux/build-duser32.sh` (nouveau ; demande `wrc` d'Open Watcom pour les ressources de DUSER32 — curseurs — avec l'option `-zm` (format Microsoft, lisible par JWlink) ; libs de HXDEV224 ; `libc32u.lib` du dépôt). Même taille que la DLL officielle (43008 octets).
- Test : `c/tests/win32/dialog.c` (+ `dialog.exe` versionné, sous-système console : `c/build.sh` détecte « wcl386 -bt=nt -l=nt) » dans le source) et `tests/hx_dialog.rs` : `ok=42 flags=3 cancel=7 close=9 never=1 outer=5 inner=42` ; avec le DUSER32 officiel, le programme reste bloqué sur la boîte « called ».
- **Les 13 programmes** (`DialogBoxParam called` dans `scan-win32b`) : plus aucune boîte « called » (Venom : pas d'exécutable). Ce qu'ils montrent ensuite, 12 programmes :
  5 × `C000001D` à `B7:13` (saut à l'adresse 0x13 : backtothefuture, neveragain, slavery, abcdemo, + `cashcow`/`rpl_book` déjà vus : FAMILLE à instruire, 7 programmes au total) ;
  2 × `gdi32.dll+3582` écriture à `F0000140` (yxskaft, obs_dp ; même signature que `haetten`, 3 programmes : FAMILLE à instruire, probablement une écriture dans le LFB après un changement de mode) ;
  2 × « unsupported bits per pixel » (zelig, cv16380 : DirectDraw, mode demandé) ;
  1 × exception C++ MSVC `0xe06d7363` (`n_brain`) : `throw` non rattrapé, à instruire ;
  2 × écran vide sans message (glass, MP2) ; 1 × affiche `[ANA]` (ana_ana : peut-être sain).
- Familles du balayage restantes, par taille : saut à `B7:13` (7), écriture `F0000140` dans gdi32 (3), Direct3D 7 absent (4+), « unsupported bits per pixel » (2+), `GetClipCursor`/`joySetThresh` absents (USER32/WINMM : petits ajouts faciles), choix « Fullscreen? » (touches).

### Saut à l'adresse 0x13 : ÉLUCIDÉ (2026-11-26) — fork `v2.24-bare86.8`
`C000001D` à `B7:13` = un `call` à l'adresse 0 : le code exécuté est la TABLE DES VECTEURS (IVT) jusqu'à la première instruction invalide (octets `F0 50` à 0x13). Deux causes différentes :
1. **Mon identifiant de boîte de dialogue** (`DialogBoxParam` de la `.6`) : un pointeur opaque vers une structure de pile, que `SendMessage(hDlg, WM_SETICON…)` de HX lisait comme un objet de fenêtre (`backtothefuture`, `neveragain`, `abcdemo`, `slavery` plantaient À CAUSE DE MOI, après avoir été débloqués). Corrigé (`.7`) : la boîte est une vraie fenêtre cachée de classe `HXDlg` (sa procédure passe tout à la procédure de dialogue). `abcdemo`, `backtothefuture`, `neveragain` tournent ; `slavery` passe à une autre faute (écriture `F0000…`, accès dans son propre code). Test : `dialog.c` envoie `WM_SETICON` à sa boîte et lit son rectangle.
2. **`MSVFW32.DLL` absente de HX** (`cashcow`, `rpl_book`… : DrawDibOpen/DrawDibDraw/DrawDibClose via `LoadLibrary`/`GetProcAddress`) : le pointeur reste NUL et l'appel saute à 0. Nouvelle DLL du fork (`SrcEmu/MSVFW32/MSVFW32.ASM`, 14 fonctions DrawDib ; `DrawDibDraw` passe par `StretchDIBits`, qui redimensionne ; −1 = taille du bitmap, `lpBits` nul accepté, origine du rectangle source en HAUT à gauche). Pas de fonctions de compression (IC…), de capture ni d'AVI.
   Bare86 l'INSTALLE si elle manque (`ensure_fork_files`, liste de binaires officiels vide). Test `tests/hx_drawdib.rs` + `c/tests/win32/drawdib.c` (LoadLibrary comme les démos ; couleurs, sous-rectangle, `lpBits` nul).
- Diagnostic : adresse de retour au sommet de la pile (`dv` à ESP sous `BARE86_HWBP=13`) → appel depuis le code de l'application ; octets désassemblés avec `objdump -D -b binary -mi386 --adjust-vma=…` après un `dv` ; la variable de pointeur de fonction était nulle ; les chaînes proches (`MSVFW32.DLL`, `DrawDibOpen`) ont donné la DLL. (`cashcow` est packé avec un UPX trop ancien pour l'UPX officiel actuel : « obsolete version ».)
- Résultats : `cashcow` dessine ses images (bandes horizontales par endroits : non examiné) ; `ana_ana` affiche une scène 3D ; `rpl_book` arrive à « Can't access your whiteboard. Try changing desktop to 24/32 bits depth. » (DirectDraw : profondeur du bureau, autre famille).
- Familles restantes : écriture `F0000140` dans gdi32 (3 : yxskaft, obs_dp, haetten), Direct3D 7 (4+), « unsupported bits per pixel » (2+), profondeur 24/32 bits exigée (rpl_book…), exception C++ `0xe06d7363` (n_brain), `GetClipCursor`/`joySetThresh` manquants, `slavery`.

### Écriture à `F0000140` dans gdi32 : ÉLUCIDÉ (2026-11-26) — fork `v2.24-bare86.9`
- Symptôme (`haetten`, `yxskaft`, `obs_dp`) : `C0000005` dans `gdi32.dll` (`SelectObject`), accès à `F0000140`. Trace (DGDI32 reconstruite en `-D_DEBUG`, `dbgstub`) : `SelectObject(00000030, 00AB0020)` puis `PatBlt(00000030…)` : le contexte d'affichage est `0x30`, pas `0x00AB0030` ; `F0000140` est simplement ce que `SelectObject` lit à l'adresse 0x30 (l'IVT).
- Cause : la procédure de fenêtre de ces démos fait `and eax,0FFFFh` sur `wParam` avant `DefWindowProc` (`WM_ERASEBKGND` : `wParam` = le DC). Habitude Win16/Win9x où les handles GDI tiennent sur 16 bits ; sous HX un handle est une adresse de 32 bits. (Trouvé par `SendMessageA(..., 0x14, 00AB0030)` suivi de `DefWindowProc(..., 0x14, 00000030)` dans la trace, puis en lisant le code de la démo : `25 ff ff 00 00`.)
- Correctif (DUSER32) : `GetDC` retient les 8 derniers DC ; `_RecoverDC` retrouve le handle complet d'une valeur < 0x10000 qui est le mot bas de l'un d'eux ; `DefWindowProc` l'applique à `WM_ERASEBKGND`. Les autres messages à handle coupé ne sont PAS récupérés (limite connue).
- Test : `c/tests/win32/erase16.c` + `tests/hx_erase16.rs` (fond rouge peint, pas d'exception ; échoue avec le DUSER32 de la `.8`).
- Résultats : `haetten`, `yxskaft`, `obs_dp` ne plantent plus. `haetten` affiche une fenêtre grise de réglages SANS ses boutons radio (« 22 Khz », « 44 Khz » : `CreateWindowEx` renvoie 0 : HX n'a pas les classes de contrôles standard BUTTON/STATIC/EDIT…) → la démo attend probablement un clic sur un bouton absent. `yxskaft` : message « Not enough… » (à lire). 
- NOUVELLE FAMILLE : **classes de contrôles standard absentes** (BUTTON, STATIC, EDIT, COMBOBOX, LISTBOX…) : toute démo à boîte de réglages faite de contrôles reste bloquée ou inerte. Gros chantier (contrôles + gestionnaire de dialogues avec gabarits) ; une première étape utile serait `BUTTON` (clic sur « Start »/OK) et `STATIC`.
- Outil : `duser-dbg-build` (DUSER32 en `-D_DEBUG`, modules qui ne passent pas recompilés sans trace : `keyboard.asm`) ; `/tmp/claude-1000/duser-dbg-build.sh` (volatil).

### Petits ajouts (GetClipCursor, joySetThreshold & Cie) : FAITS (2026-11-26) — fork `v2.24-bare86.10`
- **Méthode** : au lieu de deviner, comparaison SYSTÉMATIQUE des imports des 264 programmes Win32 (exe + DLL du dossier, tables d'import lues en Python, `/tmp/claude-1000/imp/scan.py`) aux exports des DLL de HX (clés : `DKRNL32→kernel32`, `DUSER32→user32`, `DGDI32→gdi32`, `DADVAPI→advapi32`, `DDDRAW→ddraw`…). Limite : les programmes PACKÉS (UPX, Petite) résolvent leurs imports à l'exécution par `GetProcAddress` : leurs noms n'apparaissent pas (c'est le cas de `GetClipCursor`, vu dans NoExit, absent de la liste statique).
- **Ajouts** : DUSER32 `GetClipCursor` (rectangle posé par `ClipCursor`, ou l'écran), `FrameRect` (cadre d'un pixel, vérifié au pixel près), `GetDCEx`, `HideCaret`/`ShowCaret`, `ExcludeUpdateRgn`, barres de défilement (`SetScrollInfo`, `GetScrollInfo`, `GetScrollPos`, `GetScrollRange`, `ShowScrollBar`, `EnableScrollBar` : aucune barre, valeurs neutres), `DrawEdge`, `DrawFrameControl` (rien n'est dessiné), `CheckRadioButton`, `SetMessageQueue`, `InsertMenuItemA`, MDI (`DefMDIChildProcA`, `DefFrameProcA`, `TranslateMDISysAccel`), `DefDlgProcA`, `CreateDialogIndirectParamA` (renvoie NULL comme `CreateDialogParamA`), `ActivateKeyboardLayout`, `Begin/Defer/EndDeferWindowPos` ; DGDI32 `GetBrushOrgEx`/`SetBrushOrgEx`, `CreatePenIndirect`, `GetBkMode` ; WINMM `joySetThreshold` (`joyGetThreshold`, `joyConfigChanged` ; pas de manette : `MMSYSERR_NODRIVER` comme les autres `joy*`), `waveOutSetPlaybackRate`/`Get…` (non supporté), `timeGetSystemTime`.
- **Test** : `c/tests/win32/smallfuncs.c` IMPORTE ces fonctions statiquement (sinon HX refuse de charger le programme) + `tests/hx_smallfuncs.rs` (résultats dans SMALL.TXT, cadre rouge vérifié aux 4 côtés). `c/build.sh` lie maintenant `winmm.lib`.
- **WINMM** : demande l'import de `SB16.DLL` dont la bibliothèque d'import n'est pas dans HXDEV ; `build-linux/build-winmm.sh` déclare les imports à l'éditeur de liens (`import '_SndPause@0' 'SB16.DLL'.SndPause`, noms décorés relevés dans les sources de SB16) — la tentative de fabriquer une bibliothèque d'import à la main (format court Microsoft, deux membres d'index, `//`) n'a PAS été lue par JWlink. Piège : sans `.DLL` dans le nom du module, l'import s'appelle `SB16` et DPMILD32 répond « File not found error ». Le `WINMM.DLL` officiel est dans `HXGUI`, pas `HXRT`.
- **Pas fait** (compteurs sur les 264 programmes) : `ImageList_*` de COMCTL32 (4 à 6 programmes, des applis MFC), `EnumFontsA` (2), `CoBuildVersion` (4)/`IsEqualGUID` (3) d'OLE32, `SetBrushOrgEx`… (fait), `ChooseColorA` (2). Autres DLL absentes de HX, par nombre de programmes : `d3d8.dll` (22 !), `wininet.dll` (11), `d3drm.dll` (7), `d3dxof.dll` (5), `avifil32.dll` (4), `dinput8.dll` (2), `glide3x.dll` (1).
- **À noter** : Direct3D 8 (`d3d8.dll`) pèse 22 programmes statiques : plus que les 4 de Direct3D 7 vus au traçage DDraw. Gros chantier ; aucun travail existant sous HX connu.

## TROUS DU BALAYAGE DOS — À COMBLER (consigné le 2026-11-26 à la demande de l'utilisateur ; sujets évoqués la veille)
Les démos DOS sont majoritaires jusqu'à fin 1998 (tableau « Part des démos Windows selon la période » plus haut : CD 27-33 : 299 DOS pour 2 Win32 ; CD 34-45 : 126 pour 11) : la fiabilisation du balayage DOS pèse donc plus que le Win32 pour ces années. Quatre chantiers :
1. **Démos de 1997 (CD 27 à 33, sept. 1997 → mars 1998) à peu de captures : À RELANCER.** `scan-full` : 371 éléments sur ces CD, dont **94 à moins de 5 scènes et 26 à 0 scène** (chiffres d'avant les reprises du 25/11, qui en ont déjà corrigé une partie : refaire le décompte). Causes déjà connues : anciennes erreurs « pick » (12 éléments, tous au CD 27), catégories qui ne sont pas des démos (`GAME100K`, `MULTICHA`), archives incomplètes (données absentes), exécutable choisi qui n'est pas la démo. À relancer avec les règles de capture actuelles de `survey.py` (plafond adaptatif, détection de boucle, `prep`, `--probe`).
2. **1998 : captures IDENTIQUES avec un texte bleu « future dimension » (AMB98).** Constat vérifié le 2026-11-26 : 8 éléments (`cd35_AMB98_{grtc_x_mbeast, infs_x_amb98, mfst_x_higher, mfst_x_oxygen, mfst_x_weknow, mfst_x_zero, mmul_x_ambiva}`, `cd36_am98_xamb`) ont tous `exc-whq.exe` comme exécutable principal, 213 ou 214 « scènes » identiques (l'image « Future Dimension » + un numéro de téléphone, bruit animé) et `exc-info.exe` en `others` (jamais lancé) ; 5 autres éléments portent `exc_whq.exe`. C'est une PUBLICITÉ de groupe (même nature que `cfxadv.com`, déjà repéré) choisie à la place du contenu de la démo.
   **À faire** : écarter ces exécutables « publicitaires » du choix de l'exécutable principal (liste de noms : `exc-whq`, `exc_whq`, `cfxadv`, à vérifier `#pitrlz#.exe` (17 éléments), `guide.exe`, `demo.exe` d'une taille type…) et lancer les AUTRES (`exc-info.exe`, ou le reste de l'archive) ; refaire un contrôle de doublons d'images médianes sur toute la collection (groupes de ≥ 3 éléments à image identique : le script de la section a trouvé ces 4 + REHASH, dracula…, `tg98/3dfx`, `bazar`, `i_want_t`).
3. **Démos jamais testées parce qu'elles sont DANS des archives** : (a) archives à plusieurs exécutables dont un seul est lancé : **213 éléments sur 774, ≥ 354 exécutables jamais capturés** (chantier décrit dans « Démos vides : causes mesurées » : `survey.py` doit lancer CHAQUE exécutable, un sous-élément par exécutable) ; cas extrêmes `cd36/ms98/demo.zip` et `cd36/tg98/demo.zip` (12 autres chacun), `juggler_2001_final.zip` (12 versions d'une 4K) ; (b) conteneurs d'archives IMBRIQUÉES classés « hors sujet » (`AM98/in4k`, `MS98/demo`, `classify.py`) dont le contenu n'a jamais été ouvert : à dépaqueter récursivement puis traiter comme des éléments.
4. **Démos longues ou riches en scènes : dépasser le plafond de 48 captures.** Le plafond (`--max-frames`, voulu, réparti sur toute la durée) a été complété le 25/11 par la règle de densité (une scène toutes les 5 s ou moins : toutes gardées, jusqu'à 300) ; les éléments déjà traités avant cette règle restent plafonnés à 48 : liste à recalculer (`kept > 48`, `cap == 48`, pas de `loop`, dans les `results.jsonl` récents ; `/tmp/claude-1000/dense-a-refaire.txt` était volatil) et à relancer. Les `results.jsonl` de `scan-full` n'ont pas encore le champ `cap` : on repart des plus anciens (CD 27 à 63).
- Méthode commune : (a) une exécution par EXÉCUTABLE, (b) liste d'exécutables « publicitaires » à écarter, (c) refaire le décompte « < 5 scènes » par année, (d) garder les `results.jsonl` anciens (`scan-full`) intacts et écrire dans de nouveaux dossiers (`scan-dos2`…), comme pour `scan-win32c`.

### Outillage DOS prêt (2026-11-26) — rien n'est encore lancé (balayage Win32 `scan-win32c` en cours, 4 machines en parallèle)
- `tools/survey.py` : (1) `AD_NAMES` : les exécutables publicitaires `exc-whq`/`exc_whq`/`cfxadv` ne sont plus choisis comme exécutable principal quand l'élément en a d'autres (chantier 2) ; (2) `--exe-list FICHIER` : « élément<TAB>exécutable dans l'élément » par ligne ; lance CET exécutable, un résultat par ligne (identifiant `élément__exécutable`, champ `only`), à reprise comme le reste (chantier 3a).
- `CD PC Team/exe-list-dos.tsv` : **276 exécutables jamais lancés dans 133 éléments**, tirés du champ `others` de `scan-full` (installations/configurations/lecteurs écartés : 78 ; publicités écartées). Par CD : 36 (75), 29 (54), 71 (23), 31 (22), 32 (15), 59 (14), 50 (13), 57 (11). Limite : `others` est tronqué à 12 par élément (4 éléments concernés) ; les exécutables Windows de la liste sont notés `win32` (non lancés sans `--win32`).
- Commande prévue (après le balayage Win32) : `python3 -I tools/survey.py --src "CD PC Team/dos-demos" --out "CD PC Team/scan-dos2" --exe-list "CD PC Team/exe-list-dos.tsv" --full --limit 600 --every 2 --idle 60 --jobs 4 --probe 25 --profiles "CD PC Team/profiles.json"` (mêmes réglages que `scan-win32b`, binaire figé comme `tools/sweep-win32.sh`).
- Reste à outiller : (a) archives imbriquées (chantier 3b) ; (b) décompte « < 5 scènes » par année et liste des éléments de 1997 à relancer (chantier 1) ; (c) liste des éléments plafonnés à 48 (chantier 4) ; (d) contrôle de doublons d'images médianes sur toute la collection (chantier 2).

## Trace de ce qui pousse le CPU très haut — OUTILS + PREMIÈRE CORRECTION (2026-11-26, à la demande de l'utilisateur ; optimisation = chantier de seconde phase)
- **Ce qui existait** : `survey.py` échantillonne le CPU de Bare86 toutes les 0,5 s (`cpu`, `cpu_peak`, `cpu_peak_at`, `cpu_hot` : part du temps au-dessus de 0,9 cœur) dans chaque `results.jsonl` (722 éléments mesurés sur 774 pour `scan-full`, 263 sur 264 pour `scan-win32b`). Mais rien ne les rassemblait ni ne gardait le POURQUOI.
- **`tools/cpu-report.py`** → `docs/cpu-hotlist.md` (à régénérer après chaque balayage ; plusieurs `results.jsonl` possibles) : par balayage, nombre de programmes « chauds » (cpu_hot ≥ 0,5) et leur tableau, en deux familles : **« attente ? »** (CPU haut ET écran figé / arrêt pour inactivité / ≤ 2 scènes : boucle d'attente probable, que Bare86 pourrait endormir : piste la plus rentable) et **« calcul »** (CPU haut ET l'écran bouge : travail réel, relève du JIT, du bridage `--mips`, de la machine).
- **`tools/cpu-profile.py`** → `cpu-profiles.jsonl` à côté des résultats : relance les N programmes les plus chauds 20 s avec `--stats` (survey.py arrête le programme par un signal et Bare86 n'écrit ses compteurs qu'à sa fin normale, donc ils ne sont pas dans les résultats) et range un résumé : exits/s, appels à l'hôte/s, irq/s, nombre d'endormissements, instructions interprétées, jit, ports les plus lus. `cpu-report.py` les ajoute au tableau.
- **Constats chiffrés (premier rapport)** : `scan-full` (DOS) : **39 programmes chauds sur 774, dont 24 « attente ? »**, CPU moyen 0,24 cœur ; `scan-win32b` : **87 chauds sur 264, TOUS « attente ? »** (CPU moyen 0,37 cœur) : les démos Win32 qui échouent (boîte d'erreur) attendent une touche en occupant un cœur pendant des minutes.
- **Première cause trouvée et corrigée** : la boucle d'attente de HX (boîte de message, écran d'erreur) appelle sans cesse `INT 2Fh AX=1680h` (« libérer la tranche de temps ») en alternance avec `INT 21h AX=4400h` ; Bare86 répondait aussitôt (57 000 appels à l'hôte/s, aucun endormissement : `idle_poll` n'était pas appelé pour `INT 2F/16`, et `INT 21h/44h` remettait son compteur à zéro). `src/machine.rs` : `INT 2Fh AH=16h` appelle `idle_poll(false)` ; `INT 21h AH=44h` est neutre. Boîte de message en attente : **1,00 → 0,09 cœur**, réaction à une touche inchangée (2,03 s pour une touche à 2 s). Test `tests/hx_idle.rs` (+ `c/tests/win32/msgbox.c`) : mesure le temps CPU du processus Bare86 sur 8 s, exige < 0,35 cœur ; il tombe à 0,99 sans la correction. Piège de test : `Stdio::null()` ferme l'entrée standard et la fin de fichier VALIDE la boîte : garder un tube ouvert.
- **Autres profils déjà relevés (exemples, DOS)** : `durangoparty2k_fastcoding_differential` 0,99 cœur : 86 000 sorties KVM/s, 858 000 écritures du port `3C9h` (palette : fondus) et 30 millions d'instructions INTERPRÉTÉES (chemin lent : candidat JIT) ; `JUMPER97_64K_SBSLEEP` 0,96 cœur : 180 000 sorties/s, **1,7 million de lectures de `3DAh`** (attente du retour de balayage : boucle à endormir : 4 endormissements seulement), irq 746/s ; `ANTIQ297…MCP_SPLA` : 0,01 cœur (ne reproduit pas la mesure du balayage).
- **À faire (seconde phase, optimisation)** : (1) relancer `cpu-profile.py` sur les 15 plus chauds de chaque balayage (DOS et Win32 `scan-win32c`) après le balayage en cours, et ranger les causes par type : attente par `3DAh`/clavier/minuterie (endormir), fondus de palette (`3C9h` : sorties à regrouper), code interprété (JIT), appels hôte (autres INT d'attente) ; (2) pour chaque type, un correctif général + un test comme `hx_idle` ; (3) comparer le CPU moyen avant/après sur `scan-win32c` : objectif ≪ 0,37 cœur.
- **Mesure du balayage Win32 en cours** (`scan-win32c`) : lancé AVANT cette correction (binaire figé `bare86-sweep-scan-win32c`) : ses chiffres de CPU sont donc « avant » ; refaire un balayage ou `cpu-profile.py` pour le « après ».

## Balayage Win32 `scan-win32c` terminé (2026-11-27)

- **Bilan (264 éléments)** : ≥ 4 scènes : 46 → 64 (≥ 10 scènes : 62) ; CPU moyen 0,37 → 0,27 cœur ; programmes chauds 87 → 55 (tous « attente ? » ; balayage lancé AVANT la correction `INT 2Fh`). Liste régénérée : `docs/cpu-hotlist.md`.
- **Régressions (13 éléments perdent ≥ 3 scènes)** : cause principale **mémoire** : `madeby.exe` (BSS de 32 Mo) et `le petit prince` finissaient en triple faute dans HDPMI à 64 Mo (HX charge toute l'image BSS comprise). Correctif `b33320d` : sans `--mem`, 256 Mo pour un programme Windows ; test `tests/hx_bigbss.rs`. Relances : madeby 1→44, kprincefinal 1→302, whiskey 20→87, unet 1→82, doas 16→52, sprite 22→445, taz_mexicana 64→67.
- **`jx_exinf.exe` (COVEN2000/demo) : 38 → 3 scènes, NON corrigé.** Démo OpenGL qui appelle `DialogBoxParamA` (réglages). Avec les DUSER32/DGDI32/VESA32 officiels elle s'anime ; avec notre DUSER32 elle reste noire après « Loading » (bisect : DUSER32 seul en cause). Hypothèse NON vérifiée : notre `DialogBoxParam` envoie `IDOK` sans vrais contrôles (liste déroulante/boutons absents) et la démo lit un réglage vide → mauvais mode. Piste : contrôles standard minimaux (COMBOBOX/BUTTON/EDIT/STATIC) — chantier déjà listé.
- Outil : `tools/sweep-dos.sh NOM` (balayage des 276 exécutables de `exe-list-dos.tsv`, binaire figé) ; lancé le 2026-11-27 dans `scan-dos2`.
- Diagnostic utile : à l'arrêt « triple fault » l'état du vCPU est déjà remis à zéro (registres illisibles) ; comparer `--trace-int` avec/sans fork, et `XDG_DATA_HOME` sur une copie de HX (ajouter un octet nul au fichier officiel pour que Bare86 ne le remplace pas).

### Exécutables « publicitaires » dans `exe-list-dos.tsv` (2026-11-27, signalé par l'utilisateur)
- **Constat** : dans `scan-dos2`, des éléments d'archives différentes ont les MÊMES captures (`AI_SPICE.ZIP__#pitrlz#.exe` = `CN_G.ZIP__#pitrlz#.exe` ; `FL-DOP2.ZIP__izxcppkm.com` = `INF-FRM.ZIP__uicliznd.com`). Ce ne sont pas des démos : `#PITRLZ#.EXE` (14 676 octets, CRC 92695dc8, présent dans 19 archives du CD 29), `!ART!.EXE` (6 archives du CD 31) et les `.COM` à nom aléatoire (`izxcppkm.com`, `uicliznd.com` : 2578/2524 octets) sont des programmes publicitaires/étiquettes de distributeur glissés dans l'archive ; la vraie démo (`SPICELES.EXE`, `DOP2.EXE`) est déjà passée au balayage `scan-full`.
- **Cause** : la liste `others` de `scan-full` contenait tout ce qui n'était pas l'exécutable principal, publicités comprises (filtre `AD_NAMES` limité à AMB98).
- **Actions** : `AD_NAMES` étendu (`#pitrlz#`, `!art!`) ; `exe-list-dos.tsv` 276 → 244 lignes (sauvegarde `.bak-276`) : un seul représentant par fichier identique (CRC identique dans plusieurs archives : 8 fichiers, 40 lignes) et aucun pour les deux publicités connues ; balayage `scan-dos2` relancé (reprend, 57 faits dont 11 `#pitrlz#`, à ignorer). Les `.COM` à nom aléatoire ne sont pas détectables par le nom : à repérer après coup avec **`tools/dup-shots.py scan-dos2`** (groupes d'éléments aux captures identiques, avec leur exécutable).
- Limite : seuls 144 des 276 exécutables ont un CRC lisible (archives ZIP) ; les autres (dossiers, RAR, LHA) n'ont pas pu être comparés.
- **Vérifié le 2026-11-27 (crainte : perdre la vraie démo)** : dans `scan-full`, 17 éléments avaient `#pitrlz#.exe` comme exécutable principal (CD 28 et 29) et 44 un exécutable publicitaire en tout (`#pitrlz#`, `!art!`, `cfxadv`, `exc-whq`). Pour tous ceux dont l'archive contient une autre démo (`water.com`, `aa_1kint.com`, `szarbump.com`…), l'autre exécutable est dans `exe-list-dos.tsv` : la vraie démo est donc relancée par `scan-dos2` et n'est pas perdue ; les 13 restants (`exc-whq` + `exc-info.exe`, séries `X_*`) sont des images/musiques sans démo. Il y a aussi les `.COM` polymorphes à nom aléatoire de BIZ97 (`izxcppkm`, `uicliznd`, `bentlhyu` : 2524–2580 octets, contenu différent à chaque archive, même écran publicitaire « 8 lines v34/ISDN » ; l'archive porte un `-I-ACE-Z-.XC`) : seules les captures les trahissent → `tools/dup-shots.py`.
- `tools/dup-shots.py scan-full` : 38 groupes ; hors `exc-whq`, ce sont des doublons légitimes (même démo dans deux archives, séries de magazines `PAIN*`, `shine#`), aucun autre exécutable publicitaire à craindre dans `scan-full`.
- **`ZMEP5.EXE` (CD 28, EUS97/IN4K : CLMINTRO, PIEINTRO ; signalé par l'utilisateur)** : fichier identique octet pour octet (3504 octets, compressé « LZ91 ») dans les deux dossiers ; il affiche le logo « EUSKAL » (jaune) : c'est l'écran du parti Euskal Party livré avec chaque intro, pas la démo (`INTRO.EXE`, `PIE.EXE`, déjà passées dans `scan-full`). Ajouté à `AD_NAMES` (`zmep5`). Ma déduplication par CRC ne couvrait que les ZIP : vérifié aussi les dossiers (SHA-256), c'est le seul doublon de ce type dans la liste. Résultats `scan-dos2` de ces deux éléments à ignorer.
- **Règle à retenir** : tout exécutable « secondaire » est suspect s'il apparaît à l'identique (ou avec les mêmes captures) dans plusieurs archives d'un même événement ; contrôle final par `tools/dup-shots.py` avant d'interpréter `scan-dos2`.
- **`VNT.EXE` (CD 28 et CD 32, `M_MELONI.ZIP` ; signalé par l'utilisateur)** : PKLITE, 7937 octets daté de 1996, texte seul : « Note: This addy didn't contain shadebobs or donuts, chromefaces or ducks » (publicité de BBS) puis retour au DOS (1 capture). Cas différent des précédents (pas de captures communes avec d'autres archives, mais deux copies de la même archive) : la vraie démo, `MELONI.EXE` (288 et 292 scènes), est déjà dans `scan-full`. Ajouté à `AD_NAMES` (`vnt`) ; résultats `scan-dos2` correspondants à ignorer. `dup-shots.py` ne l'attrapera pas : repérer aussi les exécutables à 1 capture / texte seul / sortie immédiate.

## Catalogue des résultats (décidé le 2026-11-27 ; à construire après `scan-dos2`)
- **But** : réunir les résultats des ~22 dossiers `scan-*` (nommages différents : `scan-full` = dossier par élément, `scan-dos2` = `élément__exécutable`) sans rien déplacer ni supprimer.
- **Index maître** `catalogue.jsonl` : une ligne par (élément, exécutable) : dossier de captures RELATIF à `CD PC Team`, source du balayage, date, statut, scènes, CPU, année, classe (démo / publicité / outil / installateur / visionneuse / image-musique), meilleur résultat retenu et raison, étiquettes manuelles (« à revoir », « mauvais exécutable »…). Les exclusions sont motivées, jamais silencieuses.
- **Pas de liens symboliques** : le disque est en NTFS (`ntfs3`) ; Windows les lit mal, les chemins absolus Linux n'y valent rien. Pages HTML avec chemins relatifs (`../scan-full/shots/…`) : aucune copie, aucun risque d'écraser. Noms contenant `#`, `!`, espaces finaux : signalés, pas renommés sans accord.
- **Aspect** : reprendre celui du site personnel (`~/Dev/pageperso` : HTML statique, `index.css`, polices JetBrains Mono, fond `#222021`, titres `#a7bfb3`, texte `#169179`, liens `#9db07a`, accent orange, menu à listes déroulantes, titre « The Orange Nerd »), pour une intégration future : menu Computers → rubrique demoscene → page par ANNÉE puis par DEMOPARTY → page de la démo (planche, captures, lien pouet.net, aucun exécutable distribué). Génération statique par `tools/catalogue.py` depuis `catalogue.jsonl` ; le CSS du site est référencé, pas dupliqué (chemin configurable).
- **Ordre** : outil + essai sur `scan-full` et `scan-dos2`, structure présentée à l'utilisateur AVANT la production complète ; tri des exécutables secondaires (doublons de captures, 1 capture / texte seul / sortie immédiate) à la fin de `scan-dos2`.

### `ebobr.zip` : mêmes captures pour les 11 démos (2026-11-27, signalé par l'utilisateur)
- **Cause** : `survey.py` lançait `RUNIT.BAT` (qui enchaîne `call briscols.exe`, `call rainbows.exe`, … les 11 démos) pour CHAQUE exécutable ; chaque dossier de `scan-dos2` rejoue donc la même série (captures : `C:\>call jplattic.exe`…). Dans `scan-full`, la seule exécution (via `briscols.exe`) est cette série entière. Ce n'est pas une publicité.
- **Correctif** : `survey.py` : pour un exécutable demandé précisément (`only`), un .BAT qui lance plus de deux programmes (collection) n'est plus utilisé. Dans `scan-dos2` seul `ebobr` est concerné parmi les 17 éléments lancés par un .BAT. Liste de relance : `CD PC Team/exe-list-ebobr.tsv` (11 exécutables) ; à lancer après `scan-dos2` dans `scan-dos3` ; les 10 dossiers `ebobr…__*.exe` de `scan-dos2` sont à ignorer.
- **Défaut de Bare86 trouvé en chemin** : `INT 10h AX=1B00h` (informations de fonctionnalité/état VGA, utilisée par des programmes compilés pour reconnaître une VGA) n'était pas gérée (« INT 10h AH=1Bh not handled », AL inchangé = « pas de VGA »). Ajoutée (`vga_info` dans `src/bios.rs`, test `asm/tests/vgainfo.S`).

## Complétion des interruptions BIOS/DOS (2026-11-27, décidée avec l'utilisateur : « la complétion est aussi importante que la fiabilisation »)
- **Constat** : `INT 10h AH=1Bh` manquait (cf. ebobr) ; revue du reste : en mode graphique, tout le BIOS texte (09h/0Ah/0Eh/13h) et le défilement (06h/07h) ne faisaient RIEN (garde `if s.text`), et les pixels (0Ch/0Dh) manquaient : un menu de setup en mode 13h, un `PRINT`, un écran d'erreur n'apparaissaient pas.
- **Fait (commit `3e289d8`)** : `src/bios/gfx.rs` : pixels (modes 13h, 0Dh, 0Eh, 10h, 12h, CGA 04h–06h), caractères depuis la police de INT 43h (nouvelle police 8×8 en ROM, `FONT_8X8` = F000:3000, tirée de la 8×16), défilement par pixels, `tty` dessine aussi pour le DOS (`INT 21h`) grâce à la VGA mémorisée par thread ; AH=11h AL=21h–24h (polices graphiques), AL=30h BH=3/4 (8×8), 0Bh, 04h, 14h, 12h BL=20h/37h/38h ; tests `asm/tests/gfxbios.S`, `vgainfo.S`.
- **Fait ensuite** : INT 14h (aucun port série : AX=8000h), INT 17h (imprimante prête, octets perdus), INT 16h AH=04h/09h/0Ah, INT 15h AH=80h–82h/83h (attente d'événement)/85h et services PS/2 absents sans message, INT 21h AH=03h/04h/05h, 1Bh/1Ch (allocation), 1Fh/32h (DPB : AL=FFh), 5Ch (verrou accordé), 5Eh/5Fh (réseau : erreur 1) ; test `asm/tests/biosmisc.S`.
- **Revue INT 21h** : 92 fonctions gérées ; restent absentes : 53h (traduction BPB), 64h, 69h, 6Dh, 6Eh (rarissimes). **INT 33h** : très complète. **INT 15h manette (84h)** : déjà servie par la machine.
- **Limites connues** : pages d'affichage ignorées pour les pixels/caractères graphiques ; modes 0Fh/11h (monochromes) et VBE : pas de dessin BIOS ; l'attribut de fond de 0Bh est seulement mémorisé dans la BDA ; polices utilisateur 11h/00h/10h en mode texte : acceptées sans effet.
- **À refaire** : relancer les démos dont le message était « INT 10h AH=… not handled » (ebobr : `scan-dos3`), puis juger l'effet sur les écrans de setup.
- **Résultat `scan-dos3` (ebobr, 2026-11-27)** : chaque démo tourne seule (~22 s puis retour au DOS), 4 à 12 scènes distinctes, `dup-shots.py` : 0 groupe. Le texte « CREATED BY JURAJ PAULIK » (quijotte) s'affiche désormais (texte BIOS en mode graphique). Reste `rainbows.exe` : 1 scène, écran noir, non terminée en 64 s → à examiner. `scan-dos2` terminé (198 éléments) : tri des exécutables secondaires à faire.

## Tri de `scan-dos2` (2026-11-27) — `tools/triage.py`, `docs/triage-scan-dos2.tsv`
- `tools/triage.py DOSSIER [--newer AUTRE]` classe chaque résultat (une ligne par identifiant ; la dernière fait foi : un balayage repris ajoute des lignes) : `pub`, `doublon` (via `dup-shots.py`), `outil`, `a-relancer` (message d'une fonction BIOS ajoutée depuis), `setup` (OCR : menu de carte son/configuration), `win32`, `court` (rend la main en < 12 s : les captures toutes les 2 s sont trop rares), `vide`, `peu`, `bon`, `remplace`.
- **Bilan `scan-dos2`** (219 identifiants) : bon 101, peu 10, pub 15, doublon 10, outil 6, a-relancer 4 (+ 12 relancés), court 20, vide 14, setup 6, win32 15, remplace 18.
- **Constat marquant** : beaucoup de « 1 scène » sont des intros 1K/4K qui se terminent en 4–5 s : avec une capture toutes les 2 s, il n'en reste qu'une. À relancer avec `--every 0.5` (`scan-dos4`).
- **Relances faites** : `scan-dos3` : ebobr (11) + 12 démos `win00` de PAIN0997/0897 (INT 10h 0Ch/0Dh : de 1 à 2–4 scènes). `scan-dos4` : les 20 « court » à 0,5 s ; `scan-dos5` : les 15 programmes Windows avec `--win32`. Listes : `exe-list-rerun1/2/3.tsv`.
- **À traiter à la main** : `setup` (sus_x/check.exe, d32_x/sinx.exe, juggler « GMIDI @ 3x0h? ESC for no music ») : trouver les touches ; `vide` (heresy « calculating scenes », chess32k menu, insomnia, urknall…) ; `outil` (s3vbe20, aweutil, restore.com, mouse.exe, dos32, P.EXE) : confirmer que ce ne sont pas des démos.

### Menus de son et relances `scan-dos4/5/6` (2026-11-27)
- **Profils par exécutable** : `survey.py` accepte la clé `élément|exécutable` dans `profiles.json` (archives imbriquées : un profil par archive ne distingue pas leurs exécutables) ; la sonde y enregistre aussi sous cette clé. Sauvegarde : `profiles.json.bak-before-sound-menus`.
- **Touches trouvées** : MIDAS (`sus_x/check.exe`) : 9 × bas puis Entrée = Sound Blaster 16 ; Useless Sound System (`d32_x/sinx.exe`) : Entrée (carte SB16 par défaut), Entrée (port 220), Entrée (IRQ 5), 2 × haut puis Entrée (DMA 1), Entrée (44100 Hz) → 200 scènes ; `juggler` (GMIDI) : Échap = sans musique.
- **`scan-dos4`** (20 courts à 0,5 s) : 10 passent à 2–4 scènes ; **`scan-dos5`** (15 Windows) : 4 bons (heaven7w, varus compatible : 204, nicht), 3 peu ; le reste sort aussitôt (famille Win32 connue).
- **Verdicts manuels** (`docs/triage-notes.tsv`, lu par `triage.py`) : pub `prophecy.exe` (BBS Prophecy) ; outils `pbpt_pv.exe` (« needs windows »), `m2.exe` (aide du megademo EXTERN), `varus w2k/w98/wme.com` (lanceurs d'une démo Windows), `!trivia.exe` (texte seul).
- **À étudier (défaut de Bare86 probable)** : `ewox_dem.exe` (lancée par `dos4gw ewox_dem.exe`) : « Valid video mode not found » ; `luckyd.exe` : DOS/4GW « Mode not found » : deux démos du « loader system » balayent les modes VBE 100h–1F8h (4F01 répond OK pour chacun) sans en trouver un acceptable → reconstituer ce qu'elles cherchent (attributs, LFB, fenêtres). `kolakola.exe` : « Run under WIN95 ».

### VBE : « Valid video mode not found » (ewox) et « Mode not found » (luckyd) — résolus (2026-11-27)
- **ewox_dem.exe** (Gathering 98) : le code de SciTech (LFBPROF) calcule l'adresse linéaire de la liste des modes par `(ptr >> 12) + (ptr & 0xFFFF)`, ce qui ajoute le quartet haut du décalage : avec `F000:EA00` la liste était lue 14 octets trop loin (les 7 premiers modes sautés) ; les vrais BIOS ont un décalage < 1000h. **Correctif** : tous les pointeurs du bloc 4F00 (modes, OEM, fabricant, produit, révision) sont normalisés (segment:décalage avec décalage < 16). Trouvé en lisant le code de la démo au débogueur (l'achat de temps : l'outil `--trace-int` montre maintenant DI et le bloc rendu par 4F01 ; `BARE86_HWBP_W=rw` surveille aussi les lectures).
- **luckyd.exe** (BugX, Mekka 98) : son source `main.c` est dans l'archive : `BugxModeCode(400,300,16)` = mode 400×300 en 16 bits, absent de la liste. **Correctif** : modes 400×300 (8/15/16/24/32 bits : 137h–13Bh).
- Les deux démos tournent (scène 3D, logo THX). Test : `asm/tests/vbeinfo.S`.
- **Autres trouvailles par OCR des éléments à 0–2 scènes de `scan-full`** (78) : `clinique.exe` (rpl_clin.zip, CD 48) : menu « select your video mode » → profil `2` (320×240, 16 bits), à relancer ; `scenial4.exe` (CD 31) : « Cannot initialize 64kb color mode / install UNIVBE » après des sondes `INT 10h AH=6Fh/5Fh` (détection de chipsets, jamais de VBE 4F00) → hors de portée pour l'instant.
- **Relance groupée des profils nouveaux (2026-11-27)** : `scan-dos7` : clinique 1 → 51 scènes (touche `2`), luckyd 132 scènes ; `scan-dos8` : ewox_dem.exe 257 scènes (219 images distinctes), arrêtée par la limite après 2219 s (démo longue ; profil par exécutable `{wait:900000}` : Entrée à 3 s la faisait quitter).

## Périmètre : magazines sur disquette exclus (2026-11-27, décision de l'utilisateur)
- Les « diskmags » (`MAGS/PAIN*`, `STG-*`/`TGD-*` (Technoguide), `RC-VOL01` (volvo), `PLSCENE*`, `SHINE*`…) ne nous intéressent pas : 2 à 4 captures de texte y sont normales, inutile de les paginer. Verdict manuel `magazine` dans `docs/triage-notes.tsv` (règle `MAGS_`, exceptions `SCENIAL4` et `TRIP5` qui restent à voir). À écarter des décomptes « < 5 scènes » par année.

## Périmètre : dossiers `demo`/`demos` et `in64` seulement (2026-11-27, précisé par l'utilisateur)
- Les CD sont organisés par demoparty ; **seuls les dossiers `demo` (ou `demos`) et `in64` nous intéressent** ; le reste (musiques, diskmags, intros 4K, images, jeux, utilitaires…) est ignoré. `tools/triage.py` : classe `hors-perimetre` (expression `SCOPE`) ; `64k`/`64ko`/`in64k` sont des variantes de nom de `in64` (CD 27 : `WIR97/64K`) : comptées dans le périmètre.
- **Mesure sur `scan-full`** (687 éléments) : 350 dans `demo`/`demos`/`in64`, dont 43 à moins de 5 scènes (hors win32) ; par CD : 27 : 15, 28 : 37, 29 : 49, 30 : 27, 31 : 11, 32 : 23, 33 : 6, 34 : 7, 35 : 13, 37 : 10, 38 : 11, 39 : 18, 42 : 16 …
- Conséquence : les intros 1K/4K (`1KO`, `4KO`, `IN4K`), `GAME100K`, `MISC`, `PICS`, `MAGS`, `GRTC`/`MMUL` (graphismes, musique) sortent des décomptes et des relances.

## Défaut de `survey.py` trouvé (2026-11-27) : les réessais EFFAÇAIENT de bonnes captures
- Cas `hypno2.exe` (le mouton) : 138 scènes au premier essai, mais 0 au résultat. **Cause** : après un premier essai réussi, le programme qui rend la main en affichant un texte contenant « usage/parameter/dpmi/…» déclenchait des réessais (`param_candidates`, `--dpmi`, `--ems`) ; chaque réessai commence par EFFACER les captures du précédent, et le réessai (qui échoue en 2 s) écrasait le résultat. Probablement une cause de nombreux « exit à 0–1 scène » des anciens balayages (20 éléments de `scan-full` portent la trace d'un réessai avec ≤ 1 scène).
- **Correctif** : plus aucun réessai dès que le premier essai garde ≥ 2 scènes ; `SURVEY_DEBUG=1` trace chaque `execute` et chaque capture vue.

## Règle : variantes qui ne diffèrent que par la carte son (2026-11-27, décision de l'utilisateur)
- Quand une archive contient plusieurs versions d'une même démo ne différant que par la carte son (`nicht.exe` / `nicht_sb.exe` / `dos_gus/nicht.exe`, `*_sb`, `*_gus`, `*_pas`…), une seule capture complète suffit : on ne s'acharne pas sur les autres. Classe `variante` dans `docs/triage-notes.tsv`.
- `scan-def4` : `nicht.exe` 123 scènes et `dos_gus/nicht.exe` 120 (réessai automatique `--dpmi` pour l'extendeur Zurenava), `nicht_sb.exe` 1 (variante, laissée).

### Lot `scan-def7` et démos de Wamma (2026-11-27)
- `scan-def7` : QUESTKHN 347 scènes (vrai DOS/4GW 1.97 copié par une étape `prep`/`copy` du profil + `cmd` = `dos4gw.exe kahn.exe`), mindctrl 188 et dist 116 (arrêt « figé » porté à 200 s par un profil `idle`), SD_COLF 1 (EASY.COM factice par `prep`/`write` : plus de triple faute mais écran noir, démo de développement : laissée).
- `survey.py` : profils `idle`, `cmd`, étapes `prep` `copy` et `write`.
- **korruptio / hei_lopeta (Wamma)** : voir `docs/triage-notes.tsv` : exception dans une boucle strcmp sur une table de pointeurs qui contient le texte de l'argument ; cause non élucidée.
- Restent : ATMOZ2 (INT 6Ch), ride (exécutable introuvable), past (mode vidéo), TKOVER99/IN64 (auto-extractibles Windows), MOTFIX.

## Bilan du périmètre (2026-11-27) — `scan-bilan1`
- **1997 (CD 27–33), dossiers `demo`/`demos`/`in64`** : 196 éléments, **192 à ≥ 5 scènes** (meilleur résultat de tous les balayages). Restent : `ONC` (4 scènes, courte intro), `MOTFIX` (outil), `QUESTKHN/DEMO` (doublon de `DEMOS`, 347 scènes), `ATMOZ2` (« Can not unpack samples »).
- **Tout le périmètre** : 558 éléments, 407 à ≥ 5 scènes, 151 en dessous (dont 4 en 1997). `scan-bilan1` a relancé les 146 éléments hors 1997 à < 5 scènes avec l'outil corrigé (DOS et Windows) : **10 seulement passent à ≥ 5** ; 136 restent < 5 : OCR/triage dans `docs/triage-scan-bilan1.tsv` : 70 « court » (sortie en < 12 s), 34 « vide », 16 « doublon », 8 « peu », 6 « à étudier ».
- **Nature des 136** : presque tous des démos WINDOWS de 1999–2002 (CD ≥ 53 : 121 sur 136 ; messages : « DDRAM », « DirectDraw call failed », « could not set window hook », « Unable to load ordinal: 7 (DSOUND.dll) », « Do you want to run in fullscreen mode? Yes/No », « abnormal program termination »…) : relève du chantier Win32/HX (DirectX 7/8, contrôles standard, boîtes Oui/Non), pas de la fiabilisation DOS.
- **Défaut de méthode corrigé** : `lapsuus.lha` (extra-pc.exe, vivant mais presque figé) bouclait : 3 essais de 11 min chacun (essai normal, sans GUS, `--dpmi`). Désormais les réessais ne se font qu'après un échec rapide (< 90 s).
- **Veille** : les balayages lancés en tâche de fond déclarée n'avaient pas l'inhibition de veille ; à lancer avec `systemd-inhibit` (ou un inhibiteur lié au pid du balayage : `systemd-inhibit --what=sleep:idle tail --pid=PID -f /dev/null`).

## Bilan par année (périmètre demo/demos/in64) et trous DOS (2026-11-27)
- **Par année** (année déduite du nom de dossier, sinon du CD voisin ; CD 50, 57, 62, 64, 66, 71, 75, 79 approximatifs) : 1997 : 197 éléments, 192 ≥ 5 scènes ; **1998 : 78, 74** (DOS faibles : soepkip3 (archive incomplète), bel_wazo, goatzill (scènes quasi statiques)) ; **1999 : 83, 56** (DOS faibles : past, milleniumfever (archive incomplète), ELE, TKOVER99/IN64 ; 23 Windows faibles surtout CD 48, 49, 50, 53) ; **2000 : 111, 61** (DOS faibles : love, korruptio, hei_lopeta ; 47 Windows faibles surtout CD 56–60, 62, 65) ; 2001 : 63, 30 ; 2002 : 26, 4 (presque tout Windows).
- **AMB98** : dans le périmètre, 8 éléments `demo`/`in64`, de 5 à 187 scènes, vrais exécutables : rien à faire (la publicité « future dimension » concernait `grtc`/`mfst`/`infs`/`mmul`, hors périmètre).
- **Archives imbriquées** : traitées par `scan-dos2` et ses relances : 65 exécutables secondaires dans le périmètre, 47 ≥ 5 scènes ; restent le groupe `WEG` (petites démos, 2–3 scènes), `pbpt_pv` (outil). `COMPO/BLACK.EXE` (IMS + long fondu sombre, profil `idle` 200) : 1 → **140 scènes** (`scan-cap2`).
- **Plafond de 48** : 7 éléments étaient exactement au plafond ; relancés (`scan-cap1`) ils font 46–53 scènes et sortent d'eux-mêmes après 100–180 s : ce sont des démos de 2–3 minutes, le plafond n'en cachait pas davantage (le plafond actuel n'est plus un facteur : des résultats à 300–900 scènes existent).

## Chantier Windows/HX : diagnostic de masse (2026-11-28) — `tools/win-diag.py`, `docs/win-diag.tsv`
- **Périmètre Windows** (démos `demo`/`demos`/`in64` listées dans `win-all.txt`) : 180 éléments ; 53 passent (≥ 5 scènes), **127 non**.
- **Bibliothèques importées par ces 127** (`/tmp/claude-1000/imps.py`, table d'import des PE) : **audio : 84 sur 127** (BASS 38, FMOD 26, MIDAS 1.1 11, DirectSound 6, FSOUND 4) ; OpenGL 40 (GLU 33) ; DirectDraw 39 ; PTC (couche DirectX/GDI) 15 ; **Direct3D 8 : 14** (+ d3dxof 4, d3drm 4) ; DirectInput 11 ; Intel JPEG `ijl11.dll` 10 ; comctl32 10, comdlg32 11, ole32 10.
- **Ce que disent les diagnostics HX (15 s par démo)** : 52 « opengl » (l'étiquette vient du message `[opengl] host renderer` : ils tournent jusqu'à la limite sans texte : écran noir + curseur) ; 28 sans texte ; **20 exceptions** (`dkrnl32: exception C0000005`, `abnormal program termination`, `Assertion failed`, Debug Library MSVC) ; **15 imports non résolus** ; 15 Direct3D (16 × `d3d8.dll: cannot load PE file`, `d3dxof.dll`) ; 7 `ijl11.dll: cannot load` ; glide3x ×2 ; `rpcrt4.dll` ×2 ; `avifil32.dll`.
- **Imports manquants précis (corrections peu coûteuses, ≈ 15 démos)** : `PlaySoundA` (WINMM, via SB16.DLL), `IsEqualGUID` et `CoBuildVersion` (OLE32), `GetStretchBltMode`, `CreateDIBPatternBrushPt`, `CreateHatchBrush`, `CreateRoundRectRgn` (GDI32), `InitCommonControlsEx` (COMCTL32).
- **Observations sur les écrans noirs** : `rzr-mind` (BASS) et la plupart des « sans texte » finissent dans l'attente d'une boîte de message (boucle `INT 2Fh AX=1680h`, écran noir : le texte de la boîte n'est pas capturé) ; `houston` (FMOD) reste dans une longue boucle dans le code de FMOD juste après le chargement de `fmod.dll` (jamais d'échange d'image OpenGL : `opengl_swaps: 0`).
- **Ordre proposé** : (1) imports manquants (rapide, ≈ 15 démos) ; (2) capturer le texte des boîtes de message (outil de diagnostic : sans lui, 80 démos restent muettes) ; (3) `ijl11.dll` (init) ; (4) exceptions C0000005 ; (5) BASS/FMOD (initialisation audio) ; (6) Direct3D 8 (gros chantier : 14 démos).

### Chantier Windows : étapes 1 et 2 (2026-11-28)
- **Étape 2 (boîtes de message)** : `MessageBoxA` de DUSER32 écrit désormais « [MessageBox] titre: texte » sur la sortie d'erreur de HX (`hxstderr.log`) ; `tools/win-diag.py` le relève. Les ~30 démos « muettes » qui finissaient dans une boîte disent enfin pourquoi : **8 questions Oui/Non « plein écran ? »** (profil `y`) ; **6 × « Unable to load function: InternetGetConnectedState (WININET.dll) »** ; **5 × « unsupported bits per pixel »** (n_airf, esanssi, straight, aaeop, n_cv16380 : la démo refuse la profondeur de l'écran) ; 5 × MSVC « Runtime Error/abnormal program termination » ; DirectDraw (LTP3, evolution, « Driver no encontrado », « Secondary device found ») ; « could not set window hook » (PTC) ; « Unrecognized error 0x002711b8 » (yearning, esko) ; `setup.ini` introuvable (cocoon) ; `ordinal 7 (DSOUND.dll)` (kassiopeia).
- **WININET.DLL** (nouvelle, HX n'en a pas) : 60 fonctions qui répondent « non connecté » ; la `wininet.dll` de Microsoft du `runtime-pack` ne peut pas se charger (renommée `.ms-orig-unloadable`).
- **Étape 1 (imports manquants)** : `tools/win-imports.py` relève TOUS les imports non résolus. Release `v2.24-bare86.11` (WINMM `PlaySoundA` ; DGDI32 `GetStretchBltMode`, `CreateHatchBrush`, `CreateDIBPatternBrushPt`, `CreateRoundRectRgn` ; OLE32 `IsEqualGUID`, `CoBuildVersion` ; COMCTL32 `InitCommonControlsEx`) puis `.12` (MessageBox, WININET, et 50 fonctions importées par les programmes MFC : GDI32 `ArcTo`/`PolyBezierTo`/`SelectClipPath`…, COMCTL32 `ImageList_*` (listes vides), USER32 tables d'accélérateurs/`MapDialogRect`, OLE32 `OleDraw`/`StringFromCLSID`…). Restent : `ChooseColorA` (COMDLG32) et l'ordinal 0x1A2 d'OLEAUT32 (une démo chacun). Nouveau `build-linux/build-simple.sh`.
- **Après** : 10 démos (MFC) chargent maintenant ; elles échouent plus loin (exception C++ `E06D7363`, `d3d8.dll`).
- **Restent (étapes 3–4)** : `ijl11.dll: dll init failed` (9 démos), exceptions C0000005 (13), exception C++ E06D7363.
- **Gain mesuré (`scan-win2`, 127 démos Windows faibles relancées)** : **5 passent à ≥ 5 scènes** (sadness 1→72 et rpl_ape 1→64 grâce au profil Oui/Non ; kfresnel et kfresnel_final 0→70/71 ; flt-r0x 2→13), 7 autres à 2–4 scènes ; **122 restent < 5**. Les étapes 1–2 étaient surtout du diagnostic : elles ont rendu lisible la cause de la plupart des échecs (boîtes de message), mais les corrections qui débloquent le plus sont plus profondes : `d3d8.dll` (15), exceptions C0000005 (13) et C++ E06D7363, `ijl11.dll` init (9), « unsupported bits per pixel » (5+), DirectDraw (≈ 5), BASS/FMOD (84 démos en utilisent une).

### Chantier Windows : étape 5 « BASS/FMOD » (2026-11-28) — fork `v2.24-bare86.13`, `scan-win3`
- **L'audio n'était pas la cause.** Le son de HX (DSOUND → SB16.DLL → SB16 de Bare86) marche : `houston` joue son MP3 par FMOD (−13,5 dB moyens sur 30 s, `--wav`), `rzr-mind` sa musique par BASS (DMA 16 bits et IRQ de la SB16 actifs).
- **Cause 1 — chargeur (DPMILD32)** : la « boucle dans FMOD » de `houston` était `DoFixups` (`PELOAD.ASM`) : la table de relocations des fichiers compressés par UPX a 2 octets de bourrage après le dernier bloc, lus comme un bloc de taille 0 → boucle infinie. Corrigé (bloc < 8 octets ou reste < 8 = fin, comme Windows). Touchait `houston`, `newgen_backthen`, `scoopex-avd` (`fmod.dll`) et `parade`, `hjb_funk` (exécutables relogés). Repérage : script de scan des relocations (scratchpad, volatil) ; symptôme reconnaissable : `--limit` montre `001140xx … lodsw / shr bl,4 / cmp bl,3`.
- **Cause 2 — boîtes de réglages (DUSER32)** : 53 des 127 démos faibles ont une boîte de dialogue en ressource ; leur bouton par défaut (« Start » 1008, « Run » 1000/1003) n'est pas IDOK, et `CreateDialogParamA` (non modale) renvoyait NULL. `Dlgbox.asm` lit désormais le modèle (DLGTEMPLATE/EX) et envoie d'abord le `WM_COMMAND` du bouton `BS_DEFPUSHBUTTON` ; états de `CheckDlgButton`/`CheckRadioButton`/`BM_SETCHECK` gardés (relus par `IsDlgButtonChecked`/`BM_GETCHECK`) ; `CreateDialogParamA`/`CreateDialogIndirectParamA` : fenêtre cachée + `WM_INITDIALOG` + clic du bouton par défaut POSTÉ. Test `hx_dialog` étendu (`def=77 checks=011 modeless=1`).
- **Bare86** : mode VBE 0x12F 512×384×24 (demandé par `rzr-mind`).
- **Gain mesuré (`scan-win3`, 127 démos faibles)** : **4 de plus passent** : `sdi_hurt` 0→149, `houston` 1→103, `parade` 1→75, `hjb_funk` 1→68 (vraies images vérifiées). `flt-r0x` 13→2 : PAS une régression (même C0000005 à `flt-r0x.exe+1D4B` avec l'ancien et le nouveau HX ; les 13 scènes de `scan-win2` étaient un passage chanceux). Bilan : **61 démos Windows sur 180 passent** (53 + 8 de `scan-win2/3`), 119 faibles.
- **Débloqués mais arrêtés plus loin** : `rzr-mind` (musique OK, image : DirectDraw chargé par `LoadLibrary`, reste sur le bureau HX) ; `flt_vodka` (passe la boîte « Run », puis Direct3D 7/D3DX : sort avec le code 1 après `d3dx.dat`) ; `newgen_backthen`, `scoopex-avd` (passent le chargeur, puis `ijl11.dll` / autre).
- **Non élucidé** : `scwarzbild` (FMOD) tourne dans le traitement d'une exception rejouée sans fin (EIP dans DKRNL32 ≈ 0x2406xx et HDPMI FF80xxxx, EAX=C0000901) — famille « exceptions ».

### Chantier Windows : suite de l'étape 5 — IJL, crochets MFC, contrôles de dialogue, TextOut (2026-11-28) — fork `.14` à `.16`, `scan-win4`
- **`ijl11.dll: dll init failed` (9 démos) — RÉSOLU (`.14`, VERSION.DLL)** : la DllMain de la bibliothèque JPEG d'Intel lit sa propre ressource de version ; `VerQueryValueA/W` de HX étaient des bouchons (0) et `GetFileVersionInfo*` rechargeait la DLL en cours d'initialisation. Réécrits (arbre `VS_VERSIONINFO`, chaînes ANSI dans la place « FE2X » comme Windows). Test `hx_version` (exe avec ressource `version.rc` ; `c/build.sh` compile les `.rc` et lie `version.lib`).
- **OpenGL (Bare86)** : `GL_EXT_texture_env_combine` et `GL_ARB_texture_env_combine` annoncées (`glTexEnv` passe tel quel à l'hôte) ; exigées par `blow_fnb` (« no multitexturing supported »).
- **MFC (« abnormal program termination », « could not set window hook ») — `.15`, DUSER32** : `SetWindowsHookExA` était un bouchon (0) → `AfxHookWindowCreate` lève `CMemoryException` → `abort()`. Table de crochets ; `WH_CBT` appelé par `CreateWindowExA` (`HCBT_CREATEWND`) avant `WM_CREATE` (MFC y sous-classe ses fenêtres) ; autres crochets acceptés, jamais appelés. Puis « An unsupported operation was attempted » (`DDX_Check` : `GetDlgItem` NULL) → chaque élément d'un modèle de dialogue devient une fenêtre enfant cachée `HXCtl` (texte, état coché, combo/list box : chaînes, sélection, données ; trackbar). Test `hx_dialog` étendu (`ctl=…`, `cbt=…`).
- **`flush` (C0000005 dans `gdi32.dll+5494`) — `.16`, DGDI32 `TextOutA`** : aucune borne et multiplications non signées ; bitmaps de bas en haut écrits à l'envers. Corrigé (pixels hors surface ignorés, coordonnées signées, lignes de bas en haut) ; test `hx_textout`. `flush` tourne (9 images distinctes sur 30 s ; hors `scan-win4`, fait avec `.15`).
- **Outil de diagnostic** : point d'arrêt sur `RaiseException` : `BARE86_HWBP=240584` (DKRNL32 chargée à 0x23E000 dans ces essais, `RaiseException` = +0x2584 ; base retrouvée en cherchant les octets d'une instruction vue à `--limit`). La pile donne le code (E06D7363 = C++), l'objet et le `ThrowInfo` → noms de types (`.PAVCMemoryException@@`…). Script jetable `throwinfo.py` (scratchpad).
- **Gain mesuré (`scan-win4`, 127 démos faibles, fork `.15`)** : **18 passent (8 avant)** : +`hjb_mist` 56, `hjb_feel` 52, `ffwd_by_moppi` 71, `moments` 101, `scoopex-avd` 143, `mosaik` 34, `tsq_obs` 419, `gerbera` 180, `03_don_quijote` 175, `blow_fnb` 17 (images vérifiées). Bilan : **71 démos Windows sur 180 passent** (+ `flush` probable avec `.16`), 109 faibles.

### Chantier Windows : DirectDraw, palettes, MulDiv, contrôles standard (2026-11-28, nuit) — fork `.17` à `.19`
- **OpenPTC « unsupported bits per pixel » (≈ 10 démos) — `.17`, DDDRAW** : `EnumDisplayModes`/`GetDisplayMode` annonçaient les modes 5-5-5 en 15 bits (inexistant sous DirectDraw : 16 bits + masques) et les modes 8 bits sans `DDPF_PALETTEINDEXED8`. Corrigé (`DDOBJECT.ASM`, `SURFACE.ASM`) ; test `hx_ddmodes`. `n_cv16380`, `straight` passent l'ouverture. DDDRAW se construit par `build-simple.sh dddraw "DKRNL32.lib,DGDI32.lib,VESA32.lib"` (même taille que l'officielle).
- **Mémoire vidéo de Bare86 : 4 → 16 Mo** (`src/vga.rs`, `FB_SIZE`) : PTC ouvre en 1024×768×32 une surface primaire à 3 pages (9,4 Mo) → `DDERR_OUTOFMEMORY`. Les 182 tests passent ; ~~**à surveiller sur le DOS** (aucun balayage DOS refait depuis)~~ Vérifié : balayages DOS faits depuis (`scan-son-gus`, 738 éléments, 2026-12-07 ; `scan-nr-xms`, 577 démos, 2026-12-08, aucun recul réel).
- **Piège PTC debug** : `ptc.log` est en lecture seule dans les archives (attribut conservé) ; à rendre inscriptible pour lire le journal de PTC.
- **Boucles d'exception (`scwarzbild`, `plastorama2000`, `lunix-leitmotiv`) — `.18`, DGDI32** : `GetSystemPaletteEntries` et `GetPaletteEntries` écrivaient l'entrée i à `lppe[i]` au lieu de `lppe[i-iStart]` : 7 entrées depuis 249 écrasaient l'adresse de retour (trouvé avec `BARE86_HWBP=FF801738` = entrée du gestionnaire de faute de page de HDPMI, puis `BARE86_HWBP=adresse BARE86_HWBP_W=1` sur la pile). Ensuite : `MulDiv` de DKRNL32 (mul/div non signés → erreur de division) réécrit comme Windows (test `hx_muldiv`) ; `GetBitmapBits` (`cdq`/`div` → erreur de division) : taille négative = valeur absolue, comme Wine. `scwarzbild` et `plastorama2000` plantent encore plus loin (gestionnaire SEH à 0xE3 ; lecture hors tampon) — non élucidé.
- **DKRNL32 construit par le fork** : `build-linux/build-dkrnl32.sh` (variante SBEMU de `HX\BIN`, format PE HX, tous les modules liés : 1 Ko de plus). Version de débogage (trace de chaque API dans `hxstderr.log`) : script jetable `scratchpad/build-dkrnl32-dbg.sh` (macros.inc patché vers `__dbgstr_esi`, bouchon sans `__dw2aDebug`). Les valeurs numériques manquent dans cette trace (à revoir).
- **Fenêtres de réglages faites à la main — `.19`, DUSER32** : HX n'enregistrait AUCUNE classe standard (`BUTTON`, `COMBOBOX`…) → `CreateWindowEx` échouait. Enregistrées à la première demande avec la procédure des contrôles ; un bouton `BS_DEFPUSHBUTTON` poste son propre clic au parent. `EnumDisplaySettings` annonce 60 Hz et 16 bits pour les 5-5-5 (`232` cherchait « 800x600:32@60 »). Test `hx_stdctl`. **`232` tourne**.
- **Lot d'essais (`.19` + DKRNL32/DGDI32 `.18`, 55 démos de la famille « OpenGL noir/sans texte »)** : tournent désormais : `232`, `polyethylene` (triple faute avant), `ssonic`, `flush`, `itsadot`, `lapsuus`, `COVEN2000`. **21 démos quittent en moins de 3 s sans un mot** (level2, preampli, neveragain, cnf-style, species, wireworld…) : `ExitProcess(0)` juste après le chargement de leurs DLL (BASS, crtdll) — prochaine famille à instruire (trace DKRNL32 de débogage).
- **Pistes notées** : `newgen_backthen` (PTC 1024×768×32 ouvert, puis attente active d'une variable mise par le rappel Zxx de FMOD : la musique joue mais le rappel n'arrive pas) ; `rzr-mind` (DirectDraw par LoadLibrary) ; `WM_QUIT` posté juste après des messages : `GetMessage` semble le rendre avant eux.
- **Suite (`.20`, DUSER32)** : les boîtes de dialogue ont les octets supplémentaires de Windows (`DLGWINDOWEXTRA` : `DWL_MSGRESULT`, `DWL_DLGPROC`, `DWL_USER` ; l'état de HX après eux) ; la fenêtre cachée d'une boîte modale n'est plus libérée à la fin (les programmes réutilisent `hDlg` après `DialogBox` : lecture de mémoire libérée, trouvée sur `preampli` avec la trace DKRNL32 de débogage, qui remplit le tas de `ABCDFEDC`). `preampli` ne démarre pas pour autant.
- **21 sorties muettes** (level2, preampli, neveragain, wireworld…) : `main` rend 0 aussitôt après l'initialisation (trace : `SetUnhandledExceptionFilter` du CRT puis `ExitProcess(0)`) ; le test qui échoue est dans d'autres DLL (non tracées). `level2`/`addlib` importent `crtdll.dll` : notre CRTDLL (copie de MSVCRT, comme celle du `runtime-pack`) n'a pas `_fmode_dll` & Cie. NON résolu.
- **Bilan des balayages** : `scan-win5` (fork `.17`, 109 démos) : +7 (`3ssheliumfinal` 70, `flush` 8, `TRANSCEN` 47, `n_airf` ×2 79, `kiki_zefast` 430, `n_cv16380` 120) ; `scan-win6` (`.20`, 102 démos) : +2 (`polyethylene` 76, `232` 61) ; `scan-win6b` (profil Entrée à 4 s ajouté pour `ssonic`, `lapsuus`, `itsadot` ; `profiles.json.bak-win6b`) : `ssonic` 58. **Total : 81 démos Windows sur 180 passent** (71 → 81), 99 faibles. Listes : `items-win-weak5.txt` (102, avant `scan-win6`).
- **Piège** : une suite de tests lancée pendant un balayage a bloqué une fois les tests unitaires (plus d'une heure) ; seuls, ils passent en 7 s. Ne pas tester pendant un balayage.

### Chantier Windows : les 21 sorties muettes instruites (2026-11-28, matin) — DUSER32 et DGDI32 (fork, non publiés)
- **Outils** : DDRAW de débogage (`tools/hx-build/dll-build-debug.sh DDDRAW … "DKRNL32.lib DGDI32.lib VESA32.lib"`), DUSER32 de débogage (copie de `build-duser32.sh` avec `-D_DEBUG`, le patch de `macros.inc` et `dbgstub.asm` ; corriger la trace `OemKeyScanA` de `keyboard.asm`, octet passé à `@strace`), DKRNL32 de débogage. Décodeur de modèles de dialogue (`RT_DIALOG`) : script jetable `dlgdump.py` ; exécutables UPX : `~/.local/opt/upx-5.3.1/upx -d`.
- **Classement des 21** :
  * **Direct3D (7)** : `QueryInterface(IID_IDirect3D7)` → E_NOINTERFACE puis sortie propre : `preampli`, `flt_vodka`, `anal_probejection` (lbt), `species` ; `IID_IDirect3D2` : `backtoth` ; `neveragain` (moteur « 3dbk », s'arrête après l'énumération DirectDraw) ; `orion-prpl` (AVIFIL32 manquante, puis Direct3D selon son .nfo). `weediz` : RPCRT4 manquante + D3DRM.
  * **Bibliothèques absentes** : `virhe` (`glide3x.dll` Win32, 3dfx), `trial_error` (AVIFIL32), `do_zen` (machine virtuelle Java de Microsoft : hors de portée), `tommy` (`uiconsoles.dll` : LoadLibrary → ERROR_BAD_FORMAT).
  * **CRTDLL** : `level2` (`_fmode_dll`), `addlib` (`__GetMainArgs`) : la CRTDLL de HX comme celle du `runtime-pack` sont des copies de MSVCRT, sans les exports propres à CRTDLL ; il faut une vraie CRTDLL (décision : téléchargement vérifié ou DLL écrite par nous).
  * **Boîte de réglages sans bouton par défaut** : `wireworld` — boutons « Begin Wire » (1003) et « Nah » ; IDOK ignoré, IDCANCEL fait quitter. **RÉSOLU** (voir plus bas) ; `07-6thjune` (« &Run » 1000) passe aussi la boîte, puis plante dans `fmod.dll+2182A` (lecture hors tampon : famille FMOD).
  * **GDI32 manquantes (chargeur d'imports maison)** : `trx-elec` (`PolyPolygon`, `RoundRect`). **RÉSOLU**.
  * **Non élucidés** : `3s-h3o` (quitte après `ChangeDisplaySettings` 640×480×16), `pirtual` (`DirectSoundCreate8` absente, quitte après `ShowWindow`), `cnf-style` (exceptions C0000005 répétées dans DKRNL32 avec la version de débogage), `oror-faded` (application MFC dont la fenêtre principale est un écran d'accueil sans bouton, `CreateDialogIndirectParam` : IDOK posté la ferme et le programme quitte ; sans IDOK elle attend indéfiniment : ni minuterie ni fil).
- **DUSER32** : (1) `DialogBox` : si IDOK ne ferme pas la boîte et que le modèle n'a pas de `BS_DEFPUSHBUTTON`, le **premier bouton-poussoir** (hors IDOK/IDCANCEL/-1) est envoyé avant IDCANCEL ; (2) la fenêtre cachée de la boîte est **masquée** à la fin (`EndDialog` cache la boîte sous Windows) et `SetActiveWindow` envoie `WM_ACTIVATEAPP(TRUE)` quand la fenêtre active précédente est invisible (`wireworld` ne dessine qu'après) ; (3) icônes : `CreateIconFromResource(Ex)` rend l'adresse des données (pseudo-poignée ; `DrawIcon` ne dessine rien), icônes système `IDI_*` = leur identifiant, `CopyIcon`/`DestroyIcon` réussissent, `SizeofResource` reçoit le bon HRSRC ; `GetClassLong`/`SetClassLong` gèrent `GCL_HICON`/`GCL_HICONSM` (MFC `CWnd::SetIcon` : « SetClassLong(): MsgId B7 »). **`wireworld` tourne** (1753 SwapBuffers en 30 s, 9/9 images distinctes).
- **DGDI32** : `PolyPolygon`, `PolyPolyline` (un Polygon/Polyline par figure), `RoundRect` (rectangle sans coins arrondis). **`trx-elec` tourne** (1786 SwapBuffers, 9/9).
- **Tests** : `hx_dialog` (`first=33 icon=1 actapp=1` ; la `.20` donne `2 0 0`), `hx_smallfuncs` (`poly=1,1` ; `.20` : `-1,-1`). Les 13 tests `hx_*` passent avec la nouvelle DUSER32.
- **Non-régression** (`scan-win7reg`, 81 démos qui passaient, 120 s, nouvelle DUSER32) : 78 ≥ 5 scènes ; les 3 autres se comportent de même avec la `.20` : `history` varie d'un passage à l'autre (3 à 8), **`kfresnel_final` et `kprincefinal` noirs de façon intermittente** (19/19 puis 1/19 avec le même binaire Bare86 `5fd7efe` et le même HX `.15` ; 3 500 SwapBuffers en 60 s mais image noire) : pas une régression du fork, cause inconnue (minutage ?).

### Chantier Windows : CRTDLL fabriquée, fork `.21` publié, `.22` prêt (2026-11-28, fin de matinée)
- **Fork `.21` publié** (DUSER32 + DGDI32 de la section précédente) ; `runtime.rs` pointe dessus (commit `7f19ad4`).
- **Vraie CRTDLL introuvable chez Microsoft** : ni le SP4 de Windows 2000 (`W2KSP4_EN.EXE`, Wayback), ni le SP6a de NT4 (`sp6i386.exe`), ni le SP5 de NT 3.51 (`SP5_351I.EXE`, miroir 2011 de ftp.microsoft.com/Softlib sur archive.org) n'en contiennent ; seul Win32s 1.30c (`PW1118.EXE`, même miroir) en a une, qui importe des fonctions internes de Win32s (`w32scomb.dll`, `Internal1/2/4/5`, 33 appels) : inutilisable sous HX.
- **CRTDLL fabriquée à partir de MSVCRT (`src/crtdll.rs`)** : copie de MSVCRT.DLL + une section `.crtdll` avec une nouvelle table d'exports (DPMILD32 ne suit pas les exports transférés) : 21 alias (`_fmode_dll` = `_fmode`, `__argc_dll`…, `_strspnp` = `_mbsspnp`), 8 variables fixes (`_osmajor_dll` = 4…), `__GetMainArgs` (appelle `__getmainargs` avec un `_startupinfo` nul), `_matherr`, `_strinc`/`_strdec`/`_strnextc`/`_strninc`/`_strncnt`. Installée par `ensure_ms_runtime` ; une CRTDLL qui n'est qu'une copie de MSVCRT (installations antérieures) est refabriquée. Test unitaire (PE synthétique) + `hx_crtdll` (`c/tests/win32/crtdll.c` : `__GetMainArgs`, alias, `_str*`, fichier binaire par `fopen`/`fseek`/`getc`/`fread`, `_open`/`_fstat`/`_read`). Le `crtdll.dll` du `runtime-pack` (copie de MSVCRT copiée à côté des démos, qui masquait celle de HX) est renommé `crtdll.dll.msvcrt-copy`.
- **`addlib` tourne** (9/9 images distinctes) après trois corrections DGDI32 (fork `.22`, construit, testé, **non publié**) : `CreateBitmapIndirect` ; `GetObject` rendait `bmHeight` négatif (bitmaps de HX de haut en bas) → `GlobalAlloc(-512)` (« Out Of Memory ! ») ; `CreateFontIndirect` échouait sans ressource de police (DOS : seule la police OEM de l'INT 43h) → repli sur la police OEM fixe. Test `hx_smallfuncs` (`gdi2=bmi:1 h:64 size:512 font:1`), qui échoue tant que la `.22` n'est pas installée.
- **`level2`** démarre (229 SwapBuffers) mais s'arrête sur « 3DS Loader: error: This is not a valid 3D Studio r4 mesh » : CAUSE TROUVÉE le 2026-12-22 : c'était bien la CRTDLL. Celle que Bare86 fabrique exportait `_stat`/`_fstat` de MSVCRT, dont la `struct _stat` a un `_dev_t` de 32 bits (`st_size` à 14h) alors que celle de CRTDLL a un `_dev_t` de 16 bits (`st_size` à 10h) ; la démo lisait `st_rdev` (0) au lieu de la taille, allouait et lisait 0 octet. Le test de non-régression lisait `st_size` au même mauvais décalage et validait donc le défaut ; corrigé (enveloppe `STAT_WRAPPER` dans `src/crtdll.rs`, test corrigé). Après correction level2 affiche sa 3D.
- **Outils mis à l'abri dans le dépôt** (les scratchpads ont été vidés) : `tools/hx-build/build-dkrnl32-debug.sh` (+ `dbgstub-k.asm`), `tools/hx-build/build-duser32-debug.sh`, `dll-build-debug.sh` utilise `/tmp/hx-build` (ou `HX_BUILD`) ; DGDI32 de débogage : `dll-build-debug.sh DGDI32 DOSSIER "-D_DEBUG -D_GDI32_=1" "DKRNL32.lib"` ; `tools/win-dialogs.py` (modèles RT_DIALOG), `tools/pe-imports.py`. Débogueur piloté par l'entrée standard : `printf 'g\ndl ADR 16\n' | BARE86_HWBP=… bare86 --debug …`.

### Chantier Direct3D : wine9x (WineD3D pour Windows 9x) sous HX (2026-11-28, après-midi)
- **Choix** : DXVK Native (D3D8/9 sur Vulkan, côté hôte) demanderait un relais COM invité → hôte complet (centaines de méthodes, recopie des Lock/Unlock) ; d7vk n'est qu'un relais DirectDraw (Wine) → moteur D3D9 de DXVK, prévu pour Wine. Retenu : **wine9x** (JHRobotics, WineD3D de Wine 1.7.55 porté sur Windows 9x, LGPL, binaires publiés `wine9x-1.7.55.45-mmx.zip`) : DirectDraw + D3D 1–7 (`winedd.dll`), D3D8 (`wined8.dll`), D3D9 (`wined9.dll`) au-dessus d'OpenGL, **dans l'invité**, par notre `opengl32.dll`.
- **Montage d'essai** : à côté de l'exe, `winedd.dll` sous le nom **`dddraw.dll`** (DPMILD32 renomme d'office `ddraw` → `dddraw` avant de chercher le fichier ; le dossier de l'exe passe d'abord), `wined8.dll` sous `d3d8.dll`, `wined9.dll` sous `d3d9.dll`, plus `wined3d.dll` (et les originaux). `vmdisp9x.dll` (pilote SoftGPU) est cherchée puis ignorée.
- **Obstacles levés** : (1) `GDI32!GetRandomRgn` absente → winedd ne se chargeait pas (sortie muette par le chargeur, sans ExitProcess) : ajoutée à DGDI32 (rectangle de découpage du DC décalé en coordonnées d'écran) ; (2) bureau de HX en 8 bits (`HXGUIHLP.INI`, `bpp=8`) → « Surface has an indexed pixel format, but no palette », D3D7 refusé : essai en `bpp=16` ; (3) **DUSER32 : les clics simulés envoyaient `lParam = 0`** ; la boîte de réglages de preampli ignore `WM_COMMAND` sans handle de contrôle (`test edx,edx`) → `_DlgClick` passe `GetDlgItem(hDlg, id)` (modal et non modal).
- **wined3d sur notre OpenGL 1.1** : s'initialise avec des replis (« WGL extensions not supported », « Framebuffer objects not supported, falling back to backbuffer offscreen rendering », pas de `glBlendEquationSeparate`, pas de couleur spéculaire, 4 étages de texture). **preampli (D3D7) tourne** (8 images distinctes sur 9, binaires officiels de wine9x).
- **Compiler wine9x avec ses traces** (`~/Dev/wine9x`, MinGW 16 + NASM) : `config.mk` = `config.mk-sample` sans `WINED3D_SILENT` ; `make TUNE="-march=pentium2 -mtune=core2 -fdata-sections -ffunction-sections -mcrtdll=msvcrt-os"` (la MinGW récente vise l'UCRT par défaut : `api-ms-win-crt-*`). Journaux `proc_<pid>_wined3d.log` et `proc_<pid>_dwine.log` dans le dossier courant, `--set WINEDEBUG=+ddraw,+d3d,…`.
- **Piège Bare86** : sans `--keys`, Bare86 lit les touches sur l'entrée standard et s'arrête à la fin de celle-ci (`</dev/null` → « end of input: session stopped » en 1 s).
- **Fork `.23` publié** (DGDI32 `GetRandomRgn`, DUSER32 clics avec `lParam`) ; Bare86 `f4ecd6b`.
- **Intégration (2026-11-28, soir)** : Bare86 télécharge wine9x 1.7.55.45 (release officielle, SHA-256) dans `HX/BIN` : `WINED3D/WINEDD/WINED8/WINED9.DLL`, `D3D8.DLL` (= wined8), `D3D9.DLL` (= wined9), licence `WINE9X.TXT` ; bureau de HX passé à 16 bits (`ensure_desktop_16bpp` : `bpp=8` → `bpp=16`).
- **Option (a) refusée par le balayage** (`scan-win8reg`, DirectDraw de wine9x pour tous) : 3 démos 2D reculent (bitwise-array 23 → 9, Just a touch 47 → 7, scoopex-avd 49 → triple faute) ; le bureau 16 bits n'y est pour rien (DirectDraw de HX + 16 bits : 23, 47, 49).
- **Option (b) retenue** : `--ddraw auto|hx|wine` (profil : `ddraw = …`) ; `auto` : la DirectDraw de wine9x (`WINEDD.DLL`) servie sous le nom `Z:\BIN\DDDRAW.DLL` (redirection du disque virtuel, `vfs::redirect`) quand l'exécutable contient `IID_IDirect3D`, `…2`, `…3` ou `…7` ; sinon celle de HX. Exécutables compressés : GUID invisibles (preampli, orion) → profil `--ddraw wine`. Just a touch contient les GUID et tente Direct3D (moteur logiciel sinon) : profil `--ddraw hx` (100 scènes, jusqu'à « The End », 232 s). Profils sauvegardés dans `profiles.json.bak-ddraw`.
- **Non-régression** (`scan-win9reg`, 81 démos, `auto`, **120 s par démo, `--no-extend` : coupures à 120 s voulues, ce ne sont pas des fins de démo**) : 79 passent (78 avant ; history 3 → 13). stars_stars et scoopex-avd : variations d'un passage à l'autre (scoopex : 49 puis sortie à 53 s, sans lien avec wine9x). **flush** : exception « Simm has caused an illegal exception » vers 86 s (déjà figée en `scan-win5`) : à instruire.
- **Direct3D** (`scan-d3d1`, 26 démos + Just a touch, profils, 120 s) : **9 passent** : nsf_synergy 59, preampli 52, raised 50, jumalauta-palikkatesti 47, reason 45, dtsborn 38, backtoth 22 (D3D2), species 14 (D3D7), + Just a touch (HX). rzr-fn2 : 12 au premier essai, triple faute ici (à revoir) ; 12 démos sortent en 2 s (madness, flt_vodka, orion (AVIFIL32), lbt, radiance, fosfaatti, spacemess, plastique, tatsu, silents, kings, dmz_alphab) ; 5 restent figées (neveragain, prune_flower, horoscope, chipgoa, blakn). Test `hx_desktop` : gris à 16 bits = [197, 194, 197].
- **Piège** : un balayage à 4 tâches en parallèle peut faire sortir une démo plus tôt (Just a touch : 67 s à 4 tâches, 232 s seule).

### Chantier OpenGL au-delà de 1.1 (2026-11-28, soir) — pour wined3d (wine9x)
- **Fork `.24`** (DKRNL32 `_hread`/`_hwrite` : alias perdus par `build-dkrnl32.sh` ; DUSER32 `DrawTextW`, `TrackPopupMenuEx`) ; Bare86 `df308f8`. **Fork de wine9x** : github.com/nicolasbauw/wine9x (`~/Dev/wine9x`, `origin` = fork, `upstream` = JHRobotics) : `Lock` accepte toute taille de `DDSURFACEDESC` (neveragain), journal `d3d8.log` ; pas encore de release.
- **Relais** : `guest/opengl32/glext.txt` + `gen.py` : fonctions d'extension générées (invité : table `ext_procs` de `wglGetProcAddress`, qui nomme désormais au terminal de l'hôte toute fonction inconnue ; hôte : `ExtFns` aux pointeurs facultatifs, rejeu avec tableaux `[in:N]` recopiés dans la commande, `[out:N]` écrits en synchrone). Premier lot : blend color/minmax/func_separate/equation_separate, secondary color (+ tableau `SECONDARY`), compression S3TC, texture 3D, FBO (EXT_framebuffer_object/blit), divers ; extensions sans fonction annoncées (depth_texture, packed_depth_stencil, NPOT, rectangle, cube map, edge/border clamp, anisotropie…).
- **FBO du programme** : le FBO 0 du programme = celui de Bare86 (tampons avant/arrière) ; `glDrawBuffer`/`glReadBuffer` passent tels quels dans un FBO du programme ; `apply_buffers` et la relecture de l'image lient celui de Bare86 puis rétablissent ceux du programme.
- **Contextes** : `wglCreateContext` rend un identifiant par contexte ; l'hôte garde pour chacun tampons de dessin/lecture et FBO liés (wined3d crée plusieurs contextes ; un FBO lié par son contexte de test restait lié, la présentation finissait dans le tampon arrière).
- **Bogue corrigé** : `glGetTexImage` d'une texture 3D écrivait au-delà du tampon de l'hôte (corruption du tas de Bare86, SIGSEGV dans Mesa). Outil : `BARE86_GLTRACE=1` (chaque commande OpenGL nommée sur la sortie d'erreur) ; gdb : `handle SIG34/35/36 nostop pass`, `--no-jit` et `BARE86_JIT_NO_FASTMEM=1` pour arrêter sur une vraie SIGSEGV.
- **Résultat du palier** : **flt_vodka (Fairlight) tourne** (9/9) ; tatsu, kings, blakn, neveragain passent la création du périphérique et vont plus loin ; species mieux qu'avant (9–10 contre 3–5) ; Doom, GLQuake, Quake II inchangés. Encore en mode « sommet par sommet » : sommets pré-transformés (RHW) sans programmes de sommets (prochain palier : ARB_vertex_program / GLSL).

### Suite du chantier OpenGL (2026-11-28, soir)

- FBO à la taille de la zone cliente de la fenêtre du DC (`3f019c4`) : raised, reason plein écran.
- GL_EXT_fog_coord : `6thjune` tourne (13/13 distinctes).
- Famille FMOD réglée dans le fork HX (commit `03e20d2`, PAS encore publié : release `.25` à faire avec accord) : DSOUND
  `GetCurrentPosition` borné à `[0, longueur)` + une page de plus après chaque tampon. `kings` et `silents` tournent avec
  le son. Attention : l'Entrée à 4 s de batch.py ferme kings (utiliser `{wait:900000}`).
  DSOUND doit entrer dans `HX_FORK_FILES` (`build-simple.sh dsound DKRNL32.lib`).
- Non-régression : Doom 152 tics, GLQuake 59.7 fps, Quake II 3571 swaps, 9 démos D3D stables, 185 tests.
- Reste : VBO (neveragain, lbt), tatsu, retained mode, DINPUT8, AVIFIL32, plastique, flush.

### VBO et WM_PAINT (2026-11-28, soir)
- **GL_ARB_vertex_buffer_object** (`f30aa88`) : émulé dans l'`opengl32.dll` invitée (tampons dans le tas du programme ;
  décalages convertis en adresses avant l'envoi, `XLATE` de gen.py ; `glMapBuffer`/`MapBufferRange` rendent la mémoire même ;
  liaisons servies par `glGetIntegerv` de la DLL). wined3d s'en sert. Limite : un tampon agrandi par `glBufferData` peut
  changer d'adresse (pointeurs donnés avant périmés).
- **neveragain tourne jusqu'au bout** (journal `3dbklog.txt` identique à celui de l'auteur, présent dans l'archive). Les VBO
  n'étaient pas son verrou : (1) `Lock` de wine9x (corrigé dans NOTRE fork de wine9x, `winedd.dll`, PAS ENCORE PUBLIÉ : Bare86
  télécharge l'officiel → neveragain échoue encore en balayage, « error!: locking surface ») ; (2) sa boucle
  `GetMessage`/`DispatchMessage`/image compte sur le WM_PAINT que Windows régénère tant que la fenêtre n'est pas validée
  (sa WndProc rend 1 sans `DefWindowProc`) : fork HX **.26** (`f8d20c3`, Bare86 `137483a`), `GetMessage` rend WM_PAINT
  à nouveau quand la file est vide. Première version (repost dans `DispatchMessage`) REFUSÉE : elle affamait les boucles
  `PeekMessage` (relances une à une, `scan-reg4old`/`scan-reg4new` : taste 57 → 10, whiskey 36 → 3, yxskaft 56 → 17) ;
  version retenue : 56/34/57/59 (`scan-reg4new2`), comme la .25.
- Balayages : `scan-win10reg` (81 démos, première version de DUSER32 : à ne pas prendre comme référence) ; `scan-d3d2`
  (27 démos D3D, nouvelle opengl32) : flt_vodka 59, fosfaatti 48, species 59, blakn 33, kings 30, plastique 18, tatsu 5 ;
  silents « HLT with IF=0 » à 97 s après 36 scènes, rzr-fn2 triple faute (connue).
- **lbt** (anal_probejection) : inchangé ; D3DX 7 lié statiquement, son contexte échoue juste après les surfaces 640×480
  (messages par `OutputDebugString`) : à instruire avec la DKRNL32 de débogage.
- Méthode : `tools/tryitem.py --out DOSSIER` garde le dossier de travail ; y déposer `winedd.dll` (sous `dddraw.dll`) et
  `wined3d.dll` du fork wine9x (`ddraw_98.dll` n'est qu'une enveloppe), ou `/tmp/hx-build/dkrnl32dbg/out/DKRNL32.DLL`
  (trace des API dans `hxstderr.log`). Comparer un recul en relançant UNE démo à la fois (`--jobs 1`).
- **Fork wine9x publié** : release `v1.7.55.45-bare86.1` (github.com/nicolasbauw/wine9x, zip des 4 DLL + licence, MinGW,
  `WINED3D_SILENT=1` : aucun `proc_*.log`) ; Bare86 la télécharge et remplace une installation officielle (empreinte de
  `WINED3D.DLL`). Contrôle `scan-d3d3` contre `scan-d3d2` (27 démos D3D) : aucun recul ; neveragain 1 → 13 (jusqu'à la fin),
  plastique 18 → 41. Config de débogage de wine9x gardée dans `~/Dev/wine9x/config.mk.debug`.
- **Point ouvert** : neveragain va trop vite (1 500 images en ≈ 10 s) : sa présentation (D3D7, Flip) ne passe pas par
  `SwapBuffers` (`opengl_swaps: 0`), donc pas de cadence à 60 Hz.
- Reste : lbt, tatsu, retained mode, DINPUT8, AVIFIL32, flush ; puis la base de profils par empreinte (ci-dessous).

### Base de profils par empreinte d'exécutable (approche validée par l'utilisateur le 2026-11-28, FAITE le soir même)
- But : lancer directement l'exécutable d'une démo testée, sans commutateur, avec ses réglages de profil.
- Base intégrée au binaire (`include_str!`, versionnée) + fichier local facultatif `~/.local/share/bare86/profiles.txt`
  (prioritaire). Priorité : ligne de commande > `bare86.conf` > profil > défauts ; ligne `[profile] NOM: options` au lancement.
- Clé : taille (filtre) + 16 premiers caractères hexadécimaux du SHA-256 de l'exécutable lancé (le programme, pas DOS4GW ;
  le `.BAT` pour un `.BAT`) ; jamais les exécutables communs (DOS4GW, lanceurs génériques).
- Format texte, une ligne : `taille empreinte options # démo`, options à la syntaxe de la ligne de commande.
- Contenu : options d'exécution seulement (mips, ddraw, ems, carte son, DOS4GW, arguments, prep) ; les touches des
  balayages restent hors base (ou option désactivée par défaut). ≈ 20 profils sur 959 ont de vraies options.
- Outil `tools/make-profiles.py` : profil → exécutable réellement lancé (résultats des balayages) → empreinte.

## Audit de complétude des balayages (2026-11-28)
Doute de l'utilisateur : des dossiers de `DEMOSGRP` oubliés (exemple : CD 28, COV97, EUS97, IO97, SATURNE).
- **ISO → `dos-demos/`** : listage 7z de chaque image comparé à l'extraction. Complet pour tous les CD extraits, sauf CD 28 : 3 fichiers de `ASM97/DEMO/YIE` aux noms corrompus dans l'ISO (non extractibles).
- **CD 28** : COV97, EUS97, IO97 sont bien dans `scan-full` (planches présentes) ; SATURNE (`SP5.EXE`) et COV97/DEMO/FUSED (Win32) ne passent pas par `scan-full` (SATURNE : `scan-cfg` seulement, hors catégorie). Pas d'oubli généralisé de ce côté.
- **Vrais trous trouvés** (liste à relancer : `CD PC Team/items-completude.txt`, 52 éléments) :
  1. **CD 24** : section `DEMOSGRP` jamais extraite (le script commençait au CD 27) : 25 éléments (Juhla 4 ×13, The Gathering 97 ×7, Hype 97, Scene Us 97, CD Ace 4). Extraite le 2026-11-28 ; aucun dossier de catégorie, donc absente de `targets.py`.
  2. **ARJ multi-volumes** (`.ARJ` + `.A01`…) : 7z ne sait pas les extraire → « bad-archive »/« no-exe » au premier balayage, jamais relancés : TP97 EDEN, MUNDAI, PLS_SQR, WOMEN ; BIZ97 TDC-BEER, GUITAR (ARJ multi-volume dans un ZIP). Il faut l'outil `arj` (installé le 2026-11-28). DreamHack98 `off_disk.zip` ne contient que le volume `.A01` : incomplet à la source. Les RAR `.R00` passent (unrar).
  3. **Faux « no-exe »** du premier balayage court (`scan`, avant les correctifs de survey : `.BAT`, noms en majuscules…), jamais relancés : AZULI, HENRIQUE, PIZZ (RUNME.BAT), PHOENKY, MEGACITY (.BAT), XTC_AQUA (START.BAT), insanity, kaarina, solids, korruptio, wamma « hei lopeta », bh-02.
  4. **7 cibles jamais lancées** (CD 66 à 83) : drdesign, mkd_codepolice, flowerpower, paradox2001/demo, banjo, zenvache, propaganda ; + 2 intros 64k de Party 2000 (666-tp10, slamsoft).
- Règle tirée : le passage `scan-full` n'a repris que les éléments qui avaient « marché » au balayage court ; tout échec d'extraction du premier passage est resté sur le carreau.
- **Extension du périmètre (décidée par l'utilisateur le 2026-11-28, si la démo aux cochons reste introuvable)** :
  pousser la recherche jusqu'en 2004 (télécharger les CD PC Team correspondants, au-delà du CD 85) ; pour les CD manquants
  (51, 61, 76…), source préférée : **https://files.scene.org/browse/parties** (parties triées par année), mieux que pouet.
- **À FAIRE (sous Sonnet, confirmé le 2026-11-28)** : rattrapage des 27 éléments hors CD 24 de `items-completude.txt` ; `arj` est installé
  (`arj x` gère les volumes `.A01`… ; brancher dans `survey.extract` pour `.arj` à la place de 7z), puis balayage complet avec sonde et revue des planches.
  Les 25 éléments du CD 24 restent hors périmètre pour l'instant (voir « Trous dans la collection »).

### Rattrapage des 27 éléments (2026-11-29) — `scan-completude/`
- `survey.extract` : `.arj` passe par `arj x -y -v` (volumes `.A01`… gérés). Balayage `--probe 25 --full --win32` de `items-completude27.txt`.
- **ARJ multi-volumes, enfin lancés** : TDC-BEER (BIZ97, logo + ours), GUITAR (menu MIDAS GUS, puis démo), MUNDAI, PLS_SQR (portrait), EDEN, WOMEN (tunnel). Aucun cochon vu sur les planches.
- **Faux « no-exe » réels** : PIZZ, XTC_AQUA, MEGACITY = `DATA.DAT`/`MEGA.DAT` (MZ) renommé en exe par un `.BAT` ; survey ne le voit pas. Lancés à la main par le `.BAT` : PIZZ (tunnel rouge) et MEGACITY (texte bleu) tournent ; XTC_AQUA lance `aqua.exe` puis efface ses fichiers (planche : écran noir, à revoir avec touches/durée). À brancher dans survey : une `.DAT`/sans extension qui commence par MZ + `.BAT` qui la renomme → lancer le `.BAT`.
- **Légitimement non-PC** : kaarina, AZULI, HENRIQUE (exécutables Amiga, hunks 000003F3), 666-tp10-64k, slamsoft-intro, propaganda (Linux), drdesign, mkd_codepolice, flowerpower (applets Java), banjo, zenvache (JavaScript). Rien à faire.
- **Erreurs** : korruptio (CD 64) et wamma « hei lopeta » (CD 66) : PMODE/W, exception 0Eh (défaut de page) ; paradox2001/demo figé écran noir ; insanity (CD 37) « Not enough memory on exec / Executing internal subfile » (DOS4GW?) ; solids : dossier de travail en lecture seule (erreur survey, nettoyé, à relancer) ; bh-02 (CD 78) : `Triebwerk.exe` dans un dossier au nom non UTF-8 (« bär ») non vu par survey ; PHOENKY.ZIP : archive tronquée à la source (42 Ko, pas de répertoire central).
- Reste à faire : brancher le cas `DATA.DAT`+`.BAT` et le nom non UTF-8 dans survey ; relancer solids, bh-02 ; enquêter korruptio/wamma (exception 0E), insanity, paradox2001 ; CD 24 (25 éléments) toujours hors périmètre ; CD 51/61/76 et CD 2003-2004 non faits.

#### Suite du rattrapage (2026-11-29, après-midi)
- `tools/survey.py` : (1) exécutable déguisé (`.DAT`/sans extension MZ cité par `ren`/`copy` dans un `.BAT`) → le `.BAT` est lancé (`disguised_bat`) : PIZZ, XTC_AQUA, MEGACITY passent (`scan-completude2`) ; (2) `extract` : `chmod -R u+rwX` après chaque extraction (dossiers en lecture seule d'une archive : solids ne pouvait ni extraire `musik.zip` imbriqué ni effacer son dossier de travail) ; (3) noms de fichiers CP1252 bruts (« bär ») que le disque ntfs3 refuse : repli `unzip_cp1252` (Python zipfile). bh-02 se lance (`scan-completude4`).
- **bh-02** (Woest) : se lance mais « Debug Assertion Failed » (`_filbuf.c`, `str != NULL`, programme `c:\triebw~1.exe`) = fichier non ouvert : noms avec « ä » (le démon attend peut-être « bär » en ANSI ; correspondance noms Windows/hôte à voir côté Win32). **solids** (DreamHack 99) : exception C0000005 dans `solids.exe`+E047 (Win32 sous HX). Les deux relèvent du chantier Windows.
- **PIZZ / XTC_AQUA** : les captures de `scan-completude2` montraient « TUNNEL.EXE Overwrite [Y/N] » : bogue de survey, les réessais (sans GUS, `--dpmi`) rejouaient le SFX LHA dans un dossier déjà extrait et écrasaient les bonnes captures. Corrigé : `execute` refait le dossier de travail à neuf avant chaque réessai. `scan-completude7` : PIZZ 9 scènes, XTC_AQUA 8 scènes (char, personnages dessinés), pas de cochon. À régénérer : tout balayage antérieur dont un élément s'auto-extrait (SFX) peut avoir des captures faussées par ce défaut.
- **insanity** (CD 37) : « Not enough memory on exec » = le stub DOS4GW ne trouve pas le vrai DOS4GW.EXE (le DOS/32A de substitution n'est pas pris pour l'exec). Avec le vrai DOS/4GW 1.97 copié dans le dossier (profil `prep` copy, lancement de `insanity.exe` directement, PAS `cmd = dos4gw.exe insanity.exe`) : écran « Useless Sound System setup » (4 × Entrée) puis la démo (Paranoid Productions, vaisseau). Profil ajouté dans `profiles.json` (sauvegarde `.bak-completude`) ; `scan-completude5` arrêté à la main après ~500 captures du même effet (1036 s). Hors de `data/profiles.txt` (il exige le vrai DOS4GW.EXE à côté du programme, ce que la base de profils ne sait pas faire), comme 604.exe / 604_install.exe (écran noir / installeur).
- **paradox2001/demo** : survey prenait `604_install.exe` (installeur DOS) : la démo est `604.exe` (Win32, `d3drm`/`ddraw`/`bass`), lancée via `--exe-list` : écran noir 65 s (`scan-completude6`) — à reprendre avec le chantier Windows.
- **korruptio / wamma** (PMODE/W 1.33, moteur « usmp / parts ») : triple faute juste après « parts », quel que soit le son (`--gus`, `--sb pro2`, `--no-gus`) ; avec `--dpmi` (HDPMI) : exception 0Eh, EIP=0023F30F, EDX=5C3A4300 (« \0C:\ »), EDI=00120FE2, ESI=388h. Pas encore élucidé.

#### À reprendre plus tard (décidé le 2026-11-29)
korruptio et wamma « hei lopeta » (PMODE/W, triple faute après « parts ») ; Windows : bh-02 (assertion `_filbuf.c`, noms « ä »), solids (C0000005), paradox2001/604.exe (écran noir) ; insanity (profil dans `profiles.json` seulement) ; PHOENKY (archive tronquée).

### Rapatriement depuis scene.org des parties des CD manquants ou tronqués (2026-11-29)
- Méthode : listes de parties 1999-2002 de https://files.scene.org/browse/parties/ ; dates des parties via demozoo (pages `demozoo.org/parties/ID/`, ~800 pages ; ~1/3 sans date) ; dossiers `demo/` et `in64/` de chacune (`in4k` ignoré) ; comparaison avec `dos-demos` par NOM de fichier (ou taille > 50 Ko) : approximatif, PC Team renomme parfois (8.3).
- Fenêtres de mois : CD 51 (nov. 1999) = parties juil.–nov. 1999 ; CD 61 (oct. 2000) = juin–oct. 2000 + assembly00 + takeover00 (sans date demozoo, ajoutés à la main) ; CD 76 (févr. 2002) = oct. 2001–janv. 2002 + dreamhack01 ; CD 71 = mars–juin 2001 ; CD 73 = juil.–sept. 2001 + chaosconstructions01 + xenox01 ; CD 82 = juin–août 2002 ; CD 83 = sept.–oct. 2002 (CD 74 : fenêtre déjà couverte par celle du CD 76). Fenêtres estimées d'après le contenu des CD voisins : à ajuster.
- Résultat : `dos-demos/sceneorg_cdNN/<party>/<demo|in64>/<fichier>` (cd51 261 Mo, cd61 659, cd71 549, cd73 552, cd76 355, cd82 543, cd83 134 ; 1 008 fichiers). Deux noms à caractères spéciaux (`&`, `'`) récupérés à la main (404 de la requête, mal décodés par le script). Deux zip illisibles même par 7z (corrompus à la source ?) : `sceneorg_cd61/assembly00/demo/kohtuu_b.zip`, `sceneorg_cd76/dreamhack01/in64/f_-_by_painkillers.zip`.
- Scripts dans le scratchpad (perdus) : dzscrape.py, crawl.py, dl.py ; à refaire si besoin. À FAIRE : balayage survey de ces dossiers (`--filter '^sceneorg_'`).

### sceneorg_cd51 balayé (2026-11-29) — `scan-sceneorg-cd51/` (195 archives)
- 138 exit, 44 ok, 6 no-exe (2 `.lha` non extraits, 4 archives sans exécutable), 3 error, 2 timeout, 2 exclues (retirées à la demande : contenu obscène). Aucun doublon de contenu (`--dup-file`) ; doublons de format écartés (`--dedupe-formats`).
- khl-olem (Plutonium) : MIDAS (une Entrée), chargement ~10 s, menu de mode : `{wait:3000}{enter}{wait:12000}1` → 48 scènes. subsonic (`y`, mode `3`), squad (`0`,`0`,`4`,Entrée), ghypno (menu : bas, bas, Entrée), rtp_seko (lancer `graph.exe`, `demo.exe` est le lanceur) : profils ajoutés.
- 54 démos à une scène revues : 23 Win32 (écran noir / `dkrnl32` exception / « Exit code 5 » : chantier Windows, à reprendre : antiq99 ai_origi ; bizarre99 randomruk, randomruk2 ; conference3000 ast-beta ; dialogos99 china, p2501, tlsp2501, hifi8032, space-relations, luxo_w32 ; euskal99 radioactivity, ols, webber ; evoke99 herbst77 ×2, r02, sds-blfi ; fiasko99 daflup, daflup_final ; summerencounter99 r01_by_e, miss_gui, moral_ha, moralhardcandy, toypush, toypushe) ; 31 DOS dont 5 réglées ci-dessus.
- DOS restantes à reprendre (menus à chaîner, notes) : ponies (GUS 1, port 4 = 240h, IRQ 4 = IRQ 7, puis langue…), all_supr (Port 544, Dma, IRQ… `544{enter}3{enter}7{enter}` insuffisant), un_feels / fg_tanu (ASS : Device/Base port/SB IRQ, README « FATAL: Program aborted »), camp_log / cmp_lgs (« fuck you and your tv » : mode 32/24 bpp refusé), summer / trx-sexy (IMS setup, deux Entrées), sl-2001 (stub DOS4GW : vrai DOS4GW.EXE à copier, comme insanity), dallas / kmonofnl (« No DPMI host », `--dpmi` : exception 0Eh), ethik_by / ethik_v2 / h-ethik (DOS/32A exception 0Dh, « searching proper videomode »), dream_hi_fix / dreamfix / fiaskfix (« MIDAS error: File does not exist »), uraz (« Wait - loading », `ptaki.3ds`), contrast (`AION.DAT` absent), tequila (PMODE/W, boucle `in al,60h`), wipe-x-side / xside (`ERROR : dffgq3`, `subst v: /d` : fichier de commandes), batchtro (cmodtsr.exe est un TSR : lancer `batchtro.bat`), unsafe (SFX RAR à passer avant `unsafe.exe`), renz303, randomruk (noirs).
- `{until:TEXT}` de `--keys` permet d'attendre un texte à l'écran : utile pour chaîner les menus.

### Base de profils : réalisation (2026-11-28, soir)
- `src/profiles.rs` + `data/profiles.txt` (960 profils, 92 Ko, intégrés au binaire) ; fichier local
  `~/.local/share/bare86/profiles.txt` prioritaire ; `--no-profile`, `--no-gus`, `--no-dpmi` ; ligne `[profile] …`.
- Programme repéré avant l'analyse des options (`profiles::VALUE_OPTIONS`, test de cohérence avec `USAGE`), y compris
  par binfmt (`./DEMO.EXE`) et par `program =` d'un `bare86.conf`.
- Contenu (`tools/make-profiles.py --pc "CD PC Team" > data/profiles.txt`) : meilleur essai de chaque élément (tous les
  `scan*/results.jsonl`), exécutable ré-extrait et empreinté ; options = `--mips 200 --gus` (règle des balayages) +
  options du profil + `--dpmi`/`--ems 0`/sans GUS décidés par survey ; commande `| …` pour un extendeur, un `.BAT`
  (sauf collection : `.BAT` partagé ou exécutable demandé précisément) ou des paramètres. Prép. (SETUP) signalée dans le nom.
- Vérifié : R_TV (`--mips 60`), rpl_star (`| dos4gw.exe movie.exe` → écran IMS ; sans profil « No DPMI host present »),
  `./movie.exe` par binfmt. À régénérer après de nouveaux balayages.

### Retained mode, AVIFIL32, DKRNL32 (2026-11-28, nuit) — fork HX .27, DirectX 7a
- **lbt** : PAS réglé. D3DX 7 (lié statiquement) crée un 2e périphérique Direct3D sur le même objet DirectDraw (contexte de rendu
  dans une texture) ; la DirectDraw de Wine refuse (« Only one Direct3D device per DirectDraw object supported », encore dans Wine
  actuel). Méthode : point d'arrêt `BARE86_HWBP` sur `_CxxThrowException`, objet levé = « _Create3DDevice - Could not create D3D
  device » ; puis wine9x de débogage (`git worktree` + `config.mk.debug`, sous-modules nocrt/pthread9x à copier).
- **Gagnées (0 → …)** : radiance 103 (jusqu'au bout), spacemess 33, orion « Purple » 208 (jusqu'au bout, profil `--ddraw wine` :
  exe compressé), MADNESS 29.
  * `d3drm.dll`/`d3dxof.dll` natives de Microsoft (DirectX 7.0a, `DX7Aeng.exe`, copie Wayback de download.microsoft.com, identiques
    au DX7a français du CD 55) au-dessus de la DirectDraw de wine9x ; Bare86 les télécharge (`ensure_dx7`).
  * Fork HX **.27** : DKRNL32 (projection de fichier : le pointeur du handle dupliqué est partagé avec le programme → sauvé/rétabli ;
    `FindResource` d'un nom illisible → introuvable), MSVFW32 (`IC…` sans compresseur), WINMM (`mixerGetID`), AVIFIL32 (nouvelle,
    sans AVI). Bare86 `c93a7d0`.
- Non-régression (`scan-win12reg`, `scan-d3d12`, puis relances une à une `scan-reg5old`/`scan-reg5new`) : pas de recul imputable ;
  rzr-fn2 ne fait plus de triple faute (45). tatsu : « HLT with IF=0 » aussi avant (à instruire).
- Profils : orion (Entrée, `--ddraw wine`), radiance, spacemess (Entrée) ; base de profils 964.
- Sauvegarde des téléchargements tiers : `tools/archive-downloads.py`, sur le Seagate et SamData (« Bare86 - archives tierces »).
- Reste : lbt (2e périphérique D3D), tatsu, DINPUT8, flush ; neveragain trop rapide.

### tatsu (Fairlight) — enquête (2026-11-28/29) : cause trouvée (2026-11-29)
- Va plus loin qu'avant grâce à `d3dxof.dll` (importée par `tatsu.fx`) : écran de chargement (Tokyo), puis plante vers 30 s.
  Le « HLT with IF=0 » n'est qu'une conséquence (faute ring 0 d'HDPMI pendant la sortie d'urgence).
- Faute déterministe (vitesse, son, ddraw sans effet) : `tatsu.fx`+1C4F9 (chargé en 2E00000), `delete[]` d'un tableau
  d'objets de 12 o (classe à vtable 10038EC8, destructeur 1001F45C) ; tableau en 0358BA04, compteur `new[]` en 0358BA00
  (30 = 1Eh légitime) ÉCRASÉ par 0358B00C → itération à partir de 2B80FA88.
- `tatsu.fx` décompressé avec le VRAI UPX `~/.local/opt/upx-5.3.1/upx -d` (pas /usr/bin/upx = upx-lx) ; désassemblage
  `objdump -d -M intel`, base fichier 10000000.
- Point d'arrêt d'écriture (`BARE86_HWBP=358BA00 BARE86_HWBP_W=1`) : ne voit que 0 puis 1E → l'écriture vient d'un
  contexte invisible (hôte / mode réel). NOUVEL OUTIL (non commité au départ) `BARE86_WATCH=lin` (src/machine.rs) : relit
  le mot à chaque sortie (pagination active), affiche les sorties depuis la dernière lecture et les registres des
  appels à l'hôte. Résultat : le changement 1E → 0358B00C arrive pendant une série d'`INT 21h AH=40h` (écriture
  caractère par caractère, BX=5 : texte « …ption », sans doute un message d'EXCEPTION de DKRNL32 dans hxstderr.log),
  retour en 24AF84 = enveloppe INT 21h de DKRNL32 (thread.asm).
- PISTE : une PREMIÈRE exception (de première chance, gérée par la démo) a lieu avant ; c'est son traitement par DKRNL32
  (écriture du message, contexte/EXCEPTION_RECORD sur une pile ou un tampon) qui écrase 0358BA00. À faire : trouver cette
  première exception (DKRNL32 de débogage, mais elle remplit le tas de 12345678h ; ou BARE86_WATCH + chercher
  « exception » dans hxstderr.log avec la DKRNL32 normale), et où DKRNL32 écrit en la traitant.
- Essai écarté : DKRNL32 qui met toute allocation à zéro (même plantage).
- **CAUSE (2026-11-29)** : pas d'écriture cachée. `BARE86_WATCH` relit maintenant aussi l'adresse PHYSIQUE juste après
  chaque retour de KVM (invité / hôte) et liste les alias linéaires : écriture de l'INVITÉ, une seule projection. Le point
  d'arrêt d'écriture la voit bien (3e arrêt, `tatsu.fx`+304C6 : `__sbh_free_block` du tas V6 de la CRT, le chaînage
  écrase le premier mot du bloc libéré). Enchaînement :
  * `tatsu.fx`+1C5xx (moteur de la démo) : avec un traitement des sommets MATÉRIEL (`GetCreationParameters`, 0x50/0x80),
    exige `D3DCAPS8.MaxVertexBlendMatrices >= 2`, sinon `D3DXERR_SKINNINGNOTSUPPORTED` (0x88760B57) ;
  * chemin d'erreur : deux objets (classe vtable 10038EC8) partagent le même tableau → double `delete[]` ; le premier
    libère le bloc (le free de la CRT écrit son chaînage sur le compteur `new[]`), le second boucle sur ce compteur.
  * wine9x (1.7.55) annonce `MaxVertexBlendMatrices` = `gl_info->limits.blends` = 1 (pas d'ARB_vertex_blend chez Mesa),
    car notre opengl32 n'offre pas GLSL : backend ARB + `ffp_vertex_pipe`. Avec GLSL (≥ 1.20, ARB_vertex_shader /
    fragment_shader), wine9x prend `glsl_shader_backend` + `glsl_vertex_pipe` (4 matrices, mélange fait en GLSL).
- Essais écartés : `--set __MSVCRT_HEAP_SELECT=__GLOBAL_HEAP_SELECTED,1` (tas système de DKRNL32 : son chaînage est
  aussi dans le premier mot → plante plus loin, EIP=19C) ; DKRNL32 d'essai qui ne libère rien et met le premier mot à 0
  (triple faute : la démo réutilise ensuite des objets libérés). Seule vraie correction : ne pas passer par ce chemin.
- **Suite : GLSL dans le relais OpenGL** (glext.txt + gen.py, `glShaderSource`/journaux écrits à la main, chaîne
  GL_SHADING_LANGUAGE_VERSION), puis balayage D3D complet (le backend change pour TOUTES les démos D3D).

### GLSL dans le relais OpenGL (2026-11-29)
- `glext.txt` : GL_ARB_shader_objects / vertex_shader (noms ARB ; wined3d les prend à défaut des noms du cœur,
  `MAP_GL_FUNCTION`). `glShaderSourceARB` écrite à la main dans la DLL (`shader_source` : morceaux réunis, envoyés en
  ligne par `glShaderSourceBARE86`, rejouée dans `special_ext`). `GL_SHADING_LANGUAGE_VERSION` = « 1.20 » (5e chaîne de
  `glGetString`). Extensions annoncées : ARB_shader_objects, vertex_shader, fragment_shader, shading_language_100.
- Effet : wine9x prend `glsl_shader_backend` + `glsl_vertex_pipe` + `glsl_fragment_pipe` (au lieu d'ARB + ffp + arbfp).
  **tatsu tourne** (120 s sans plantage, 1195 images, scènes 3D : lettres, vortex, couloir).
- Non-régression : `scan-d3d13` (liste d3d1, 27) et `scan-win13reg` (liste win9reg, 81), 120 s, 4 en parallèle, puis
  les 14 écarts relancés UNE à une, sans/avec GLSL (`scan-reg13old` / `scan-reg13new`, liste dans le scratchpad) :
  * reculs réels avec GLSL pour tous : **MADNESS** (seule une bande en haut de l'écran, boucle détectée à 67 s),
    **rzr-fn2** (triple faute à 67 s), **thermo_plastique** (43 → 19 images retenues, rendu pourtant correct),
    blow_fnb (−7), dtsborn (−7), tings33d (−4) ;
  * gains : obs_dp 26 → 57, hjb_funk 9 → 58 (sortait à 23 s ; instable avant), stars +5, jupiter3 +3 ;
    tatsu, spacemess, orion, radiance (ces trois-là : déjà gagnés par la release .27, d3d12 était plus ancien).
- **Décision : GLSL sur option `--glsl`** (défaut : non annoncé ; les fonctions restent dans la DLL). Profil de tatsu :
  `--glsl` (profiles.json + data/profiles.txt). Test `opengl::tests::glsl_shader_source_compiles`.
- Pour en faire le défaut : instruire MADNESS (retained mode, D3D ≤ 7 : blitter/surfaces du chemin GLSL ?), rzr-fn2,
  plastique ; voir si obs_dp / hjb_funk gagnent vraiment avec GLSL (relancer plusieurs fois).

### MADNESS (Orion, 1999, D3D 6) — 2026-11-29
- Pas d'AVI à décoder : AVIFile ne sert qu'à ENREGISTRER (dossier `video/` vide). Textures = BMP intégrés.
- **Couleurs fausses (tous chemins)** : textures dessinées par GDI dans le DC d'une surface système 5-5-5 (section DIB de
  wined3d, `BI_BITFIELDS` 7C00h) depuis un bitmap compatible de l'écran 5-6-5 ; le `BitBlt` de DGDI32 copiait brut
  (16→16). Fork HX `eb51dbe` : `_is555` (DC 15 bits, DIB 16 bits `BI_RGB` ou masque 7C00h) + conversions 565↔555,
  8/24/32→555, 555→24/32. Vu avec un DGDI32 de débogage (`tools/hx-build/dll-build-debug.sh DGDI32 DIR "-D_DEBUG -D_GDI32_=1" "DKRNL32.lib"`).
- **Noir avec `--glsl`** : lumière ponctuelle D3D 6 de portée (`dvRange`) 0. Le chemin fixe d'OpenGL ignore la portée
  (att = 1/(c + l d + q d²)) ; le pipeline GLSL de wined3d en mode « legacy » (D3D ≤ 6) calcule (R−d)/R → NaN.
  Fork wine9x `9d04221` (glsl_shader.c) : portée ≤ 0 → atténuation du chemin fixe. Même image avec et sans GLSL.
- Rayures restantes : présentes dans les deux chemins, sans doute l'esthétique de la démo (pas de référence vidéo).
- Outils : `BARE86_KEEP_WINE9X=1` (garde un wine9x compilé à la main), noms des fonctions d'extension dans
  `BARE86_GLTRACE`, `BARE86_GLTRACE_LONG=1` (24 mots d'arguments).
- Releases à faire (accord de l'utilisateur) : HX .28 (DGDI32), wine9x bare86.2 (wined3d).
- Non-régression des nouvelles DLL (sans GLSL) : `scan-d3d14` / `scan-win14reg`, puis relances une à une
  (`scan-reg14old/new`, `scan-three-old1/2`, `scan-three-new1/2`, `scan-duckA…D`) : **aucun recul stable**. Démos
  instables d'un essai à l'autre, DLL égales par ailleurs : ducktrination (59 ou 26 images, CPU 0,1 ou 0,5, même
  installation), plastique (19 à 43), tings33d (9 à 24), bitwise-array (16 à 27), rzr-fn2 (triple faute intermittente).
  Les « reculs » de GLSL de la veille sur plastique / rzr-fn2 sont donc du bruit ; MADNESS était réel (réglé ci-dessus).

### Releases et GLSL par défaut (2026-11-29, soir)
- Publiées : HX **v2.24-bare86.28** (DGDI32 BitBlt 565↔555, README item 28) ; wine9x **v1.7.55.45-bare86.2**
  (`wined3d.dll` éclairage legacy GLSL ; `winedd.dll` relié à la nouvelle lib ; wined8/9 repris de bare86.1).
  Bare86 `75dd5d9` (constantes de `src/runtime.rs`). Sauvegarde `archive-downloads.py` refaite sur le Seagate et
  recopiée sur SamData (60 fichiers, `sha256sum -c` sans erreur).
- Bogue corrigé : une installation neuve n'avait pas MSVFW32.DLL (sa liste d'empreintes garde une ancienne version du
  fork, et « absent » n'était installé que pour une liste vide) → MADNESS ne démarrait pas. Tout fichier du fork absent
  est maintenant installé. Vérifié sur une installation vierge (`XDG_DATA_HOME` neuf).
- **GLSL par défaut** (`--no-glsl` pour le retirer ; `--glsl` reste accepté, profil de tatsu inchangé).
  Balayage `scan-d3d15` / `scan-win15reg` (GLSL) contre `scan-d3d14` / `scan-win14reg` (mêmes DLL, sans) : D3D sans recul
  (rzr-fn2 +28, MADNESS +4) ; Windows : 6 reculs apparents relancés deux fois chacun avec / sans (`scan-r15no1/2`,
  `scan-r15gl1/2`) : aucun stable (handwork 20/20/20/20, dmg_chrome 53-59, yxskaft 16-56, stars 2-10, blow_fnb 45-51,
  taste 57 sauf un essai GLSL à 9 : démo instable déjà connue, famille WM_PAINT).
- **À reprendre : stars** (`stars_stars_by_acid_rain.zip`, Lobotomia, PC Team 64, in64) s'arrête prématurément sur
  `dkrnl32: exception C000001D` (instruction illégale), avec ou sans GLSL (2 à 10 images retenues). Non instruit.

### À instruire : INT 68h AH=43h et VBE/AF (noté le 2026-11-30)
- Bare86 gère VBE 1.2/2.0 (4F00-4F03, 05-09, 0A) ; absents : 4F04h, VBE 3.0, VBE/AF (aucune trace dans le code).
- Dans les résultats de balayage (`scan*/results.jsonl`), 23 démos (CD 29 à 59) affichent « INT 68h AH=43h not handled » : `ok` pour 15 (fusion_b et bleed annoncent « VESA 2.0... » juste avant), `exit` pour 8 (hypno2, tdc-rage, decapita, arse, milleniumfever, mafia, mindctrl, fastintro_23). Hypothèse non vérifiée : sonde d'accélérateur (VBE/AF ?), cf. dossiers `ACCEL_ERROR_IN` / `NO-ACCEL_*` du CD 50.
- pls_sunf (GRV97, CD 29) : « Protected mode vesa interface not found, try page switching mode ».
- À FAIRE après le balayage du CD 76 : `--trace-int` sur fusion_b ou bleed pour voir qui appelle INT 68h AH=43h et ce qu'il attend ; relire aussi les résultats du CD 76.

### sceneorg_cd61 et sceneorg_cd76 balayés (2026-11-30) — `scan-sceneorg-cd61/` (251 résultats), `scan-sceneorg-cd76/` (98)
- CD 61 : 130 exit, 74 ok, 33 no-exe, 13 error, 1 timeout (planches revues par l'utilisateur). CD 76 : 51 exit, 34 ok, 6 error, 4 no-exe, 3 timeout (planches non revues). Aucun message VESA/INT 68h dans le CD 76.
- **À reprendre, CD 61** :
  * triple faute (`processor shutdown`) : assembly00 puff_dan, radiohuu ; horizon00 quarantino ; scene_event00 in64/jkf ; `HLT with IF=0` : assembly00 pornstar, conference7007 inq-hv_w32_final (Win32 probable) ;
  * « end of input: session stopped » : proxy1886 retroac-media, vlp-the_return_of_vlp ; reboot00 not_mouth, not_sorry, pdr-firefield ;
  * « DOS error 0Bh » (format) : evoke00 fr05_p, konsum_fix (Win32 ?) ; timeout : assembly00 downtown ;
  * no-exe (33) : surtout des 64k/Amiga/BeOS/formats non-PC (.lha non extraits : alternative00 spedes, assembly00 apx-elec, proxy1886 ×4) ; à vérifier : assembly00 in64 (10), metatag, obeeh_tu, plastico, lapsus_b, ahonen_d ; chaos00 brkdown ; flag00 7min ; kindergarden00 xaa ; takeover00 ryo_unt ; underground_conference00 ×2 ; evoke00 bg-vol01, nce_welt ; scene_event00 adam_7_r ; alternative00 vlp-demo, manse.
- **À reprendre, CD 76** :
  * « end of input: session stopped » : dreamhack01 superfluous_by_yaphan et super_fluous_fixed-ver ;
  * « DOS error 0Bh » : dialogos2001 fr-015_la_sculpture, in64 discoranger ; theparty01 in64 mfx_4thn-win32 (Win32) ;
  * timeout : dialogos2001 vfwin_3 ; dreamhack01 yngvenator ; theparty01 retrow07 ;
  * no-exe : dialogos2001 in64 treppe ; dreamhack01 plastro (Java) ; theparty01 hybrisnemesis (lyrics), in64 mfx_4thn ;
  * archive corrompue à la source : dreamhack01 in64 f_-_by_painkillers.
- **Trace de fusion_b (2026-11-30, `--trace-int`)** : l'appel est `INT 68h AX=4300h` (registres de l'appelant périmés, ES:DI=F000:046F), retour CF=1 sans rien changer ; AX=4300h est la forme d'un test d'installation XMS (INT 2Fh AX=4300h), pas une fonction VBE/AF. Aucun `INT 10h AX=4Fxx` dans les 15 s de la trace (la démo s'arrête sur « end of input » avant l'écran). L'hypothèse VBE/AF est donc non confirmée, probablement fausse : voir plutôt le code de la démo (INT 68h = vecteur en mode protégé ?). Non poursuivi.

### État des lieux CD 31 à 41 et démos à une scène (2026-11-30)
- 652 éléments (derniers résultats de tous les `scan*/results.jsonl`) : 258 no-exe (images, musiques, infos, Java : légitimes pour l'essentiel ; à vérifier : TP97_JAVA_*, TP97_MISC LHA/ARJ, Styler_STYL_SRC, ixademos ASTRAL32/JIZZ32/STASH32), 225 exit, 161 ok, 4 timeout (ewox_dem, blobs.com, aojpptci.com, paxnvmpe.com), 2 error (2_victims, fam_x_family : « end of input »), 2 bad-archive (NN97_64K, NN97_FST, CD 32). CD 41 : pas de démos (jeux du commerce), pas un trou.
- **73 résultats à UNE scène** (24 exit, 49 ok) = 67 éléments : liste dans `CD PC Team/items-une-scene.txt`. Beaucoup viennent d'un dernier passage COURT (`scan-cfg` 60 s, `scan-m200` 40 s, `scan-97a`) et non d'un `--full` ; d'autres sont légitimes (magazines disque, programmes d'aide, publicités `vnt`/`rtm`, Win32 sortis en 5 s).
- Rescan (`systemd-inhibit` contre la veille) dans **`CD PC Team/scan-une-scene/`** : `--items items-une-scene.txt --full --limit 600 --every 2 --idle 60 --jobs 4 --probe 25 --win32 --profiles profiles.json`. À faire : revoir les planches, puis mettre à jour profils et notes.
- **Périmètre resserré (2026-11-30, décision de l'utilisateur)** : seuls comptent les dossiers « demo » et « in64k » (démos et intros 64K) ; `misc`, `mags` (et graphismes, in4k, java, jeux, applications de test 3dfx) hors sujet. Liste filtrée : `CD PC Team/items-une-scene-demo.txt` (rescan dans `scan-une-scene/`, le premier essai sur 67 éléments est dans `scan-une-scene-premier-essai-abandonne/`). Les éléments sans catégorie (NATURE, STARSYST, warpglid, Styler, ixademos, am98, tg98/demo, abduct98…) sont gardés.

### Rescan des démos à une scène (2026-11-30) — `scan-une-scene/` (33 éléments), `scan-une-scene2/` (9)
- **`scan-une-scene/`** (liste `items-une-scene-demo.txt`, `--full`) : 13 éléments passent de 1 scène à ≥ 4 (LOSTINTH 48, MELONI 51, ELF-WAH 128, NN97_L52 83, NN97_64K 97, tdc-rage 98, snoodle 56, immort 194, FL_GAZ 69, REHASH 89, decapita 17, visitors 102, NATURE 4).
- **Restés à une scène : diagnostic par les planches** : bloqués sur un menu ou une question : Styler et coffee (MIDAS « Accept »), DD_PAIN (carte son : 4), mindflow (`soundcard?` 1 = GUS), vection (musique : 1), anataus (mode : 1 = 320×240 15 bits), orthicon (« grayscale mode ! press '~' »), deepblue (faux écran bleu, Entrée), CLEANER (logo Fire Dream). Win32 : warpglid (écran noir), IXALANCE (« Can't open IXA file! »). **reflex et in64** (même `demo.exe`, 36 Ko) : « loading... please wait » figé 500 s sous HDPMI32 ; à instruire.
- **`scan-une-scene2/`** : touches ajoutées dans `CD PC Team/profiles.json` (sauvegarde `profiles.json.bak-unescene`, liste `items-une-scene-2.txt`). Résultat : **Styler résolu (112 scènes)** ; coffee 2, anataus 2, vection 2, orthicon 1 (sort en 13 s après `~`), CLEANER 1, deepblue 1, DD_PAIN 1 (timeout 691 s), mindflow 1 (timeout 691 s). Planches NON revues : cause des échecs inconnue (mauvais choix de menu, attente trop courte, ou plantage après le menu).
- **À reprendre** : revoir les planches de `scan-une-scene2` (orthicon d'abord) ; reflex/in64 ; **orthicon annonce « grayscale mode » et le menu d'anataus étiquette le mode 7 « (Grayscale) »** : vérifier que ce n'est pas un défaut de VBE de Bare86 (attributs 4F01h : le bit couleur 0x08 est posé dans `write_mode_info`, `src/bios.rs`) ; warpglid et IXALANCE relèvent du chantier Windows.
- Les profils ajoutés ne sont pas encore reportés dans `data/profiles.txt` (régénérer avec `tools/make-profiles.py` après le tri).
- Méthode : lancer les balayages avec `run_in_background` (sinon aucune notification de fin) et sous `systemd-inhibit --what=sleep:idle` (la veille a déjà interrompu des balayages).

## Un dossier de résultats par CD : `scan-cdNN/` (chantier ouvert le 2026-11-30, décision de l'utilisateur)
**Pourquoi** : comparer, CD par CD, le contenu du CD et les sorties de Bare86, et tester tous les profils. Les résultats étaient éparpillés dans une centaine de `scan*/` ; désormais **un dossier par CD, nommage identique (`scan-cd27`, `scan-cd28`…), tout y est centralisé** (démos DOS et Windows), et le résultat final d'un CD doit être là. Périmètre : intros 64K et démos seulement. Principe : ne pas tout relancer (on a déjà énormément de démos fonctionnelles) ; enrichir la base de profils avec ce qui n'y est pas encore.
- **CD 27** : `scan-cd27k` (28 éléments, tous fonctionnels, référence de l'utilisateur) renommé `scan-cd27` ; l'ancien `scan-cd27` (44 éléments, 2026-11-22) est devenu `scan-cd27-ancien-44`.
- **`tools/cdscan.py`** : pour chaque CD, liste les éléments du périmètre (catégories de `targets.py` + règles de `docs/scope-cd.txt` : `+` inclut, `-` exclut, `!` défaut connu/cas à reprendre), prend dans TOUS les `scan*/results.jsonl` le meilleur résultat de chaque élément, et compose `scan-cdNN/` (`results.jsonl`, `shots/`, `sheets/`, `items-cdNN.txt`, `todo-cdNN.txt`, `COMPARAISON.md` : tableau contenu du CD ↔ sorties, avec le scan d'origine). Idempotent : relancé après un essai, il retient automatiquement le meilleur résultat. `targets.py` ignorait `in64k` (CD 33, 36) : corrigé.
- **Méthode d'un CD** : (1) `cdscan --compose --todo` ; (2) relancer SEULEMENT les éléments faibles (`todo-cdNN.txt`) avec `survey.py --redo --full --limit 600 --every 2 --idle 60 --probe 25 --win32 --profiles profiles.json` ; (3) pour ceux qui restent : planches (`sheets/`), essais à la main (`tools/tryitem.py`), puis profil dans `profiles.json` ; des dossiers d'essai peuvent exister à côté (`scan-cdNN-essaiK/`, lus comme sources par `cdscan`) mais **le résultat final est recopié dans `scan-cdNN/`** par `cdscan --compose` ; (4) défauts du CD (archive tronquée, fichier vide, utilitaire) : ligne `!` dans `docs/scope-cd.txt`, pas de relance ; (5) en fin de CD : reporter les profils dans `data/profiles.txt` (`tools/make-profiles.py`).
- **Premier passage CD 28 à 40** (lot `todo`, ~48 éléments relancés) : CD 29 53→56 corrects, CD 30 25→27, CD 40 14→16 ; le reste demande des profils (menus de son/mode) ou relève de défauts. CD 41 : pas de démos (jeux du commerce).

### CD 29 terminé (2026-11-30) — `scan-cd29/` : 67 éléments du périmètre, 58 corrects, 7 défauts connus/cas notés, 0 à relancer (65 éléments après exclusion des deux jingles ARC)
- Avant : 56 corrects, 11 à instruire. Profils ajoutés dans `profiles.json` (sauvegarde `profiles.json.bak-cdscan`) : **FIRETEMP** et **MRT-NKP** (Garbage : `MIDAS.CFG` de 14 octets → étape `prep` qui lance `Msetup.exe` / `SETUP.EXE` puis Entrée ×6, comme BTMNSCKS ; MRT-NKP 62 scènes, FIRETEMP 8) ; **PLACE2BE/64KO** (UTOPIC) : cause réelle = Bare86. Le précalcul lit le compteur 40h en boucle comme source de hasard (~1 M de lectures) et chaque lecture d'une série cédait 100 µs à l'hôte (`pit_poll`, src/machine.rs) : ~8 000 lectures/s, précalcul de 80 s. Nouvelle option **`--no-pit-yield`** (profil) : l'intro complète tient en 22 s (9 scènes : Savage, tore, crédits). Piège annexe : le second essai automatique `--dpmi` de survey donne « Extended memory allocation failure » et masque le vrai résultat. À garder en tête : d'autres démos à précalcul « étrangement long » peuvent avoir le même mal (voir `--stats` : `pit_yields` ≈ `io_ports 040h`) ; **ARC-DEMO** (question hongroise : `i`), **ARC-64K** (Entrée ×2).
- Défauts du CD vérifiés dans l'ISO (`CDPRO29.iso`) : `PHOENKY.ZIP` tronqué à 42 071 octets (exécutable de 1,2 Mo incomplet : introuvable ici, à chercher sur scene.org) ; `RTL97/DEMOS/YOE-JOOK.ZIP` vide (la vraie démo est dans `RTL97/DEMO/`, 299 scènes) ; `MOTFIX` = correctif VESA de Motions, pas une démo (hors périmètre de fait).
- **À reprendre (notés `!` dans `docs/scope-cd.txt`)** : `CNT-OOC` (Out Of Control, Contract) code la GUS **en dur à 220h** (ports 320h-327h, attente `in al,dx / cmp al,0` sur 300h) alors que Bare86 la place à 240h : reste sur « Loading... » ; piste = option de base de la GUS ; `CLEANER` (diaporama ANSI : LAUNCH.EXE + 4 .COM + MOD, reste sur le logo Fire Dream quelles que soient les touches ou la carte) ; **ARC-DEMO et ARC-64K exclus du périmètre (2026-11-30, décision de l'utilisateur)** : ce sont des jingles (lecteur de MOD GUS « endjinn » + écran de texte fixe), pas des démos ; résultats plausibles mais courts à confirmer sur une référence : ONC (carte d'anniversaire), PLACE2BE (3 scènes).
- `data/profiles.txt` régénéré (`tools/make-profiles.py`) : 975 → 1 404 profils (inclut les balayages scene.org et rattrapages depuis la dernière régénération) ; `cargo test profiles` passe.

### CD 35 terminé (2026-11-30) — `scan-cd35/` : 23 éléments du périmètre, 21 corrects, 2 notés (Windows), 0 à relancer
- **ASTRAL32, JIZZ32, STASH32** (`ixademos`, Ixalance) : l'archive ne contient qu'un `.IXA` ; la démo se joue avec le lecteur `IXALANCE.EXE` (celui de `IXALANCE.ZIP`, boîte « Ouvrir *.IXA » sans argument). Profils : `prep` copie `CD PC Team/outils/IXALANCE.EXE` (extrait du CD) + `cmd ["IXALANCE.EXE","ASTRAL.IXA"]`. `IXALANCE.ZIP` (lecteur seul) exclu du périmètre. Résultats : 5, 12 et 42 scènes ; **couleurs à vérifier** (cyan/vert dominants : palette ?).
- **Cause trouvée côté HX** : le lecteur plantait (`dkrnl32: exception 0` à 4025D7) sur une **division par zéro** : `GetDeviceCaps(hdc, HORZRES) / GetDeviceCaps(hdc, HORZSIZE)` et DGDI32 renvoyait 0 pour HORZSIZE/VERTSIZE. Correctif dans le fork HX (`~/Dev/HX`, commit `9b29ecd`, `SrcEmu/DGDI32/DEVCAPS.ASM` : HORZSIZE/VERTSIZE déduits de 120 dpi, ASPECTX/Y/XY = 1) **PUBLIÉ le 2026-12-01 : fork HX `v2.24-bare86.29`** (accord de l'utilisateur ; README du fork item 29 ; `src/runtime.rs` : URL, SHA-256 de DGDI32 `a155cb3d…`, l'ancien `55c3c281…` ajouté aux remplaçables ; installation neuve vérifiée). Test sans publier (pour mémoire) : copie de `~/.local/share/bare86/{HX,DOS32A}` dans `xdg/bare86/`, DLL remplacée, `XDG_DATA_HOME=…/xdg`.
- **DD_PAIN** (Painsymp) : menu de son à 6 questions : `4` (SB16), `2` (base 220h), `1` (DMA 8 bits), `5` (DMA 16 bits), `5` (IRQ), `1` (qualité) ; 31 scènes (1 avant).
- **À reprendre (Windows, notés `!`)** : `entry038` (Planet Cornball, OpenGL : noir avec notre opengl32 ; leur OPENGL32.DLL 3dfx donne 3 images) ; `Venom 3dfx Demo` (DirectX 5 : écrit sa clé de registre avec « Driver Name= » vide et sort en 8 s ; cherche `vmdisp9x.dll`).
- **Défaut de `cdscan` corrigé** : quand le meilleur résultat était déjà dans `scan-cdNN/` (composition précédente), les captures n'étaient pas rafraîchies (MRT-NKP, FIRETEMP, PLACE2BE restaient sur d'anciennes captures) ; tous les CD 27–41 recomposés.

## PLAN DE REPRISE (état au 2026-11-30, fin du CD 35)
1. **Fait** : CD 27 (référence), 29, 35. **Restent, dans l'ordre** : **37** (11/16 : coffee, soepkip3, takeover98/in64 dossier, mindflow, reflex — voir « Restés à une scène »), **28** (37/41 : HLC-JRM.ARJ et FUSED réglés le 2026-12-04, SD_COLF, SATURNE), **31** (13/16 : AZULI et HENRIQUE `no-exe` — peut-être comme les `.IXA` : données sans lecteur ; NATURE), **33** (12/15 : XTC!PART, XTC_ASS, CLEANER in64k = même démo que CD 29), **34** (9/11 : STARSYST, warpglid Win32), **40** (16/19 : vection, defcon1, orthicon), **30** (27/28), **32** (57/58 : NN97_64K corrompu), puis vérification de 36, 38, 39, 27 (lire les `COMPARAISON.md`). CD 41 : pas de démos.
2. **Méthode** : voir « Un dossier de résultats par CD ». Réflexes appris : (a) un `no-exe` peut être un fichier de données avec un lecteur ailleurs (`.IXA`) ; (b) un précalcul « interminable » peut venir de Bare86 (`--stats` : `pit_yields` ≈ lectures de 040h → `--no-pit-yield`) ; (c) `tryitem.py` n'ajoute PAS `--gus` (survey si) : `"--opts=--gus"` ; (d) menus de son à plusieurs questions : avancer une question à la fois et regarder la dernière capture.
3. **Fait le 2026-12-01** : release du fork HX `.29` publiée. L'utilisateur refera lui-même un balayage manuel de tous les CD, un par un, plus tard : les `COMPARAISON.md` et `todo-cdNN.txt` sont faits pour cela.
4. **Cinq entrées de périmètre « à confirmer »** dans `docs/scope-cd.txt` (DSS_EXDS, K_MLINK, am98/amb et xamb, rts).
5. **Chantiers transverses** : GUS à 220h (CNT-OOC, CD 29), CLEANER (CD 29/33), PHOENKY et NN97_64K corrompus (chercher sur scene.org), `reflex`/`in64` figés sous HDPMI32, orthicon « grayscale mode » (VBE), warpglid/IXALANCE-couleurs/entry038/Venom (Windows), INT 68h AH=43h (i_want_t, CD 39).
6. **Après les CD 27–41** : même méthode pour 42 et suivants ; catalogue des résultats et site de captures (voir [[objectifs-recherche-demos]]) ; régénérer `data/profiles.txt` (`tools/make-profiles.py`) à chaque fin de CD.

## CD 28 revu à la main (2026-12-04)
- **HLC-JRM.ARJ (SAINT, ASM97)** : RÉGLÉ. `P.EXE` ouvre `data\alku.m?h` avec l'octet 94h (« ö » CP437) alors que le fichier extrait de l'ARJ porte 99h (« Ö », nom OEM, pas de l'UTF-8) : Bare86 écartait les noms hôtes non UTF-8 (`vfs::read_dir`) et ne mettait en majuscules que l'ASCII. Désormais ces noms sont visibles comme noms 8.3 natifs et comparés en majuscules CP437 (`fs::oem_upper`) ; test `oem_host_name`. Reste cosmétique : `DIR`/`COPY` du shell affichent ces noms en UTF-8 avec remplacement. D'autres démos extraites d'archives avec accents ont pu échouer pareil (à chercher dans les balayages : « fichier introuvable » sur un nom avec un octet ≥ 80h).
- **SD_COLF (Children of the Light)** : plantage intermittent (triple faute ou gel sur le starfield, ≈ 1 fois sur 2 avec le binaire du 2026-12-04 ; sinon la démo se joue normalement). Message « must have your command.com as EASY.com » inoffensif (la démo cherche `320200.drv`, absent de l'archive, puis `easy.com`, et continue). Le `int3` à 014D:0307 est un point d'arrêt de la version de développement (vecteur 3 = IRET sous DOS). Avant la faute : `INT F4h/F8h/FCh/FEh AH=00h not handled` (code exécuté n'importe où) puis `DOS/4GW error 2001 exception 0Dh at 18:2FC`. Taux inchangé avec `--no-gus`, `--mips 50`, `--no-jit`, `--no-pit-yield`. **Décision : laissé pour le « debug de fin de projet »**, avec la triple faute rare de Second Reality. **RÉGLÉ le 2026-12-11** : IRQ injectée sous IF = 0 après une rafale de l'interpréteur (voir « SD_COLF : IRQ injectée sous IF = 0 »).
- **FUSED (Raw Arts, Win95, Assembly '97)** : **RÉGLÉ le 2026-12-04 (fork HX `v2.24-bare86.30`, voir « Résolution » en fin de point)**. « reste sur loading » avec un curseur Windows. Ce n'est PAS une fonction manquante : aucun import introuvable (ddraw, gdi32, kernel32, user32, winmm ; `dsound.dll` n'est jamais chargé), aucun message. Diagnostic :
  - Le son passe par **MIDAS 0.6 en `waveOut`** (pas DirectSound) : `waveOutOpen` sans rappel, blocs de 5520 octets, `waveOutWrite` ≈ 16/s ; le son sort au rythme de la carte mais le WAV est muet (tampon de mixage à un décalage constant : pas de musique).
  - MIDAS crée un **thread de mixage** (`CreateThread` 0x421EF5 → fonction 0x411424 : `poll` 0x411380 sous la section critique MIDAS `0x4BA570`, puis `Sleep([428E18] = 20)`), priorité +1. Le **thread principal reste bloqué dans `EnterCriticalSection(0x4BA570)`** (adresse de retour 0x4114F2, sauvegardé dans `Sleep` de DKRNL32). Le thread de mixage occupe 100 % du processeur invité (63 % des échantillons dans la routine d'écrêtage 32→16 bits à 0x421C30, appelée avec 1764 échantillons à chaque fois ; ≈ 60 % de ces échantillons dans le mixeur, le reste dans l'IRQ 8 de HX), et le journal de DKRNL32 de débogage (`SET DKRNLDBG=16` dans le shell de Bare86 trace `Sleep`) ne montre **aucun `Sleep` du thread de mixage** : `poll` ne rend jamais la main, donc le thread principal n'obtient jamais la section critique. La préemption de HX fonctionne (la variable `g_hCurThread`, 0x164204 dans l'invité, alterne à ≈ 50 fois/s dans la plupart des lancements : `BARE86_WATCH=164204`), mais pas toujours (1 lancement sur 6 : 3 changements en 8 s).
  - Un test maison (`thr.c` : thread + `EnterCriticalSection` + `Sleep(20)`, priorité +1) tourne correctement sous HX : le problème est propre au chemin MIDAS/waveOut. Même résultat avec le DKRNL32 officiel de HX 2.23 (pas une régression du fork).
  - Sans trace, 4 lancements sur 6 de 10 s se terminent seuls au bout de ≈ 9 s, sans message ni code d'erreur (écran noir en mode texte) ; avec `--trace-int` ils vont jusqu'à la limite. Non élucidé.
  - Avec `--sb pro2` (8 bits) : `dkrnl32: exception C0000005` dans `winmm.dll+2161` (lecture à `195000`, fin de page) : autre défaut de WINMM de HX (chemin 8 bits), sans rapport avec le blocage.
  - **Pistes** : (1) comprendre pourquoi `poll` ne termine pas (variables MIDAS : bloc courant `[4BB358]`, remplissage `[4BB368]`, taille `[4BB388]`=5520, taux `[4BB38C]`=44100, blocs `[4BB374]`=16, en file `[4BB36C]`) ; le débit réel est ≈ 91 Ko/s pour 44,1 kHz 16 bits stéréo attendu (176 Ko/s) ; (2) tracer `waveOutGetPosition`/drapeaux `WHDR_DONE` côté HX WINMM (`SrcEmu/WINMM/WAVEOUT.ASM`) ; (3) l'IRQ de la SB16 vs. la boucle du thread de mixage.
  - **Résolution (2026-12-04, 2e session)** : défaut de `SB16.DLL` de HX, pas de MIDAS. `SndFillDMABuffer` (appelée par chaque `waveOutWrite`) copiait toujours une demi-portion entière du tampon DMA (8 Ko à 44,1 kHz 16 bits stéréo) dès qu'il y avait de la place, même moins d'une portion : elle écrasait le son en cours et `g_dwDmaFree` (non signé) passait sous 0 (relevé dans l'invité, `SB16.DLL` chargée à 0x196000, variable à 0x19903C : 0x4000 au départ, 0xFB9BE230 à 6 s). Dès lors chaque bloc était copié aussitôt et marqué `WHDR_DONE` ; la boucle `poll` de MIDAS (qui mixe tant qu'un bloc est `DONE`, pas de `waveOutGetPosition`) ne s'arrêtait plus : soit blocage sur « loading » (section critique jamais rendue), soit musique et synchros (`[4BA37C]`) en accéléré : saut direct au générique de fin et sortie propre à ≈ 9 s (les « sorties seules à 9 s » plus haut). La SB16 de Bare86 est programmée correctement (41h 44100 Hz, B6h 16 bits stéréo auto-init, 4096 mots). **Correctif** : copie bornée à `g_dwDmaFree` (`Src/SB16/SNDBLAST.ASM`, fork HX commit `6ef4655`, README item 30, script `build-linux/build-sb16.sh`) ; release `v2.24-bare86.30` (SB16.DLL `cd091ddb…`, l'officiel `2c2ef6b0…` remplaçable ; `src/runtime.rs`). FUSED se joue en entier (4 min, musique tout du long). **Non-régression** : 27 démos Win32 fonctionnelles (`ok` ≥ 10 captures dans `scan-win32*`), passe avec son, ancien/nouveau `SB16.DLL` : aucune régression à l'œil ni au son ; kvasigen varie d'un lancement à l'autre avec les deux DLL (3+3 essais) ; **taste (dejavu) va plus loin** (texte puis logo au lieu de rester sur « demo »), cashcow se fige plus tard. Reste à part : `--sb pro2` plante dans `winmm.dll+2161` (chemin 8 bits de WINMM).
  - **Seconde non-régression (2026-12-04, soir)** : 226 démos Win32 qui importent waveOut/DSOUND/BASS/FMOD/MIDAS, 60 s, ancienne/nouvelle `SB16.DLL` (`CD PC Team/nonreg-sb16/`), puis les 8 écarts relancés deux fois de plus avec chaque DLL. **Trois gains stables**, vérifiés sur les planches : TRANSCEN (CD 50, s'arrêtait à 107 s, va jusqu'à la limite), yearn (CD 57, 3 → 12 captures, s'arrêtait à 36 s), demo_experimental (Ukonx, CD 59, s'arrêtait à 72 s). **Aucun recul stable** : obs_dp, ascii4ever et nsf_synergy-fix ont chacun un passage muet isolé avec l'une ou l'autre DLL ; taz_tac2-final sort en 1 s avec les deux (2 fois sur 3 avec l'ancienne : défaut préexistant). Piège : le quota de /tmp (11 Go) a fait échouer des extractions en silence (« no-exe », sortie à 0,1 s) ; balayages longs à écrire sur le Seagate.
- **Outillage ajouté** : `BARE86_DUMP=adresse:longueur,…` (hexadécimal, adresses linéaires) imprime de la mémoire invitée dans le rapport de `--limit` ; `BARE86_PROFILE_IP=1` (déjà là) et `BARE86_WATCH=lin` donnent le profil d'adresses et les changements de variable (ex. `g_hCurThread`). Chaîne de débogage HX hors du dépôt : `tools/hx-build/build-dkrnl32-debug.sh DIR` et une copie de `~/.local/share/bare86` passée par `XDG_DATA_HOME` ; WINMM de débogage = `build-linux/build-winmm.sh` du fork avec `-D_DEBUG`, le remplacement de `@trace` et `dbgstub.asm` (voir `dll-build-debug.sh`). Piège : les journaux de débogage ralentissent tant le chargement que le déroulement n'est plus comparable.

## Correctifs à faire plus tard
Liste déplacée le 2026-12-04 dans **`docs/A-FAIRE.md`** (racine du dépôt jusqu'au 2026-12-09), qui centralise tous les points ouverts et repoussés ; y ajouter les nouveaux cas.

## Revue des intros 64K (2026-12-10) — décision de l'utilisateur : priorité aux démos DOS
- **Outil** : `tools/intro-audit.py --pc "$PC" [--cds 21-83] [--scans scan-sceneorg-cd51,…]` : pour chaque intro (dossiers
  `64`/`intro`, hors 4K), part des captures noires et en mode texte ; tableau dans `CD PC Team/audit/intros-64k-*.tsv`.
  Attention : « texte » ne veut pas dire « écran de configuration » : beaucoup d'intros 64K de 1997 sont en mode texte
  (Evelu, Aztex, WIPE_N64, NN97). Les planches de revue (4 captures par intro) ont été regardées une à une.
- **CD 21-83 (173 intros DOS)** : toutes montrent leurs effets, sauf les défauts déjà connus (CLEANER, reflex, junky,
  korruptio, hunaja…) et **MELONI (CD 28 et 32) : réglée** : « Sound (y/n)? » ; le sondage de touches avait retenu
  Entrée (= non) parce que l'intro saute alors à un « THE END – USE A SOUNDCARD STUPID!! » animé qui comptait plus de
  scènes (288) que la vraie intro (29) ; profil `y`, résultat épinglé par la nouvelle règle `=` de `scope-cd.txt`
  (`cdscan` retient sinon le résultat le plus long). Publicité ACE BBS (`#pitrlz#`) : 3 doublons de plus notés `~`.
- **scene.org (CD 51, 61, 76)** : 103 intros DOS ; planches revues ; 22 faibles rebalayées (`scan-64k-sceneorg`), puis
  instruites (`scan-64k-sceneorg2`, `scan-64k-ijk`) :
  * **réglées** : ponies (5 menus GUS → 4 scènes, intro gag), all_supr (port GUS en décimal : 576 → 55 scènes),
    un_feels (lecteur ASS : port GUS figé à 220h → `--gus-base 220`, mode 16 bpp → 53), camp_log / cmp_lgs (40),
    ethik_by / ethik_v2 / h-ethik (vrai DOS/4GW → 54-55), ijk-eyes (Sound Blaster → 11), batchtro (`cmd` batchtro.bat) ;
    rc-fuck, refuck, u7art, winfall, scroller : correctes (intros gag) ;
  * **Camp Logrus : course au port 60h** : le menu lit la touche par INT 16h AH=00h (rendu dès l'appui), puis chaque
    image lit le port 60h et s'arrête sur tout code d'appui (< 64h) : le relâchement n'arrive que 40 ms plus tard
    (`KEY_HOLD`). Contournement par script : taper le choix AVANT le menu (frappe anticipée : `2{wait:900000}`), le port
    60h contient alors le relâchement. Même comportement probable sur une vraie machine : pas un défaut de Bare86.
    Le message « fuck you and your tv. » est la sortie normale de l'intro, pas un refus ;
  * **outil** : `survey.py` retirait `--no-gus` des options du profil (il n'enlevait que `--gus` de la commande) ; le
    profil intégré à Bare86 remettait la GUS (ijk-eyes) : `--no-gus` est maintenant transmis ;
  * **exclus** : jkf (intro 4K de 3 765 octets), the_lege et wr(evil) (contenu pornographique, comme les deux du CD 51) ;
    « pas d'exécutable » vérifiés : Amiga, Java, OS/2, Linux, image : légitimes ;
  * **restent** (lignes `!`) : dallas et kmonofnl (même petit extendeur LE, « Protected mode stub and extender v1.0 » :
    hôte DPMI requis, faute de page à 1 Mo dans le LFB en 640×480×32), mabinogi (calcul x87 sans fin), contrast
    (`AION.DAT` absent de l'archive).
- ad_anal (CD 51) : captures 320×50 = mode où chaque ligne est répétée 8 fois ; pas un défaut.

## Modes 24 bits contre 32 bits (2026-12-10) — `--truecolor 24|32`
- **Question de l'utilisateur** : l'image brouillée d'un_feels en 24 bpp révèle-t-elle un défaut de Bare86 ? **Non** : même image sous QEMU (VGA std, VBE de Bochs à vrai 24 bpp, FreeDOS ; image modifiée par mtools, touches déposées par un `STUFF.COM` INT 16h AH=05h, captures par `screendump` du moniteur). DOSBox Staging n'a pas pu servir : fenêtre blanche à la capture (Wayland).
- **Option `--truecolor 32`** (clé `truecolor = 32`) : les modes « 16 M couleurs » de VBE 1.2 (10Fh, 112h, 115h, 118h) annoncés en 32 bits, comme sur les cartes S3 et Matrox PCI ; 24 par défaut. Diagnostic `BARE86_VBELOG=1` (`[vbe-mode] …`), posé par `survey.py`, champ `vbe_modes` des résultats.
- **Découverte** (`scan-truecolor-decouverte`, 1 429 exécutables DOS retenus, 45 s chacun) : 311 passent par un mode VESA ; **36 choisissent 10Fh/112h** (liste dans `scan-truecolor-a24`).
- **A/B sur ces 36** (`scan-truecolor-a24` / `scan-truecolor-b32`, 120 s) : le 32 bits **corrige 1ST (CAC96B), exist (horizon00), trans (kuutti_b)** et un_feels ; il **casse** PALLO, JEST ×2, kanna (reste au menu), 3x3, icecream, Mind Control, fake24, Camp Logrus ×2, Overload, total_pl (démos 24 bits seulement) ; neutre pour le reste (certaines passent d'elles-mêmes en 10Eh/10Dh). **Décision : 24 bits par défaut**, `--truecolor 32` dans les profils des 4 démos gagnantes (`scan-truecolor-fix`). Une future émulation S3 Trio64 annoncerait donc ses modes 32 bits sous d'autres numéros, comme aujourd'hui.

## Extendeur Taboo : dallas et kmonofnl (2026-12-11)
- **dallas** (compusphere99) : l'intro cherche 640×480 en 32, puis 24, puis 16 bits, et projette le LFB par DPMI 0800h avec une taille **fixe de 1 Mo** (SI:DI = 0010:0000) : en 32 bits (1,2 Mo) faute de page au premier million, sous HDPMI comme sous CWSDPMI, donc aussi sur une vraie machine paginée. Nouvelle valeur **`--truecolor 24-only`** (carte sans aucun mode 32 bits, comme beaucoup de cartes de 1996-1998 : modes 32 bits retirés de la liste et refusés par 4F01h/4F02h) → 640×480×24 (900 Ko).
- Seconde faute ensuite : un pointeur nul lu dans la table des vecteurs (fin de liste chaînée lue en 18Ch, vecteur de l'INT 63h) valait F000:0630 dans Bare86. **Correctif Bare86 : vecteurs « utilisateur » 60h-66h nuls**, comme sur un vrai BIOS (test `user_vectors_are_null_and_24_only_hides_32_bit_modes`). L'intro tourne alors entière.
- **kmonofnl** (evoke99, « needs 320x240(x32) lfb ») : sous HDPMI (`--dpmi`), l'allocateur de l'intro (arrondi à 2 octets, parcours qui suppose des multiples de 4) se corrompt sur une demande de 1Eh octets (champ d'une structure locale, en +12h) ; sous QEMU + CWSDPMI comme sous Bare86 + CWSDPMI, pas de corruption : **profil avec `cwsdpmi.exe` copié à côté** (étape `prep`, `~/Dev/dos-progs/cwsdpmi/CWSDPMI.EXE`, celui de FreeDOS 1.3), que l'extendeur charge lui-même. Cause (2026-12-30) : défaut de l'intro. Son allocateur arrondit à 2 octets (194578h) mais son parcours masque les tailles par ~3 : après le bloc de 1Eh octets (en-tête lu dans ses données, 193143h), il lit l'en-tête suivant décalé de 2 ; le résultat dépend du contenu de la mémoire. Rien à corriger dans Bare86 ; pourquoi CWSDPMI y échappe n'a pas été vérifié.
- Référence QEMU : CWSDPMI ajouté au dossier DEMO de l'image FreeDOS ; la VGA std de QEMU n'a pas de 320×240×32 (« no videomode found »), mais le tas y passe.

## mabinogi : erreur x87 en mode PC (2026-12-11)
- **Symptôme** (scene.org CD 61, Fiasko 2000, Free Pascal + UPX, DJGPP) : titre « MaBiNoGi 64k » puis processeur figé sur un `fstp` (119201h sous HDPMI, 408201h sous CWSDPMI), mêmes registres à 5 s comme à 60 s, presque aucune sortie de VM. Le NFO demande « gus, cwsdpmi, pII ».
- **Cause** : un `fdiv` 0/0 lève une opération invalide démasquée (FCW 1372h, FSW B8A1h : ES en attente). L'hôte DPMI laisse CR0.NE à 0 : sur un PC, l'erreur passe par la broche FERR#, l'IRQ 13 (INT 75h : port F0h = IGNNE#, fin d'interruption, INT 02h) et le calcul reprend. Sous KVM, le processeur tourne toujours avec NE à 1 (bit fixe de VMX) et livre un #MF (vecteur 10h) à chaque instruction x87 ; le gestionnaire de DJGPP revient sans FNCLEX : boucle sans fin et sans sortie.
- **Correctif Bare86** : au battement (toutes les 2 ms au plus), si CR0.NE = 0 et FSW.ES = 1, IRQ 13 demandée (FERR#) ; l'écriture du port F0h efface les drapeaux d'exception (faute de broche IGNNE# sous KVM) ; INT 75h du BIOS comme celui de l'AT ; IRQ 13 ouverte au départ (IMR esclave DFh, comme après le POST d'un AT avec coprocesseur). Les #MF déjà livrés avant le battement restent (écart connu, sans effet ici). Test `x87_error_goes_through_ferr_and_irq13` (`asm/tests/ferr.S`, boucle sans fin sans le correctif).
- **Sous HDPMI** l'IRQ 13 est rendue au client comme exception 10h et l'intro s'arrête (« Exception 10 ») : d'où le « cwsdpmi required ». Profil : `cwsdpmi.exe` copié à côté (étape `prep`, comme kmonofnl) ; Bare86 ne charge plus HDPMI d'office pour un exécutable DJGPP quand CWSDPMI.EXE est dans son dossier, et `--no-dpmi` l'en empêche aussi (il était sans effet sur un exécutable DJGPP). Intro entière ensuite (« Celtic Spirits », scènes 3D, plasma, en niveaux de gris).
- **Non-régression** (`scan-nr-ferr`, 1 429 éléments) : 3 signalements dus au correctif, réglés : **f2k** (posun, même groupe, stub DJGPP qui charge CWSDPMI.EXE) s'arrêtait sur « Exception 10 » sous HDPMI → même profil (`cwsdpmi.exe` à côté) ; « INT 02h not handled » (odonto) → vecteur 02h sur un simple IRET, comme le BIOS d'un AT sans erreur de parité ; mabinogi relancée sous `--dpmi` par `survey.py`, dont le réessai prenait « cwsdpmi » de la note du profil (ligne `[profile]`) pour une demande d'hôte DPMI → lignes `[profile]` ignorées. Repasse des 4 : mabinogi avec son (GUS), f2k, odonto, bazar (son figé une fois sur cinq, intermittent sans rapport).

## Comparaison avec des vidéos sur vrai PC, une ou deux démos par année (2026-12-11)
- **Demande de l'utilisateur** : vérifier graphisme et surtout timing contre des captures sur vrai matériel. Source : chaîne
  YouTube « Overdoze of the Demoscene », listes par année (1992-94 … 1999) ; machines annoncées dans les descriptions :
  486 DX4-100 (HeartQuake), Pentium 120 (Stars), Pentium MMX 233 + Riva128 (inside, paper, jest), Pentium III 1000 +
  GeForce2 (dope, sunflower, hplus, tour, viagra, singularity), toutes avec une GUS PnP. Références et enregistrements :
  `dos-demos/videos/<nom>/{ref,ours,compare-bare86-<tag>}` sur le disque externe ; `tools/compare.py` (calage par l'image).
- **Graphisme** : conforme pour les 11 (mêmes scènes, couleurs, compositions). Cadence d'images : celle des machines
  (P3-1000 plus rapide que nos 200 MIPS ; jest et inside plus fluides chez nous qu'au P-MMX 233).
- **Timing (dérive du calage, avant correctif, `07f91cc`)** : heartquake +0,1 %, stars -0,1 %, dope -0,4 %, sunflower 0,
  viagra -0,1 %, tour -0,7 %, hplus ≈ 0, paper 0 ; **inside -10 %, singularity -6,4 %, jest -2,2 %**.
- **Méthode pour la musique** (piège rappelé par l'utilisateur : tempo et fréquence des échantillons sont deux choses) :
  calage par le flux spectral par bandes (tempo, ambigu d'une période de motif) et rapport de hauteur sur un passage
  calé (spectre en log-fréquence, résolution ≈ 2 cents) ; rendu nominal du module par `openmpt123` comme arbitre
  (Singularity : la vidéo colle au module à 0,1 % sur 4 min).
- **Cause (singularity, inside)** : lecteur MIDAS 1.1 synchronisé au balayage (PIT en mode 0 reprogrammé à chaque
  événement, IRQ 0 armée 0,5 ms avant la synchronisation verticale, sans relire le compteur) ; une IRQ servie en retard
  fait attendre une trame entière (blocages de ~14 ms, 4 par seconde, 6 % du temps ; même chose en Sound Blaster).
  Deux retards trouvés par traces (PIT, 3DAh, signaux, sorties de VM) :
  1. `idle_poll` (INT 16h AH=01h et voisins, scrutés à chaque image) dormait 1 ms fixe sans regarder la prochaine IRQ
     d'horloge ; borné maintenant comme `kbd_poll` (sans bridage : blocages 10,4/s → 0,2/s) ;
  2. bridage `--mips` par tranches de 1 ms : une ISR coupée par le sommeil de fin de tranche reprogramme le PIT jusqu'à
     1 ms trop tard ; **tranche de 125 µs** (4,3/s → 0,1/s ; 250 µs : 0,6/s), sorties de VM ×2 environ.
- **Après correctif** (`fix2`) : singularity -0,3 % (26 fenêtres calées sur 27), inside -0,6 %, jest -1,8 % (en Sound
  Blaster, voir ci-dessous).
- **jest** : son profil (passe son du 2026-12-07) la mettait en Sound Blaster seule, « muette en GUS » : le sondage
  tapait « 2 » (Sound Blaster) même sans SB. Avec « 1 » (GUS), comme la référence : hauteur -1,7 cents, tempo sans
  dérive sur 130 s. Profils CD 28 et CD 32 corrigés (`scan-jest-gus`). En Sound Blaster (SB Pro stéréo, constante 234,
  22 727 Hz), la musique est 63 cents plus grave et 1,8 % plus lente que la référence GUS : chemin différent de la
  démo, non comparable sans capture sur SB (A-FAIRE).
- **jest en Sound Blaster, suite** : module extrait par `JEST /s` (ProTracker 8 voies, 2 min 34) et rendu nominal ; hauteur
  rapportée au module : vidéo (GUS) -5 cents, Bare86 GUS -7, **Bare86 SB -69, QEMU SB16 -51** ; tempo de la vidéo et de
  notre GUS exact. Notre SB tire bien 22 720 trames/s du DMA. Le code de la démo (désassemblé) calcule la constante par
  `256 - (1 000 000 / débit) >> stéréo` ; la hauteur variant d'un émulateur à l'autre, le mixage dépend d'une mesure
  faite à l'exécution (compteur DMA, PIT, RTC). Laissé ouvert (A-FAIRE) : le profil joue en GUS. QEMU : « Runtime error
  200 » (unité CRT de Turbo Pascal) sous KVM, d'où TCG avec `-icount shift=3,sleep=on` ; son par `-audiodev wav`.
- **Non-régression** (`scan-nr-tranche` contre `scan-nr-vecteurs`, 1 429 exécutables, 45 s) : 6 écarts, aucun imputable.
  SPRINGFX, SD_COLF, nexxus : intermittents connus. wanda5 (« PMODE ERROR : UNEXPECTED INTERRUPT #D » au démarrage) :
  A/B sous charge, ancien binaire 4/48, nouveau 2/48 ; weasel (sortie vers 40 s) : ancien 2/3, nouveau 1/3 ; SMEGMA :
  son normal dans les 6 essais (faux « son figé »). Sorties de VM ×2,5 environ sur les démos bridées (weasel).

## Plantages intermittents : wanda5 et weasel (2026-12-11)
- **Préoccupation de l'utilisateur** : les plantages intermittents (wanda5, weasel, SD_COLF, Second Reality) trahissent
  presque toujours un défaut d'émulation lié au moment des IRQ.
- **wanda5** (FLAG98, extendeur « pmode » v2.274 de robymus) : « PMODE ERROR : UNEXPECTED INTERRUPT #D AT
  0030:000008A7 » au démarrage, ~1 fois sur 18 sous charge (11/192, ancien comme nouveau binaire ; `--no-interp` sans
  effet). Point d'arrêt matériel sur le relais du vecteur 0Dh (IDT à 6508h, sélecteur 30h de base 34B0h, relais à
  `08B3h + 4×n`) : #GP sur l'`iretd` du gestionnaire d'IRQ par défaut (`push eax / EOI / pop eax / iretd`), cadre
  dépilé EIP 0448 **CS 034Bh**. La routine de passage au mode protégé (offsets 40Dh–448h) fait `pushfd / pushad / cli /
  lidt / mov cr0 (PE, PG) / segments / popad / popfd / retfd` : **IF revient par `popfd` alors que CS garde encore le
  descripteur du mode réel** (034Bh), et seul le `retfd` le recharge. Une IRQ devenue pendante pendant la section `cli`
  est prise juste après `popfd` (pas d'ombre, contrairement à `sti`) et empile CS=034Bh. Sur un vrai PC, la section
  dure quelques centaines de ns ; ici CR0 et `lidt` passent par KVM et le vCPU peut y être préempté.
- **Correctif Bare86** : `Pc::cs_in_transition` (src/machine.rs) — en mode protégé, CS dont la base en cache diffère de
  celle de son descripteur dans la GDT = passage inachevé : l'IRQ attend (nouvel essai par une sonde du battement à
  20 µs), au plus 1 ms ; un CS resté ainsi au-delà (descripteur retouché sans rechargement) est mémorisé et n'est plus
  retardé. wanda5 : **0 échec sur 144** démarrages sous charge (contre 11/192). Généralisé ensuite : un segment de
  mode réel dont le bit 2 est levé se lit comme un sélecteur de **LDT** (LDTR nul) ; la première version l'ignorait,
  et un tel extendeur aurait encore planté selon son adresse de chargement (`Backend::descriptor_table`).
- **Tests automatisés (demande de l'utilisateur, 2026-12-11)** : `asm/tests/cstrans.S` provoque la course à coup sûr
  (IRQ 0 rendue pendante dans l'IRR pendant le `cli`, puis `popf` sous un CS périmé, en GDT puis en LDT) ; test
  `irq_during_protected_mode_entry_waits_for_cs_reload`. `asm/tests/irqlat.S` imite le lecteur MIDAS (PIT en mode 0
  réarmé à chaque IRQ, délai variable 1,26–2,98 ms pour n'avoir aucune phase commune avec les sommeils de l'hôte ;
  attente par INT 16h, par rotation sans sortie, par HLT) ; tests `irq0_latency_free_running` et
  `irq0_latency_throttled` : au plus 2 % des IRQ au-delà de 0,5 ms. Contre-épreuves : sans `cs_in_transition` → code 1 ;
  sans la LDT → code 11 ; anciens sommeils de 1 ms (`idle_poll`, tranche de bridage) → 111 et 114 IRQ sur 750 au-delà
  de 0,5 ms (aujourd'hui 0 à 2). Un délai fixe de 2 ms ne détectait rien (échéance en phase avec les sommeils).
- **Compteur de latence** : `Stats::irq0_latency` (histogramme entre l'échéance de l'IRQ 0, non masquée, et son
  acquittement), affiché dans les statistiques (`--limit`) : `n=… p50<… p99<… p999<… >=500us:…`. Singularity en
  jeu : n=4353, p50 < 20 µs, p99 < 200 µs, 3 au-delà de 0,5 ms. Le retard créé par un `cli` long du programme s'y
  ajoute : à lire comme un signal, pas comme une mesure pure de l'émulation.
- **weasel** (johnny_w, ASM98) : sortie vers 40 s, 1 à 2 fois sur 3 (« [PMODE/W]: Abort: 00 », division par zéro à
  EIP 00110364) : `0xC0000 / ([1A81D0h] − 960)`, où [1A81D0h] est un compteur de temps de la démo (1 519 à 50 s,
  écrit dans un gestionnaire d'interruption). Une image calculée pile quand il vaut 960 plante : **défaut de la démo**,
  d'autant plus probable que la cadence d'images est haute. Laissé tel quel.
- **SD_COLF** : triple faute toujours 2 fois sur 6, cause différente (A-FAIRE).

## Dossiers par CD des miroirs scene.org (2026-12-11)
- **Demande de l'utilisateur** : `scan-cd51`, `scan-cd61`, `scan-cd76` (CD entièrement scene.org) avec les intros corrigées. `cdscan.py` lit maintenant `pcteam_cdNN` **et** `sceneorg_cdNN` pour un même numéro : les CD 71, 73, 82 et 83 portent aussi un miroir scene.org, **jamais balayé** (≈ 430 éléments du périmètre, surtout Windows 2001-2002) ; leurs dossiers n'ont pas été recomposés.
- **Doublons corrigés** : un même exécutable sous deux identifiants (`élément` des balayages ordinaires, `élément__exe` des balayages à liste d'exécutables : non-régression, `truecolor`) donnait deux lignes ; une seule désormais, la meilleure (ou l'épinglée). Bilans des CD PC Team inchangés (27, 28, 34 vérifiés).
- **Bilan avant repasse** : CD 51 139 corrects sur 200, CD 61 130 sur 248, CD 76 57 sur 98 ; 219 éléments faibles (0 à 2 scènes, `no-exe`, `error`), dont mabinogi (1 scène, résultat d'avant FERR#). Repasse selon la méthode d'un CD (`--redo --full --limit 600 --every 2 --idle 60 --probe 25 --win32`) dans `scan-sceneorg-redo-20261211`, puis recomposition.
- **Après repasse (nuit du 2026-12-11)** : CD 51 148 corrects (+9), CD 61 143 (+13, dont **mabinogi 89 scènes**), CD 76 63 (+6) ; le reste est surtout Windows (chantier repoussé). **SD_COLF** repassé en entier : 39 scènes, 185 s, sans plantage (`scan-cd28-sdcolf`, retenu dans `scan-cd28`).
- **DOS des miroirs scene.org CD 71-83** (28 éléments trouvés par `tools/dx-audit.py`, jamais balayés) : `scan-sceneorg-dos-71-83`, **21 corrects** (frotz : 391 scènes, fin du script de touches). Faibles, à regarder : `71 fiasko01/in64/pikchsel` (1), `71 mekkasymposium01/demo/m3lka` (0), `71 proxy01/demo/janinamalila…` (1, INT 10h AH=FEh), `73 scene_strike01/in64/zaiebani-rayality` (0, 720 s), `73 syndeecate01/demo/module` (1, INT 10h AH=FEh), `82 assembly02/in64/return_by_karva` (1), `82 flag02/demo/frs!ampr` (4).

## Sept démos DOS des CD 71-83 (2026-12-12)
Les 7 faibles du balayage `scan-sceneorg-dos-71-83`, repassées avec leur profil dans `scan-sceneorg-fix-20261212` :
- **janinamalila** (Proxy 2001) : 83 scènes. **Exige VBE 3.0** : la routine d'initialisation compare la version du bloc VbeInfo à 0300h et, en dessous, copie « VBE 1.2 not available » dans `_VESA_error`, tampon jamais alloué (faute de page, `edi = 0`). Bare86 annonçait 2.0 → **nouvelle option `--vbe3`** : version 0300h, champs VBE 3.0 du bloc de mode (`LinBytesPerScanLine`, pages, masques linéaires, horloge maximale), 4F07h BL=02h/82h/03h/83h (début d'affichage programmé, ECX en octets ; immédiat), BL=04h (toujours « fait »), BL=05h/06h, 4F0Bh (horloge acceptée telle quelle). Pas d'interface protégée PMID ni de 4F02h bit 11 (le bloc CRTC est ignoré). La démo n'appelle que 4F00h/4F01h/4F02h (mode 111h LFB). Option non activée par défaut : à décider après une non-régression. Elle plante aussi **sans argument** (`main` lit `argv[1]` NULL ; options -32/-24/-8, 16 bits par défaut) ; profil `cmd ["uusmedia.exe", "-16"]`, Entrée pour la configuration MIDAS. Test : `vbe3_reports_version_and_scheduled_display_start` (`asm/tests/vbe3.S`).
- **module** (Syndeecate 2001, Allegro + MIDAS) : 113 scènes. Sous HDPMI, Allegro plante (faute de page) après la configuration ; avec `cwsdpmi.exe` à côté (prep), puis une **seconde touche** après le chargement (INT 21h AH=07h, écran vide).
- **m3lka** (Mekka 2001) : 450 scènes. `KUVAT/37.PCX` manque **dans l'archive** (faute de page DOS/4GW après l'échec d'ouverture) : prep copie `KUVAT/36.PCX` → `37.PCX` (survey : `copy` accepte maintenant un chemin relatif au dossier de travail, sans tenir compte de la casse) ; Entrée pour MIDAS.
- **zaiebani-rayality** (Scene Strike 2001) : 62 scènes. Sound Blaster 16 exigée (NFO) : `--no-gus`, puis « PRESS ANY KEY TO START INTRO ».
- **frs!ampr** (Flag 2002) : 112 scènes. Après les trois écrans MIDAS, choix du mode vidéo : `3` (16 bits).
- **pikchsel** (Fiasko 2001) : **conforme**. FILE_ID.DIZ : « pixel uprostred obrazovky s blbou hudbou » (un pixel au milieu de l'écran avec une musique idiote) ; un pixel rouge en (160,100), musique AdLib, une touche quitte.
- **return_by_karva** (Assembly 2002) : programme **Windows OpenGL** dans une enveloppe DOS compressée (d'où le classement DOS de `dx-audit`, qui ne la voit pas). `wglUseFontOutlinesA` absent de notre opengl32, puis `dkrnl32: exception 0` : chantier Windows.
- **Dossiers par CD** : `scan-cd71`, `scan-cd73`, `scan-cd82`, `scan-cd83` recomposés avec leur miroir scene.org (2026-12-12) : les démos ci-dessus y sont, captures et planches comprises ; bilans 18/133, 23/161, 18/142, 4/42 : le reste est le Windows jamais balayé (chantier Windows).
- INT 10h AH=FEh « not handled » (janinamalila, module) : appel TopView/DESQview de MIDAS pour détecter un multitâche ; ES:DI inchangés = pas de multitâche, réponse correcte. Sans effet.
- `make-profiles.py` : une commande imposée (`cmd`) qui nomme déjà le programme n'est plus doublée ; une préparation qui ne fait que copier `cwsdpmi.exe` est nommée ainsi (et non « SETUP, fichiers »). `data/profiles.txt` régénéré (1 571 → 1 614 lignes).

## Captures orphelines dans les dossiers par CD (2026-12-12)
Signalé par l'utilisateur sur `scan-cd51` : à côté de `shots/ÉLÉMENT/`, des dossiers `shots/ÉLÉMENT__exe/` d'une seule capture, en double. Cause : la première composition des CD 51, 61, 76 (avant la déduplication par exécutable) avait copié les captures des deux identifiants ; les compositions suivantes ne retiraient jamais ce qui ne correspondait plus à `results.jsonl`. Même reste, en moindre nombre, dans presque tous les CD : éléments sortis du périmètre (fastintros, invitations), renommés. **`cdscan.py`** : la composition écarte désormais les captures et planches sans résultat retenu, `--prune` le fait seul ; elles sont **déplacées** dans `CD PC Team/cdscan-orphelins/scan-cdNN/` (1 Go, 1 315 entrées sur 35 CD), pas supprimées. Vérifié : 0 orphelin, aucun résultat retenu sans ses captures.

### Après le correctif IOCTL 4400h : autres programmes DJGPP, archives au CRC faux (2026-12-12)
- **Recensement** : 266 résultats faibles (≤ 5 captures) dans les `scan-cdNN` ; 6 seulement ont un exécutable DJGPP
  (chaînes du chargeur go32 / CWSDPMI). Aucun autre menu caché derrière la sortie standard que `if` (CD 57) : les
  5 correctifs Fiasko 99 (CD 51 : `dream_hi_fix`, `dreamfix`, `fiaskfix`) ne contiennent que l'exécutable, sans les
  données (« MIDAS error: File does not exist ») ; défaut des archives.
- **kohtuu (CD 61, Assembly 2000) réglée** : son texte de démarrage s'affiche désormais (correctif IOCTL), mais la vraie
  cause était ailleurs. `data/podso2.it` a un CRC faux dans l'archive : `unzip` le sort en entier (8 310 391 octets) et
  rend le code 2 ; `survey.extract` passait alors au repli `unzip_cp1252` (zipfile), qui réécrivait le fichier et
  s'arrêtait à l'erreur de CRC : module tronqué à 7C0000h, MIDAS « Unexpected end of file » (erreur 29), module NULL,
  SIGSEGV en `[ebp+38h]`. Le repli ne touche plus un fichier déjà extrait et passe au membre suivant sur erreur.
  Profil : Entrée sur l'écran MIDAS ; 55 captures, 165 s jusqu'à la fin.
- **`unzip -t` sur les 3 010 .zip** : 11 en défaut. Code 9 (illisibles) : Risa, NN97 ×2 (connus), thd, PHOENKY,
  YOE-JOOK. CRC faux : kohtuu (réglée), n_airf (`hermes.dll`, mais la démo tourne : 59/79 captures), deux musiques
  `fastmusic` (hors périmètre), sources imbriquées de `f_-_by_painkillers` (sans effet).

### Repasse des résultats DOS faibles après les correctifs IOCTL et PIT (2026-12-13)
- 249 éléments à ≤ 5 captures dans les `scan-cdNN` (meilleur résultat de chaque élément), relancés 120 s :
  `CD PC Team/scan-repasse-faibles-20261213`. 161 Windows (non lancés), 39 déjà bons dans une autre passe, 45 sans
  changement, **4 gains** : ARKHAM (Volcanic 3, CD 23 : passe l'écran MIDAS, 4 → 126 captures), ONC (CD 29 et 33 :
  intro courte jusqu'aux crédits, 10 captures), radiohuu (CD 61 : 20 captures puis triple faute ; le composé garde
  l'ancien résultat `ok` à 1 capture, statut prioritaire). CD 23, 29, 33 recomposés.
- Sans changement, entre autres : kml_strb, breeze, romeo (CD 57-58), korruptio et hei lopeta (triple faute),
  CLEANER, correctifs Fiasko (archives sans données), et une vingtaine d'éléments du CD 61 (scene.org, pas encore
  instruit : 104 éléments « à instruire » dans `cdscan`, comme le CD 76).

## tiny (Volcanic 1998) sur GUS (2026-12-30)
- En mixage matériel, la démo le dit elle-même : « for GUS, select software mixing (XM too big!) » (les 1 Mo de la carte ne suffisent pas).
- En mixage logiciel : « Loading... » sans fin, le lecteur MIDAS 0.5 attend que le compteur DMA du canal 3 avance. DOSBox Staging reste au même endroit (75 s). Laissé ; la collection garde la capture en Sound Blaster 16.
- Menus : « n » sans Entrée à la question de test du mode, sinon l'Entrée valide la première carte.
## uraz (Gravity 1999) n'était pas figée sur GUS (2026-12-30)
- Le chargement est un long précalcul : première image vers 48 s à `--mips 200`, 21 s à 800, 12 s sans bridage, identique en GUS et en SB16. La démo se déroule ensuite en entier avec la GUS.
- Le profil `--no-gus` du CD 51 n'est donc pas nécessaire.

## Écran de réglage IMS (Indoor Music System) : deux Entrées rapprochées (2026-12-30)
- La première Entrée fait passer la barre de titre au vert (demande de confirmation qui expire) ; la seconde, sans attendre, lance. `--keys '{until:Indoor}{wait:1500}{enter}{wait:300}{enter}'`.
- `mplus` et `jinsung` (1998) récupérées avec le vrai DOS4GW.EXE et recapturées. `romferd` passe l'écran puis s'arrête après les informations VBE (exécution en mémoire vide), au même endroit que sous DOSBox.

## Archives abîmées à la source (2026-12-30)
- `7z t` sur les 1305 archives de la collection : 13 en erreur, toutes identiques à la copie de scene.org.
- Demozoo donne une seconde copie saine pour `bliss` (`ds_bliss.zip`), `k_strato` (miroir hornet) et `manual` (`rpl_mnl.zip`, dossier du groupe) : copies remplacées, `k_strato` et `manual` recapturées.
- À faire avant d'instruire un plantage : `7z t` sur l'archive.

## « Lonely » (Hype 98), PMODE/W et IMS (2026-12-30)
- Symptôme : bruit sans fin avec la GUS ; correct avec la Sound Blaster, avec `--dpmi`, et sous DOSBox (GUS seule, sans EMS).
- Durée de la séquence = (horloge IMS − départ) / 655. IMS part avec un accumulateur à −période et attend la première IRQ 0 ; le départ est lu avant, « négatif » d'une heure.
- IF=0 à ce moment : la démo simule INT 10h AX=4F00h par PMODE/W (int 31h 0300h) puis restaure par `popf` les drapeaux rendus, où IF est coupé (3246h → 3046h). DOSBox rend aussi IF=0 à un INT 10h ainsi empilé : ce qui rétablit IF chez lui n'est pas trouvé. L'INT 16h direct du menu ne change pas IF (réflexion PMODE/W).
- Essayé sans effet sur cette démo : IRQ 0 au front montant d'OUT0 à l'écriture d'un mot de commande (règle de la puce, présente dans DOSBox `timer.cpp`).
- **Réglé le 2026-12-31** (trace sous QEMU avec gdb) : la première instruction qui rétablit IF est le `sti` à l'entrée de l'INT 21h du DOS, comme sous un vrai DOS. Le stub F000:0210 fait de même (sauf 25h et 35h) ; la démo se déroule en entier avec la GUS, sans `--dpmi`. Elle commence par environ 15 s de bruit à l'écran avec la GUS, pas avec `--dpmi` ni sous QEMU : écart restant, non expliqué.

## `anataus2` (Abduction 1995) : réglée le 2026-12-31

- Gel après le tore : le gestionnaire de l'IRQ 0 est armé 0,3 ms avant le retour vertical et l'attend en scrutant 3DAh. Livré une fois après l'impulsion (vCPU occupé, mémoire vidéo émulée), il patientait une image (14,27 ms), plus que sa période (13,95 ms) : l'IRQ suivante était déjà en attente à l'`IRET`, et ainsi de suite. Le programme principal n'exécutait plus une instruction.
- Correctif (`vga::irq0_delivered`) : après une IRQ 0 échue au plus 1 ms avant l'impulsion et livrée après elle, la première lecture de 3DAh rend l'impulsion.
- Élargir l'impulsion (40 lignes) réglait aussi le gel, pas 20 lignes : écarté.
- QEMU déroule la démo en entier ; elle a servi de référence.

## `y_wake` (Assembly 1995) : pas un défaut de Bare86 (2026-12-31)

- L'écran gris à 48 s : la démo ouvre `rata4-2.raw`, absent de l'archive (seule copie connue) comme de l'exécutable, puis lit sur le descripteur 2 (le code d'erreur) comme sur un fichier : elle attend le clavier. Même écran gris sous QEMU.
- Des Entrées répétées la font continuer jusqu'au tunnel final ; la capture de la collection est faite ainsi. L'écran blanc final (boucle à compteur aberrant) n'est pas expliqué.

## `shotgun` (Abduction 1995) : réglée le 2026-12-31

- Même cause que `anataus2`, que le premier correctif ne couvrait pas : son gestionnaire d'IRQ 0 attend d'abord d'être hors du retour vertical, puis l'impulsion suivante. L'impulsion rendue à la première lecture était consommée par la première attente.
- L'impulsion est désormais rendue à la deuxième lecture de l'état après la livraison (`src/vga.rs`, `irq0_delivered`).
- Avant : un passage sur deux allait au bout. Après : 8 sur 8 jusqu’au bout (et 3 passages de 100 s sans gel) ; l’un d’eux a marqué des arrêts passagers de l'image (35-60 s, 65-85 s) avant de finir.

## 2027-01-01 : `qdfocfin`, plantage à la sortie (expliqué, non corrigé, retiré d'A-FAIRE)

La démo (PMODE/W 1.21) joue en entier, puis `InternalError`. Chaîne relevée avec `BARE86_RING_MEM` au moment du
plantage : `#GP(0)` en `0860:000205B3`, dans le `free` de la bibliothèque Watcom (pointeur de liste corrompu) ;
PMODE/W traite le vecteur `0Dh` comme l'IRQ 5 ; son `IRETD` (`0008:0D0A`) prend le code d'erreur pour l'adresse de
retour, d'où une nouvelle faute sans fin ; la pile (trames de 16 octets) descend sous le 1er Mo, dans la ROM.
Même registres avec `--mem 16`, `32` et 64 ; avec la Sound Blaster, la sortie échoue aussi (INT 06h en boucle).
Origine de la corruption non cherchée : défaut de la démo ou de notre environnement, non tranché. Elle ne touche
que la sortie.

## 2027-01-01 : `radiohuu` (Assembly 2000) et `feelgood`, retirés d'A-FAIRE

`radiohuu` (version de compétition, CD 61) : triple faute vers 75 s. Une boucle de conversion 16 → 32 bits
(`0015EDD4`, écriture en `0015EE1B`) écrit à partir d'une adresse nulle et recouvre l'IDT de l'extendeur (`1580h`) ;
la première IRQ 0 suivante donne la triple faute. Même résultat avec DOS/4GW 1.97 et DOS/32A, 64 et 128 Mo,
Sound Blaster, `--vbe1`, `--vbe3`, `--no-xms`, `--mips 0` et 100, et les réglages de son `DEMO.INI` (triple tampon,
LFB, 32 bits). Avec `--mem 16` elle refuse (« out of mem »), avec `--ems 0` boucle INT 06h. Tampon jamais alloué,
cause non cherchée : défaut probable de la démo (« quite unfinished » ; la version d'octobre 2000, CD 64, se déroule
jusqu'au bout). `feelgood` : joue en entier, instruction invalide à la sortie seulement ; non repris.

