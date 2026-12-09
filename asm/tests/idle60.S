# Attente d'Échap par lecture du port clavier (60h) en boucle (TMDC2 AD_BAD). Le banc envoie la touche après une pause :
# Bare86 doit endormir la boucle sans perdre la touche. Code de sortie : 0.
    .code16
    .intel_syntax noprefix
    .text
1:
    in al, 0x60
    cmp al, 1
    jne 1b
    mov ax, 0x4C00
    int 0x21
