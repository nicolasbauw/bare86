#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Tempo de la musique : calage de BARE86 (wav ou vidéo) sur REF par le flux spectral (24 bandes, 50 trames/s),
fenêtres de 10 s toutes les 10 s, recherche à ±25 s autour de DÉCALAGE (réf. = Bare86 + décalage, en s).

Un décalage qui dérive = tempo différent. Ambigu d'une période de motif (un module répète ses motifs) : partir du
calage par l'image (tools/compare.py) et ne garder que les fenêtres de bon score. La hauteur se mesure à part
(tools/music-pitch.py) : tempo et fréquence des échantillons sont deux choses.

  python3 tools/music-drift.py REF BARE86 [DÉCALAGE]      (numpy, ffmpeg)
"""
import subprocess
import sys

import numpy as np

SR, HOP, N, R = 8000, 160, 1024, 50  # 50 trames/s


def feat(f):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", f, "-ac", "1", "-ar", str(SR), "-f", "s16le", "-"], capture_output=True).stdout
    a = np.frombuffer(raw, np.int16).astype(np.float32)
    n = (len(a) - N) // HOP
    idx = np.arange(N)[None, :] + HOP * np.arange(n)[:, None]
    sp = np.abs(np.fft.rfft(a[idx] * np.hanning(N), axis=1))
    edges = np.geomspace(4, N // 2, 25).astype(int)
    b = np.log1p(np.stack([sp[:, edges[i]:edges[i + 1]].sum(1) for i in range(24)], 1))
    fl = np.maximum(np.diff(b, axis=0, prepend=b[:1]), 0)
    return (fl - fl.mean(0)) / (fl.std(0) + 1e-6)


def main():
    ref, ours = feat(sys.argv[1]), feat(sys.argv[2])
    guess = float(sys.argv[3]) if len(sys.argv) > 3 else 0
    span, w = 25 * R, 10 * R
    for t in range(5 * R, len(ours) - w, 10 * R):
        win = ours[t:t + w]
        c0 = t + int(guess * R)
        best = (-9.0, 0)
        for lag in range(max(0, c0 - span), min(len(ref) - w, c0 + span)):
            s = (ref[lag:lag + w] * win).mean()
            if s > best[0]:
                best = (s, lag)
        print(f"{t / R:6.0f}s  décalage {(best[1] - t) / R:+7.2f}  score {best[0]:.2f}")


if __name__ == "__main__":
    main()
