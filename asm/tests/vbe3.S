# VBE 3.0 (`--vbe3`) : version 0300h ; champ LinBytesPerScanLine (32h) du mode 111h (640×480×16 : 1280) ;
# début d'affichage programmé 4F07h BL=02h (ECX en octets) relu par BL=01h, état BL=04h ; horloge pixel 4F0Bh.
# Code de sortie : 0 ; sinon le numéro de l'étape qui a échoué.
    .code16
    .intel_syntax noprefix
    .text
    push cs
    pop es
    mov dword ptr [buf], 0x32454256     # « VBE2 »
    mov ax, 0x4F00
    mov di, offset buf
    int 0x10
    mov bl, 1
    cmp ax, 0x004F
    jne fail
    mov bl, 2
    cmp word ptr [buf + 4], 0x0300
    jne fail
    mov ax, 0x4F01
    mov cx, 0x111
    mov di, offset buf
    int 0x10
    mov bl, 3
    cmp word ptr [buf + 0x32], 1280
    jne fail
    mov ax, 0x4F02
    mov bx, 0x4111
    int 0x10
    mov bl, 4
    cmp ax, 0x004F
    jne fail
    mov ax, 0x4F07
    mov bx, 0x0002
    mov ecx, 1280 * 10
    int 0x10
    mov bl, 5
    cmp ax, 0x004F
    jne fail
    mov ax, 0x4F07
    mov bx, 0x0001
    int 0x10
    mov bl, 6
    cmp dx, 10
    jne fail
    mov ax, 0x4F07
    mov bx, 0x0004
    int 0x10
    mov bl, 7
    cmp ax, 0x004F
    jne fail
    jcxz fail
    mov ax, 0x4F0B
    xor bx, bx
    mov ecx, 25175000
    mov dx, 0x111
    int 0x10
    mov bl, 8
    cmp ax, 0x004F
    jne fail
    xor bl, bl
fail:
    mov ax, 0x0003
    push bx
    int 0x10
    pop bx
    mov al, bl
    mov ah, 0x4C
    int 0x21

buf:    .skip 512
