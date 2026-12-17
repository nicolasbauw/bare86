# Expérience : bridage pondéré des instructions x87 (abandonnée)

Date : 2026-12-17. Branche `bridage-pondere` (commits 946d6a5, 9379ecf, d6667dd), **non fusionnée** : conservée pour mémoire, le code n'est pas dans `master`.

## Idée

`--mips N` compte toutes les instructions à coût égal. Sur du rendu 3D, « 200 MIPS Bare86 » va plus vite qu'un Pentium 200 : un `FMUL` ou un `FDIV` coûte plusieurs cycles là où une instruction entière en coûte un. L'expérience pondérait les instructions x87 (opt-in, jamais par défaut) pour rapprocher la vitesse d'un processeur d'époque. Un coût de la RAM vidéo était envisagé ensuite ; il n'a pas été entrepris.

## Réalisation

- **`--x87-cost N`** (avec `--mips`, AMD seulement) : second compteur matériel `perf_event_open`, événement brut Zen `ex_ret_mmx_fp_instr.x87` (0xCB, masque 1), invité seulement (`exclude_host`). Chaque instruction x87 compte pour N instructions dans l'échéance du bridage (`executed = instructions + (N − 1) × x87`). `N = 1` : comptage seul.
- **`--stats`** : `throttled_instr` et `x87_instr`. `survey.py` en tirait la part de x87 de chaque démo.
- **Limites connues** : les x87 exécutées par l'interpréteur ou le JIT sont créditées à 1 ; Intel non géré (pas d'événement équivalent propre) ; les accès VRAM natifs sont invisibles (aucun compteur), donc pas de coût VRAM sans journal de pages sales de KVM, qui ne verrait que les écritures.
- **Vérification** : boucle `fld1 / fadd / fstp` de 10 M tours à `--mips 50` : 1,05 s sans pondération, 2,23 s à N = 3, 3,43 s à N = 5 (durées prévues par le calcul : 5, 11 et 17 instructions pesées par tour). Le compteur donnait 30 M x87 sur 50 M d'instructions.

## Mesures

### Échantillon 1 : une démo par CD (CD 21 à 83, `survey.py`, 40 s, 200 MIPS)

51 démos tirées au hasard (11 CD sans résultat exploitable : 25, 31, 41, 43, 44, 45, 47, 68, 72, 80, 81). 24 sont des programmes Win32 (non lancés), 27 DOS dont 26 jusqu'au bout. Part d'instructions x87 :

| Démo | x87 |
|---|---:|
| bbx-2ndc (CD 73) | 22,8 % |
| tdc-rage (CD 34) | 21,0 % |
| l33tro_oikea (CD 82) | 18,0 % |
| tg98 / ewox_dem (CD 36) | 11,1 % |
| wamma hunaja (CD 66) | 7,4 % |
| str0mike (CD 38) | 5,4 % |
| bevegels (CD 54) | 4,4 % |
| TMDC2INV (CD 32) | 2,9 % |
| dragon (CD 33), pulpina (CD 23), misg (CD 27), tour (CD 39) | 0,9 à 1,6 % |
| 14 autres démos DOS | ≈ 0 % |

Avec N = 3, aucun plantage, couverture inchangée ; les démos riches en x87 sont en retard de quelques scènes aux mêmes instants (planches avant/après).

### Démos du dossier `scene/` (50 s, 200 MIPS)

Plus de 10 % : 303 (25,2 %), moralhardcandy (24,3 %), the-fulcrum (18,0 %), deesbab (14,2 %), little-big-demo-2 (14,1 %). Entre 5 et 10 % : viagra (9,0 % sur 190 s : 4,2 %), jizz (6,1 %), stash (5,5 %). Les autres sont sous 3 %. (Quelques démos restent sur un écran de configuration : leur part n'est pas significative.)

### Comparaison à des références vidéo (`tools/compare.py`)

Sept démos, enregistrées en entier sans pondération puis à N = 3 (`--video`), comparées à une vidéo de référence (YouTube, matériel inconnu sauf 303 : Pentium MMX).

**Vitesse de la démo (dérive du calage)** : inchangée à N = 3 (par exemple viagra : −3,75 → −4,25 s sur 180 s sans pondération, −4,00 → −4,50 s avec ; the-fulcrum : constant à ±0,3 s ; 303, deesbab : constant). Les démos sont réglées sur l'horloge : le bridage n'en change pas le rythme.

**Fluidité** (images distinctes par seconde, moyenne sur la durée, fenêtres de 5 s ; sans pondération → N = 3, puis référence) :

| Démo | x87 | Sans | N = 3 | Référence | Effet de N = 3 |
|---|---:|---:|---:|---:|---|
| little-big-demo-2 | 14 % | 59,1 | 56,3 | 45,6 | vers la référence |
| 303 | 25 % | 60,1 | 58,4 | 32,2 | vers la référence |
| stash | 9 % | 51,2 | 46,9 | 27,0 | vers la référence |
| deesbab | 14 % | 66,6 | 66,6 | 51,0 | nul |
| viagra | 4 % | 24,8 | 22,5 | 49,6 | s'en éloigne |
| the-fulcrum | 18 % | 31,2 | 26,2 | 39,3 | s'en éloigne |
| moralhardcandy | 24 % | 24,3 | 16,2 | 41,9 | s'en éloigne |

(Les enregistrements, rapports et planches sont dans `…/dos-demos/videos/x87/<démo>/{base,cost3}.mkv` et `cmp-*`, références dans `…/videos/<démo>/ref/`.)

## Conclusion

- La pondération x87 fait ce qu'on lui demande (ralentit les démos riches en x87, aux proportions prévues) mais **ne rapproche pas Bare86 d'un vrai PC de façon fiable** : elle aide pour 3 démos (déjà plus rapides que la référence), n'a pas d'effet sur 1, et aggrave 3 démos qui sont déjà plus lentes que la référence.
- L'écart de fluidité avec la référence a donc **une autre cause** que le coût du x87, au moins pour viagra, the-fulcrum et moralhardcandy (24 contre 42 i/s pour la dernière, avec 24 % de x87).
- Aucun N par défaut ne peut être recommandé. **Décision du propriétaire : abandon** ; `--mips` reste un compteur d'instructions à coût égal.
- Les mesures de fluidité sont bruitées (vidéos compressées et plafonnées à 30 ou 60 i/s, PC inconnus) : elles donnent un sens, pas un coefficient.

## Pièges rencontrés

- `--video` sans `--keys "{wait:600000}"` s'arrête aussitôt sur « end of input » (viagra).
- Les options de `bare86` passées dans une variable zsh doivent être découpées (`${=var}`).
- Les démos qui s'arrêtent sur un écran de configuration donnent une part de x87 sans signification.

## Suite : pourquoi moralhardcandy est plus lent que sa référence ?

Mesure du 2026-12-17 (démo `CANDYD.EXE`, fenêtres de 5 s entre 35 et 115 s, images distinctes par seconde ; référence : 45 i/s) :

| `--mips` | 200 | 250 | 300 | 400 | pleine vitesse |
|---|---:|---:|---:|---:|---:|
| Bare86 | 28,8 | 57,6 | 65,3 | 68,9 | 65,9 |

Sans bridage, Bare86 atteint la cadence de la VGA (≈ 70 i/s) : **aucune lenteur propre à Bare86**. La démo est limitée par le processeur, et sa cadence monte par paliers (rythme calé sur le retour vertical : 70, 35, 23… i/s). La référence (45 i/s) correspond à un processeur d'environ 220 « MIPS Bare86 », donc plus rapide que le Pentium 200 visé par `--mips 200`, ou meilleur par instruction (cache, appariement) ; le x87 n'y est pour rien. Les écarts « plus lent que la référence » de viagra et the-fulcrum s'expliquent probablement de même : ce sont des différences de machine, pas un défaut à corriger. Vérifié seulement pour moralhardcandy.
