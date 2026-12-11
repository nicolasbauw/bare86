#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Hauteur de la musique : rapport Bare86/référence sur un passage calé (BARE86 à T s, REF à T + DÉCALAGE s, DURÉE s,
8 par défaut). Spectre moyen en log-fréquence (100 Hz–5 kHz, ≈ 1,7 cent par pas), décalage qui maximise la corrélation.

Un écart de hauteur vient de la fréquence des échantillons (débit de mixage, de la carte), pas du tempo
(tools/music-drift.py).

  python3 tools/music-pitch.py REF BARE86 T DÉCALAGE [DURÉE]      (numpy, ffmpeg)
"""
import subprocess
import sys

import numpy as np

SR, N = 22050, 8192


def spectrum(f, start, dur):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-ss", str(start), "-t", str(dur), "-i", f, "-ac", "1", "-ar", str(SR), "-f", "s16le", "-"],
                         capture_output=True).stdout
    a = np.frombuffer(raw, np.int16).astype(np.float32)
    sp = np.mean([np.abs(np.fft.rfft(a[i:i + N] * np.hanning(N))) for i in range(0, len(a) - N, N // 2)], 0)
    lg = np.linspace(np.log2(100), np.log2(5000), 4000)
    return np.log1p(np.interp(2 ** lg, np.fft.rfftfreq(N, 1 / SR), sp)), lg[1] - lg[0]


def main():
    ref, ours, t, off = sys.argv[1], sys.argv[2], float(sys.argv[3]), float(sys.argv[4])
    d = float(sys.argv[5]) if len(sys.argv) > 5 else 8
    a, step = spectrum(ours, t, d)
    b, _ = spectrum(ref, t + off, d)
    a, b = a - a.mean(), b - b.mean()
    best = None
    for k in range(-60, 61):
        x, y = a[max(0, k):len(a) + min(0, k)], b[max(0, -k):len(b) + min(0, -k)]
        c = (x * y).sum() / np.sqrt((x * x).sum() * (y * y).sum())
        if best is None or c > best[0]:
            best = (c, k)
    r = 2 ** (-best[1] * step)
    print(f"t={t}s  hauteur Bare86/réf. = {r:.4f} ({1200 * np.log2(r):+.1f} cents)  corr {best[0]:.2f}")


if __name__ == "__main__":
    main()
