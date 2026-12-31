# Retour d'EXEC quand l'enfant a écrasé la pile du parent : DOS revient à l'adresse gardée en PSP:0Ah
# de l'enfant, pas à celle restée sur la pile (« Fields of the Nephilims »). Le même programme sert de
# parent et d'enfant (reconnu à sa ligne de commande). Code de sortie = n° du contrôle en échec.
    .code16
    .intel_syntax noprefix
    .text
    cmp byte ptr [0x80], 0
    jne child
    mov sp, offset stack_top
    mov bx, 0x40
    mov ah, 0x4A
    int 0x21
    mov word ptr [block + 4], cs
    mov dx, offset name
    mov bx, offset block
    mov ax, 0x4B00
    int 0x21
    mov bl, 1
    jc fail
    xor bl, bl
fail:
    mov al, bl
    mov ah, 0x4C
    int 0x21
child:
    mov es, word ptr [0x16]        # PSP du parent
    mov di, offset stack_top - 32
    mov cx, 16
    xor ax, ax
    cld
    rep stosw
    mov ax, 0x4C00
    int 0x21
name:
    .asciz "C:\\P.COM"
tail:
    .byte 2
    .ascii " c\r"
block:
    .word 0
    .word offset tail, 0
    .word 0x5C, 0, 0x6C, 0
    .balign 16
    .space 128
stack_top:
