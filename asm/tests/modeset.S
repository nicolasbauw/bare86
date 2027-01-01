# Changement de mode vidéo (INT 10h AH=00h) interruptions permises : un BIOS VGA y met des dizaines de
# millisecondes, pendant lesquelles l'IRQ 0 continue d'être servie. IRQ 0 à 1 kHz (mode 2, 1193 coups),
# cinq allers-retours 13h/03h (dix changements, au moins 300 ms) : affiche en hexadécimal le nombre d'IRQ 0
# servies pendant les appels. Retenue dans l'hôte, l'IRQ n'en donnait qu'une par changement. Puis un
# changement sous `cli` : aucune IRQ 0 servie pendant l'appel (second nombre affiché).
    .code16
    .intel_syntax noprefix
    .text
    xor ax, ax
    mov es, ax
    cli
    mov eax, es:[0x08 * 4]
    mov dword ptr [old08], eax
    mov word ptr es:[0x08 * 4], offset irq_h
    mov word ptr es:[0x08 * 4 + 2], cs
    mov al, 0x34                # canal 0, mode 2
    out 0x43, al
    mov ax, 1193
    out 0x40, al
    mov al, ah
    out 0x40, al
    sti
    mov cx, 5
1:  mov ax, 0x0013
    int 0x10
    mov ax, 0x0003
    int 0x10
    loop 1b
    cli
    mov ax, word ptr [ticks]
    mov word ptr [before], ax
    mov ax, 0x0003
    int 0x10
    mov ax, word ptr [ticks]
    sub ax, word ptr [before]
    mov word ptr [during], ax
    mov al, 0x36                # réglage du BIOS
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    mov eax, dword ptr [old08]
    mov dword ptr es:[0x08 * 4], eax
    sti
    mov ax, word ptr [before]
    call hex
    mov dl, ' '
    mov ah, 2
    int 0x21
    mov ax, word ptr [during]
    call hex
    mov ax, 0x4C00
    int 0x21

irq_h:
    inc word ptr cs:[ticks]
    push ax
    mov al, 0x20
    out 0x20, al
    pop ax
    iret

hex:                            # AX en 4 chiffres
    mov bx, ax
    mov si, 4
1:  rol bx, 4
    mov dl, bl
    and dl, 15
    add dl, '0'
    cmp dl, '9'
    jbe 2f
    add dl, 7
2:  mov ah, 2
    int 0x21
    dec si
    jnz 1b
    ret

old08:  .long 0
ticks:  .word 0
before: .word 0
during: .word 0
