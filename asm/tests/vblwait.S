# INT 10h AX=4F07h BL=80h : début d'affichage au retour vertical. Soixante-dix appels de suite en mode 101h (640×480×8)
# prennent une trame chacun (≥ 0,8 s sur l'hôte, ce que le test mesure) ; sans attente ils rendaient en quelques millisecondes.
# Code de sortie : 0 ; 1 si le mode ou un appel échoue.
    .code16
    .intel_syntax noprefix
    .text
    mov ax, 0x4F02
    mov bx, 0x0101
    int 0x10
    mov bl, 1
    cmp ax, 0x004F
    jne fail
    mov si, 70
again:
    mov ax, 0x4F07
    mov bx, 0x0080
    xor cx, cx
    xor dx, dx
    int 0x10
    cmp ax, 0x004F
    jne fail
    dec si
    jnz again
    xor bl, bl
fail:
    mov ax, 0x0003
    push bx
    int 0x10
    pop bx
    mov al, bl
    mov ah, 0x4C
    int 0x21
