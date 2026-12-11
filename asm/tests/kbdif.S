# INT 16h AH=01h appelée interruptions coupées : IF levé au retour, comme le BIOS d'IBM (`sti`, puis
# `ret 2`). 32 appels, tampon vide : le chemin rapide du BIOS (15 sur 16) et celui de l'hôte.
# Code de sortie : 0, ou n° de l'appel en défaut (1 à 32).
    .code16
    .intel_syntax noprefix
    .text
    mov cx, 1
1:  cli
    mov ah, 0x01
    int 0x16
    pushf
    pop ax
    test ax, 0x200
    jz fail
    inc cx
    cmp cx, 32
    jbe 1b
    xor cx, cx
fail:
    sti
    mov al, cl
    mov ah, 0x4C
    int 0x21
