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

## Résultats

### Machines lentes (Pentium 120, Pentium MMX 233) : démos de 1995 à 1997

| Démo (machine) | 60 | 100 | 150 | 200 | référence |
|---|---:|---:|---:|---:|---:|
| paper (P-MMX 233) | 48,4 | 56,2 | 59,7 | 59,0 | 46,9 |
| inside (P-MMX 233) | 45,2 | 53,3 | 54,8 | 54,4 | 36,4 |
| stars (P120) | 33,6 | 38,0 | 36,3 | 37,7 | 28,4 |

Nos valeurs saturent dès 100 à 150 MIPS : ces démos sont limitées par l'affichage, pas par le processeur. La mesure ne donne
qu'une borne : un Pentium MMX 233 vaut **au moins ≈ 60 à 100** MIPS Bare86 et 200 ne pénalise pas ces démos. 303 (P-MMX 233) est non monotone et plante
par intermittence (exception DOS/32A, 3 essais sur 5).

### Pentium III 1000B (2000) : démos de 1997 à 1999 limitées par le processeur

| Démo | MIPS où nous égalons la référence |
|---|---|
| 73 Million Seconds (1998) | ≈ 290 (30,3 contre 29,1 à 300 ; 55,9 à 1000) |
| Square (1997) | ≈ 300 (46,1 contre 46,5 ; plateau 57) |
| Viagra (1999) | ≈ 550 (44,3 à 450, 54,6 à 700, référence 50) |
| Sunflower (1997) | ≥ 1000 (26,5 contre 28,9 à 1000) |
| Okiedokie (1999) | ≤ 200 : la référence (31,5) est plafonnée par la démo (nous : 37,7 à 200) |

Le Pentium III 1000B vaut donc **de 300 à plus de 1000** MIPS Bare86 selon la démo ; médiane autour de 500, soit ≈ 0,5
instruction par cycle (comme Quake). L'écart d'un facteur 3 entre démos est l'incertitude de tout étalonnage à instructions égales.

### Cas à part

- **Pinokijo (MovSD, 2000, DOS, VESA 1.2)** : **ERRATUM.** Les 8 à 20 i/s relevés venaient d'un lot de mesures (grille 2) lancé avec trop
  de processus en parallèle (vCPU privé de processeur : `interp_ns_per_instruction` à 196-644 au lieu de 33-40, latence d'IRQ 0 de 5 à
  20 ms). Lancée seule, la démo tourne à 70 i/s (référence 60, rafraîchissement 70 Hz contre 60 Hz) dès 800 MIPS, 60-67 à 600, 47-55 à 450, 31-36 à 300,
  avec un contenu calé sur la référence (score 0,97-1,00) et la musique au bon tempo. Pas de goulot propre à Bare86 : la démo
  pilote son animation par `uclock()` et la position de la musique (MIDAS, canal 0 du PIT en mode 0 à 36 Hz) ; elle est limitée par le processeur.
  **Les autres mesures de ce lot (Sunflower, Tour, Reve) sont à refaire** ; celles de la grille 1 (6 tâches en parallèle) aussi par prudence.
- **Reve (Pulse, 1995, `pls_revf`)** : « processor shutdown » (triple faute) à 23 s à 200 MIPS, « unexpected VM exit: InternalError » à 600
  (lot contaminé : à confirmer).
- **Tour (Pulse, 1998)** : reste sur l'écran de configuration du son avec les touches du profil de balayage ; non mesurée.
- Moral Hard Candy : voir `EXPERIENCE-BRIDAGE-X87.md` (≈ 230 à 250 contre 45 i/s ; machine de la référence inconnue).

**Règle de méthode** : pas plus de 3 enregistrements `--video` en parallèle, et vérifier dans chaque log (`--stats`) la latence d'IRQ 0
(médiane < 100 µs) et `interp_ns_per_instruction` (< 100) avant de se fier à une mesure de fluidité.

## Lecture et proposition (non appliquée)

Si un Pentium III 1000B (2000) vaut ≈ 500 et que les MIPS Bare86 suivent la fréquence (≈ 0,5 par MHz), une table « machine haut de gamme
de l'année » donnerait environ : 1995 : 60 ; 1996 : 85 ; 1997 : 115 à 150 ; 1998 : 175 ; 1999 : 250 ; 2000 : 400 à 500 ; 2001 : 700 ; 2002 : 800 à 1000.
La table actuelle (200, 300, 450, 600, 700, 800) est plus haute d'environ 40 % pour 1997 à 1999 et dans la fourchette pour 2000 à 2002.
Elle est donc prudente du côté « trop rapide » : une démo calée sur le processeur y défile plus vite que sur une vraie machine (cas de
l33tro_oikea, 2002, jugée ridiculement trop rapide à 1300). Les valeurs plus basses ne reposent toutefois que sur des mesures bruitées.
