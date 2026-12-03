#!/bin/sh
# Taux d'échec de la synchro d'affichage de coredump (MIDAS) : N démarrages de 12 s, minuterie lue à 5 s.
# Échec = période de l'IRQ 0 restée à 54,9 ms (18,2 Hz). Prérequis : docs/handoff/irq-debug.patch appliqué et compilé.
# Usage : docs/handoff/sync-rate.sh DOSSIER_COREDUMP [N] [options Bare86, ex. --fullscreen | --window]
dir=$1; n=${2:-12}; shift 2 2>/dev/null
bin=${BARE86:-target/release/bare86}
fail=0
for i in $(seq 1 "$n"); do
    r=$(BARE86_IRQ_DEBUG=1 timeout 12 "$bin" "$@" "$dir/COREDUMP.EXE" </dev/null 2>&1 | grep '^\[irq\]' | tail -1 | awk '{print $NF}')
    [ "$r" = "54.925401ms" ] && fail=$((fail + 1))
done
echo "échecs : $fail/$n ($*)"
