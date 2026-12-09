# Attente d'une touche par INT 21h AH=0Bh en boucle (hannu_k, FANTASY_DRAGON), pendant 27 tics (≈ 1,5 s) lus par
# INT 1Ah AH=00h. Bare86 doit endormir la boucle (le test mesure le temps CPU). Code de sortie : 0.
    .code16
    .intel_syntax noprefix
    .text
    xor ah, ah
    int 0x1A
    mov si, dx
1:
    mov ah, 0x0B
    int 0x21
    xor ah, ah
    int 0x1A
    mov ax, dx
    sub ax, si
    cmp ax, 27
    jb 1b
    mov ax, 0x4C00
    int 0x21
