#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Builds the examples (*.c) with Open Watcom v2: 32-bit DOS programs
# (protected mode, DOS/4GW extender; Bare86 serves DOS/32A in its place).
# WATCOM: root of the release (default ~/Dev/open-watcom-v2/rel).
# Usage: ./build.sh [file.c ...]   (all examples by default)
set -e
WATCOM=${WATCOM:-$HOME/Dev/open-watcom-v2/rel}
export WATCOM INCLUDE="$WATCOM/h" PATH="$WATCOM/binl64:$PATH"
cd "$(dirname "$0")"
for src in ${@:-*.c}; do
    wcl386 -q -bt=dos -l=dos4g -fe="${src%.c}.exe" "$src"
done
rm -f ./*.o
