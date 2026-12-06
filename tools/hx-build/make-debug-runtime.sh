#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Reconstruit, de façon reproductible et DURABLE (hors /tmp), le « runtime de débogage » de HX : la chaîne d'outils (JWasm, JWlink,
# HXDEV), les DLL tracées DDDRAW et DUSER32 (chaque appel et son code retour va dans hxstderr.log du dossier du programme), et un
# répertoire de données Bare86 de remplacement où ces DLL prennent la place des officielles (le reste est en liens symboliques).
#
# Usage :   tools/hx-build/make-debug-runtime.sh            (tout est dans $HX_BUILD, défaut ~/Dev/hx-build)
# Ensuite : XDG_DATA_HOME=$HX_BUILD/xdg-debug  bare86 … programme.exe     (l'installation ordinaire n'est pas touchée)
#           puis lire hxstderr.log à côté du programme.
# Prérequis : ~/Dev/HX (fork des sources de HX), gcc/make, curl, et pour DUSER32 : wrc d'Open Watcom (WATCOM=~/Dev/open-watcom-v2/rel).
# Piège : les DLL officielles ne sont jamais remplacées sur place ; Bare86 ne remplace pas une DLL dont l'empreinte lui est inconnue.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
export HX_BUILD=${HX_BUILD:-$HOME/Dev/hx-build}
export WATCOM=${WATCOM:-$HOME/Dev/open-watcom-v2/rel}
REAL=${BARE86_DATA:-$HOME/.local/share/bare86}
[ -d "$HOME/Dev/HX/SrcEmu" ] || { echo "~/Dev/HX (sources de HX) manquant" >&2; exit 1; }
[ -d "$REAL/HX/BIN" ] || { echo "HX n'est pas installé dans $REAL : lancer une fois un programme Windows avec Bare86" >&2; exit 1; }
mkdir -p "$HX_BUILD"
# 1. chaîne d'outils + HXDEV (build-simple.sh les amorce ; l'échec d'édition de liens de la DLL d'amorçage est sans importance)
if [ ! -x "$HX_BUILD/jwasm/build/GccUnixR/jwasm" ] || [ ! -d "$HX_BUILD/hxdev" ]; then
    bash "$HOME/Dev/HX/build-linux/build-simple.sh" ole32 "DKRNL32.lib" "$HX_BUILD" >/dev/null 2>&1 || true
fi
# 2. DLL tracées
bash "$HERE/dll-build-debug.sh" DDDRAW "$HX_BUILD/dddraw-debug" "-D_DEBUG" "DKRNL32.lib DGDI32.lib VESA32.lib" >/dev/null 2>&1
bash "$HERE/build-duser32-debug.sh" "$HX_BUILD" >/dev/null
# 3. données de remplacement
D=$HX_BUILD/xdg-debug/bare86
rm -rf "$HX_BUILD/xdg-debug"; mkdir -p "$D/HX/BIN"
ln -s "$REAL/DOS32A" "$D/DOS32A" 2>/dev/null || true
for f in "$REAL"/HX/*; do [ "$(basename "$f")" = BIN ] || ln -s "$f" "$D/HX/"; done
for f in "$REAL"/HX/BIN/*; do ln -s "$f" "$D/HX/BIN/"; done
rm "$D/HX/BIN/DDDRAW.DLL" "$D/HX/BIN/DUSER32.DLL"
cp "$HX_BUILD/dddraw-debug/out/DDDRAW.DLL" "$HX_BUILD/duser32/out/DUSER32.DLL" "$D/HX/BIN/"
echo "OK : XDG_DATA_HOME=$HX_BUILD/xdg-debug (DDDRAW et DUSER32 tracées)"
