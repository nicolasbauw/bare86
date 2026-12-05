# VBE 010Dh (320×200, 15 bits, fenêtre à banque, sans LFB) comme « coffee » (Takeover 98) : mode, point rouge 5:5:5
# en banque 0, point vert en banque 1 par INT 10h 4F05h. Code de sortie : 0, ou n° du contrôle en échec.
    .code16
    .intel_syntax noprefix
    .text
    mov ax, 0x4F02                # 1. passage en 10Dh
    mov bx, 0x010D
    int 0x10
    mov di, 1
    cmp ax, 0x004F
    jne fail
    mov ax, 0x4F03                # 2. relecture du mode
    int 0x10
    mov di, 2
    cmp bx, 0x010D
    jne fail
    mov ax, 0xA000
    mov es, ax
    mov word ptr es:[0], 0x7C00   # 3. banque 0 : point 0 rouge
    mov ax, 0x4F05
    xor bx, bx
    mov dx, 1
    int 0x10
    mov di, 3
    cmp ax, 0x004F
    jne fail
    mov word ptr es:[0], 0x03E0   # 4. banque 1 : point 32768 vert
    mov ax, 0x4C00
    int 0x21
fail:
    mov ax, di
    mov ah, 0x4C
    int 0x21
