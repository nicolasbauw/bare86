# Étalonnage des « MIPS Bare86 » sur des machines réelles

Date : 2026-12-17. Objet : relier `--mips` (instructions par seconde, à coût égal) aux processeurs d'époque, pour la table
`ERA_MIPS` de `tools/make-profiles.py` (profils intégrés : 200 jusqu'en 1997, 300 en 1998, 450 en 1999, 600 en 2000, 700 en 2001,
800 en 2002). Aucun étalonnage en dessous de 1995 (décision du propriétaire). L'expérience x87 qui a précédé est dans
`docs/EXPERIENCE-BRIDAGE-X87.md`.

## Sources

**Références vidéo sur vrai matériel** : chaîne YouTube « Overdoze of the Demoscene ». Les descriptions donnent la machine
(Pentium 120, Pentium MMX 233, Pentium III 700, **Pentium III 1000B** + GeForce2 + GUS PnP, 486 DX4-100), choisie démo par
démo (la plus lente où elle tourne bien). Une démo de 1995 peut donc être filmée sur un Pentium III 1000B : la machine n'est
pas celle de l'époque de la démo.

**Mesure** : `bare86 --video` (70 i/s) contre la référence, `tools/compare.py` : « images distinctes par seconde » moyennées sur
les 120 premières secondes, pour plusieurs `--mips`. On cherche le `--mips` où nos images par seconde égalent celles de la
référence. Limites : les références sont des captures à 60 i/s d'une VGA à 70 Hz, plafonnées vers 0,63 à 0,82 de nos valeurs
à saturation ; seules les démos limitées par le processeur **sur la machine réelle** renseignent.

**Quake** (`QUAKE.EXE -nosound -nocdaudio +timedemo demo1`, 969 images, mode 13h) : 100 MIPS 38,9 i/s ; 200 : 77,1 ; 300 : 115,2 ;
450 : 172,7 ; 600 : 230,8 ; 800 : 307,7 ; pleine vitesse ≈ 1100 (0,385 i/s par MIPS). Valeurs publiées trouvées (maigres :
Pentium MMX 233 ≈ 42 i/s, soit ≈ 110 MIPS Bare86 ; Pentium III 1,4 GHz 268,8 i/s à 320×240, soit ≈ 700) : environ 0,5 instruction
par cycle sur ce code.

## Machines de capture de la playlist 1997 (relevé du 2026-12-18)

Relevé des descriptions des 14 vidéos de la playlist « 1997 » de la chaîne : la machine varie démo par démo, y compris dans une
même année.

| Machine de capture | Démos |
|---|---|
| Pentium III 1000B (mai 2000, GeForce2 GTS, GUS PnP) | Sunflower, Stash, Orange – The Secret Life of Mr. Black (Markku), Jizz, Square, Saint, Gamma |
| Pentium III 700 (oct. 1999, GeForce 256) | Pernek |
| Pentium MMX 233 (sept. 1997, Riva128) | 303, Spiceless (d'après le titre), Pager-11, Jest |
| Pentium 100 / 120 (1995) | Bomb (100), Robotnik (120) |

Conséquences : (1) les mesures de ce document sont bien rangées par machine (303 : MMX 233 ; Square, Sunflower : P3 1000B), aucune
confusion ; (2) Markku (Orange) est filmé sur un P3 1000B et n'est pas mesuré : son `--mips` (100) vient de la table par année, pas
d'une mesure, et une démo limitée par le processeur y est plus lente que sa vidéo ; (3) Square (≈ 300) est un P3 : elle ne peut pas
fixer la valeur d'un PC de 1997 ; l'année 1997 repose surtout sur le MMX 233 (303, paper, inside) et sur Quake. La machine de paper,
inside, 73 Million Seconds, Viagra et Pinokijo n'est pas vérifiée ici (autres playlists). **Question ouverte** : les profils doivent-ils
reproduire un PC de l'époque (choix actuel : MMX 233, 100 en 1997) ou la fluidité des vidéos de référence (P3 1000B : 300 et plus) ?

## Résultats

Mesures saines uniquement (3 enregistrements au plus en parallèle, `--stats` : latence d'IRQ 0 médiane < 100 µs, coût par instruction
interprétée < 100 ns ; voir l'erratum plus bas). Fluidité moyenne en images distinctes par seconde sur les 20 à 120 premières secondes.
La référence est une capture à 60 i/s d'une VGA à 70 Hz : à saturation (CPU largement suffisant) elle vaut 0,63 à 0,86 de nos valeurs,
selon la démo ; en dessous de ce rapport, la machine réelle est limitée par son processeur et l'on peut lire un équivalent en MIPS.

### Machines lentes (Pentium 120, Pentium MMX 233) : démos de 1995 à 1997

| Démo (machine) | 60 | 100 | 150 | 200 | 300 | référence | rapport réf./plateau |
|---|---:|---:|---:|---:|---:|---:|---:|
| paper (P-MMX 233) | 49,2 | 55,8 | 60,3 | 61,2 | 60,6 | 46,8 | 0,77 |
| inside (P-MMX 233) | 50,0 | 60,9 | 63,0 | 61,3 | 67,3 | 39,2 | 0,62 |
| 303 (P-MMX 233) | 63,8 | 64,7 | 65,1 | 65,1 | 65,4 | 34,8 | 0,53 |
| stars (P120) | 36,0 | 37,1 | 32,8 | 39,0 | 36,5 | 28,5 | 0,77 |

Nos valeurs saturent dès 60 à 100 MIPS. Avec des rapports référence/plateau de 0,53 à 0,77, **un Pentium MMX 233 ou un Pentium 120
ne vaut guère plus de 20 à 60 MIPS Bare86 sur ces démos** (paper ≈ 55 ; inside, 303 et stars en dessous de 60 : on ne peut pas descendre plus bas sans
refaire des mesures à 20, 30 et 40). 200 MIPS est donc nettement plus rapide qu'un P-MMX 233 pour ces démos. Quake (valeur publiée à
42 i/s pour un P-MMX 233) donne ≈ 110 : la fourchette est large (20 à 110).

### Pentium III 1000B (2000) : démos de 1997 à 2000 limitées par le processeur

| Démo | MIPS où nous égalons la référence |
|---|---|
| 73 Million Seconds (1998) | ≈ 290 (30,3 contre 29,1 à 300) |
| Square (1997) | ≈ 300 (46,1 contre 46,5) |
| Viagra (1999) | ≈ 550 (44,3 à 450, 54,6 à 700, référence 50) |
| Pinokijo (2000) | ≈ 600 (58,5 contre 58,8 ; 45,2 à 450 ; 67,2 à 800) |
| Sunflower (1997), Okiedokie (1999) | pas d'information : références plafonnées par la démo (≈ 30), saturées chez nous dès 200 |

Le Pentium III 1000B vaut donc **de 290 à 600** MIPS Bare86 selon la démo (médiane ≈ 450, soit ≈ 0,45 instruction par cycle).

### Cas à part

- **Pinokijo** : tourne normalement ; pilotée par `uclock()` et la position de la musique (MIDAS, canal 0 du PIT en mode 0 à 36 Hz), donc limitée
  par le processeur. Musique au bon tempo. (Ce que ce document disait d'un goulot de Bare86 était un artefact, voir l'erratum.)
- **Reve (Pulse, 1995, `pls_revf`)** : « processor shutdown » (triple faute) à 23 s à 200 MIPS, « unexpected VM exit: InternalError » à 600,
  coût élevé par instruction interprétée (≈ 150 ns). Non expliqué, pas dû à la charge ; à étudier.
- **Tour (Pulse, 1998)** : reste sur l'écran de configuration du son avec les touches du profil de balayage ; non mesurée.
- Moral Hard Candy : voir `EXPERIENCE-BRIDAGE-X87.md` (≈ 230 à 250 contre 45 i/s ; machine de la référence inconnue).

### Erratum et règle de méthode

Un premier lot de mesures (grille 2 : Pinokijo, Sunflower, Tour, Reve) avait été lancé avec trop de processus en parallèle : vCPU privé de
processeur (`interp_ns_per_instruction` à 196-644 au lieu de 33-40, latence d'IRQ 0 de 5 à 20 ms), d'où un faux « goulot » de Pinokijo
(8 à 20 i/s). Seule, Pinokijo atteint 70 i/s dès 800 MIPS avec un contenu calé sur la référence (score 0,97-1,00). La première grille
(6 tâches) a aussi été refaite. **Règle** : pas plus de 3 enregistrements `--video` en parallèle, et contrôler dans chaque log (`--stats`) la latence
d'IRQ 0 (médiane < 100 µs) et `interp_ns_per_instruction` (< 100) avant de se fier à une mesure de fluidité.

## Lecture et proposition (non appliquée)

Machines : Pentium 120 (1995) ≲ 40 ; Pentium MMX 233 (1996-97) ≈ 20 à 60 (110 selon Quake) ; Pentium III 1000B (2000) ≈ 290 à 600 (médiane 450).
En prenant « la machine haut de gamme de l'année » on obtiendrait à peu près : 1995 : 40 ; 1996 : 60 ; 1997 : 100 ; 1998 : 170 ; 1999 : 250 ;
2000 : 450 ; 2001 : 600 ; 2002 : 800. La table actuelle (200 jusqu'en 1997, 300, 450, 600, 700, 800) est trop haute d'un facteur 2 à 5 pour 1995-1997,
d'environ 1,8 pour 1998-1999, et dans la fourchette à partir de 2000. Elle est donc prudente du côté « trop rapide » : une démo calée sur le
processeur y défile plus vite que sur une vraie machine (l33tro_oikea, 2002, ridiculement trop rapide à 1300). Ces estimations restent bruitées
(rapport référence/plateau supposé, un petit nombre de démos par machine) ; la table basse (40 en 1995 à 800 en 2002) est appliquée aux profils depuis `da3da56` (`ERA_MIPS` de `tools/make-profiles.py`).
