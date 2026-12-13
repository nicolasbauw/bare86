#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Copie docs/wiki/*.md dans un clone du wiki GitHub (le wiki est un dépôt à part : <dépôt>.wiki.git).
# Usage : tools/publish-wiki.sh DOSSIER_DU_CLONE_DU_WIKI
# Ne commite ni ne pousse rien : regarder `git status` dans le clone, puis commiter et pousser à la main.
set -eu
[ $# -eq 1 ] && [ -d "$1/.git" ] || { echo "usage: $0 CLONE_DU_WIKI   (git clone https://github.com/nicolasbauw/bare86.wiki.git)" >&2; exit 2; }
cp "$(dirname "$0")"/../docs/wiki/*.md "$1"/
echo "copié dans $1 : git -C $1 status"
