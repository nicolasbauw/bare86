#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Extrait les 256 glyphes CP437 d'une police 8×N, un octet par ligne, bit 7 = point de gauche : de Terminus (BDF,
OFL 1.1) en 8×16 et 8×14, ou d'unscii-8 (.hex de http://viznut.fi/unscii/, domaine public) en
8×8.
Usage : tools/terminus_cp437.py chemin/ter-u16n.bdf > fonts/terminus-cp437-8x16.bin
        tools/terminus_cp437.py chemin/ter-u14n.bdf > fonts/terminus-cp437-8x14.bin
        tools/terminus_cp437.py chemin/unscii-8.hex > fonts/unscii-cp437-8x8.bin"""
import sys

LOW = "☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼"
HIGH = ("ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐"
        "└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ")

def cp437(b):
    if b == 0: return " "
    if b < 0x20: return LOW[b - 1]
    if b < 0x7F: return chr(b)
    if b == 0x7F: return "⌂"
    return HIGH[b - 0x80]

glyphs, enc, rows = {}, None, None
lines = open(sys.argv[1], encoding="ascii")
if sys.argv[1].endswith(".hex"):
    for line in lines:
        code, bits = line.strip().split(":")
        if len(bits) == 16: glyphs[int(code, 16)] = bytes.fromhex(bits)
    lines = []
for line in lines:
    w = line.split()
    if not w: continue
    if w[0] == "ENCODING": enc = int(w[1])
    elif w[0] == "BBX": assert w[1:] in (["8", "16", "0", "-4"], ["8", "14", "0", "-2"]), line
    elif w[0] == "BITMAP": rows = []
    elif w[0] == "ENDCHAR": glyphs[enc] = bytes(rows); rows = None
    elif rows is not None: rows.append(int(w[0], 16))

if sys.argv[1].endswith(".hex"):
    # Les quatre signes CP437 absents d'unscii-8 : ⌐ est ¬ en miroir, ∙ est ·, ☼ et ⌂ sont dessinés ici.
    glyphs.setdefault(ord("⌐"), bytes(int(f"{r:08b}"[::-1], 2) for r in glyphs[ord("¬")]))
    glyphs.setdefault(ord("∙"), glyphs[ord("·")])
    glyphs.setdefault(ord("☼"), bytes.fromhex("925438ee38549200"))
    glyphs.setdefault(ord("⌂"), bytes.fromhex("0010286cc6c6fe00"))

out, missing = bytearray(), []
for b in range(256):
    c = ord(cp437(b))
    if c not in glyphs:
        missing.append(f"{b:02X}:{chr(c)}")
        c = 0xFFFD
    out += glyphs[c]
if missing:
    sys.exit("glyphes absents : " + " ".join(missing))
sys.stdout.buffer.write(out)
