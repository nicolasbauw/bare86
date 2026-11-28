#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Compile l'opengl32.dll de Bare86 (DLL PE i386 pour les programmes Win32
# sous HX, sans bibliothèque C) avec clang et lld. gen.py produit d'abord
# gl_gen.c, opengl32.def et src/opengl/api.rs. La DLL compilée est
# versionnée : cette étape ne sert qu'à qui modifie les sources.
set -e
cd "$(dirname "$0")"
python3 -I gen.py
CFLAGS="-O2 -ffreestanding -fno-builtin -nostdlib -mno-sse -fno-stack-protector -Wall -Wextra -Wno-unused-parameter"
# USER32 : taille de la fenêtre d'un DC (le FBO de l'hôte a la taille de la zone cliente de la fenêtre).
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
cat > "$TMP/user32.def" <<'D'
LIBRARY user32
EXPORTS
    WindowFromDC@4
    GetClientRect@8
D
llvm-dlltool -m i386 -k -d "$TMP/user32.def" -l "$TMP/user32.lib"
# KERNEL32 : tas des tampons de sommets (GL_ARB_vertex_buffer_object émulé dans la DLL).
cat > "$TMP/kernel32.def" <<'D'
LIBRARY kernel32
EXPORTS
    GetProcessHeap@0
    HeapAlloc@12
    HeapReAlloc@16
    HeapFree@12
D
llvm-dlltool -m i386 -k -d "$TMP/kernel32.def" -l "$TMP/kernel32.lib"

clang --target=i686-pc-windows-msvc $CFLAGS \
    -fuse-ld=lld -shared -Wl,/entry:_DllMainCRTStartup@12 -Wl,/noimplib -Wl,/def:opengl32.def \
    -o opengl32.dll opengl32.c "$TMP/user32.lib" "$TMP/kernel32.lib"
