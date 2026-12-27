# Le DOS lit et écrit un tampon en mémoire vidéo (mode 13h) : les octets passent par la carte, pas par la RAM qu'elle
# recouvre (« Disgust » de Camorra lit ses objets en A000 et les décompresse sur place). Code de sortie = contrôle en échec.
    .code16
    .intel_syntax noprefix
    .text
    mov ax, 0x0013
    int 0x10
    mov ax, 0xA000
    mov es, ax
    mov dword ptr es:[0], 0x44332211
    mov ah, 0x3C
    xor cx, cx
    mov dx, offset name
    int 0x21
    mov bl, 1
    jc fail
    mov bp, ax
    # écriture depuis A000:0
    push ds
    push es
    pop ds
    mov bx, bp
    mov ah, 0x40
    mov cx, 4
    xor dx, dx
    int 0x21
    pop ds
    mov bl, 2
    jc fail
    mov bx, bp
    mov ax, 0x4200
    xor cx, cx
    xor dx, dx
    int 0x21
    # relu en A000:100h
    push ds
    push es
    pop ds
    mov bx, bp
    mov ah, 0x3F
    mov cx, 4
    mov dx, 0x100
    int 0x21
    pop ds
    mov bl, 3
    jc fail
    cmp dword ptr es:[0x100], 0x44332211
    mov bl, 4
    jne fail
    mov ax, 0x0003
    int 0x10
    mov ax, 0x4C00
    int 0x21
fail:
    mov al, bl
    mov ah, 0x4C
    int 0x21
name:
    .asciz "VRAM.TMP"
