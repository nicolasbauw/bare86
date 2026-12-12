# Release 1.0.0 — en attente de l'essai sur Intel (2026-12-12)

La 1.0.0 est **prête mais en pause** : l'essai sur le portable Intel (Core i7 de 2017) est repoussé, le PC n'étant pas
accessible pendant les travaux. Rien n'est publié : pas d'étiquette, pas de release GitHub, rien sur crates.io.

## Ce qui est prêt (poussé sur master)

| Élément | État |
|---|---|
| Binaire GitHub | CI de release verte (`release.yml`, lancement manuel, run 48937806362). Binaire vérifié ici : dépend seulement de glibc, libstdc++, libslirp et GLib. |
| Lot de jeux | `games/install-games.py` : Doom, Quake, GLQuake, démo de Quake II, installés en 6 s, prêts pour `bare86 --launcher`. Avec le binaire de la CI, les quatre démarrent et tournent en démo. |
| Image FreeDOS 1.4 | Avec Open Watcom et NASM, reconstruite avec le Bare86 actuel. Les deux exemples se compilent et s'exécutent en suivant le guide à la lettre. |
| Mode opératoire | `docs/GETTING-STARTED.md` (Bare86, lot de jeux, image FreeDOS, échanges de fichiers avec mtools ou une image de CD). |
| Notes de version | `docs/RELEASE-NOTES-1.0.0.md`, reprises par la CI dans la release. |
| crates.io | L'essai de publication à blanc passe (`data/profiles.txt` ajouté au paquet). La version est encore 0.1.0. |

- **Lot de jeux.**
  - Doom, Quake et la démo de Quake II sont redistribuables intacts : leurs archives d'origine sont dans le lot. La CI les télécharge et les vérifie avec `install-games.py --fetch-pack`.
  - GLQuake est téléchargé chez l'utilisateur, depuis la copie de la Wayback Machine.
  - Le script vérifie chaque archive par SHA-256, puis les fichiers installés par les MD5 officiels.
- **Carmageddon : abandonné.** La démo porte « All rights reserved », sans clause de diffusion, et il n'y a pas de source stable. ([TCRF](https://tcrf.net/Proto:Carmageddon_(DOS,_Windows,_Mac_OS_Classic)), [GamePressure](https://www.gamepressure.com/download/carmageddon-demo/zf1415d))
- **Fichiers FreeDOS de la release**, dans `~/Dev/dos-progs/freedos/release-1.0.0/` (hors dépôt, durables) :
  - `fd14-bare86.img.xz` (57 Mo) et son `.sha256` ;
  - `fd14-bare86-NOTICE.txt` ;
  - `freedos-1.4-sources.tar` (54 Mo, les 69 paquets, GPL) et son `.sha256`.

  La CI ne les produit pas : ils seront joints à la main au brouillon de release (`gh release upload`).
- **Ajouts en route :**
  - `--install-runtime` (télécharge HX à l'avance) ;
  - `--vbe3` mentionné dans le README ;
  - renvoi vers le guide dans « Quick start ».

## Réserves

- **Blocage intermittent de la suite de tests.**
  - Revu le 2026-12-12 : fil `tests::keyboard…` en sommeil, programme invité qui ne sort pas.
  - Non reproduit en 1 360 lancements isolés.
  - Les deux tests de clavier ont maintenant une limite de 30 s : s'il revient, il échouera avec l'état de la machine au lieu de figer (`docs/A-FAIRE.md`, « Test bloqué »).
- **Tests sautés par la CI de release** (runners GitHub : Intel, KVM imbriqué, machines partagées) :
  - `interpreter_matches_cpu` : VMX refuse certains états de départ (FailEntry 0x80000021) et quelques drapeaux de `scas` diffèrent ;
  - `polled_vsync_pulse_is_not_skipped` : il date un front de synchronisation verticale à 40 µs près, et les sommeils de l'hôte y débordent. Il passe sur une vraie machine.
- **Bare86 n'a jamais tourné sur un vrai processeur Intel** : d'où l'essai ci-dessous.

## À tester sur le portable Intel

1. **Préparer**
   - `ls -l /dev/kvm` : le compte doit être dans le groupe `kvm` (`sudo usermod -aG kvm $USER`, puis se reconnecter).
   - `sudo sysctl kernel.perf_event_paranoid=1`, pour le bridage `--mips` dont beaucoup de démos ont besoin.
   - libslirp installée ; glibc 2.35 ou plus récente.
2. **Récupérer le binaire et le lot de jeux de la CI**
   - Page Actions du dépôt, run « release » du 2026-12-12, artefact `bare86-linux-x86_64`.
   - Les artefacts expirent au bout de 90 jours (vers le 2027-03-12). Passé ce délai, relancer la CI à la main : `gh workflow run release.yml --ref master`.
   - On peut aussi recompiler sur place (`cargo build --release`).
3. **Suite de tests complète, sans rien sauter** (le plus instructif sur Intel) : `cargo test --release`.
   - Noter en particulier `interpreter_matches_cpu` et `polled_vsync_pulse_is_not_skipped`.
4. **Jeux**
   - `python3 install-games.py`, puis `bare86 --launcher ~/bare86-games`.
   - Jouer un peu aux quatre :
     - Doom et Quake : DOS, traducteur dynamique pour Doom ;
     - GLQuake : Glide sur la carte graphique de l'hôte ;
     - Quake II : OpenGL, sous HX.
5. **Image FreeDOS**, en suivant `docs/GETTING-STARTED.md` (section 3) :
   - démarrer l'image ;
   - `WCL -bt=dos HELLO.C` et `NASM` dans `C:\EXAMPLES` ;
   - une copie avec mtools.
6. **Démos**
   - Second Reality ;
   - une ou deux démos au choix ;
   - une démo bridée, par exemple `--mips 200`.

À relever : ce qui plante ou s'affiche mal, avec le message d'erreur s'il y en a un (et `dmesg | tail` en cas d'erreur KVM).

## Ensuite (chaque étape avec l'accord explicite de l'utilisateur)

1. Corriger ce que l'essai Intel aura révélé, puis refaire la non-régression si l'émulation est touchée.
2. Passer la version à 1.0.0 dans `Cargo.toml`. Si la publication tarde, mettre à jour les chiffres des notes de version (nombre de profils…).
3. Poser l'étiquette `v1.0.0` : la CI crée une release en brouillon avec le binaire, le lot de jeux et les notes.
4. Joindre au brouillon les fichiers FreeDOS de `~/Dev/dos-progs/freedos/release-1.0.0/`.
   - Si l'image a plus de quelques mois, la reconstruire d'abord : `tools/make-freedos-img.py --out DOSSIER --sources`.
5. Publier la release.
6. `cargo publish` : définitif, une version publiée sur crates.io ne se retire pas.
