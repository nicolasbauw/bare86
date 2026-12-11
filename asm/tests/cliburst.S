# IRQ jamais livrée sous IF = 0 après une rafale de l'interpréteur : une écriture du DAC (3C8h) lance une
# rafale qui exécute `cli`, lève le témoin `incli` et tourne en boucle ; la rafale rend la main (inactivité,
# battement) avec IF = 0. L'état laissé par la dernière sortie de KVM (IF = 1, à l'`out`) ne doit pas servir à
# injecter l'IRQ 0 qui attend (SD_COLF : IRQ prise dans le basculement de mode de DOS/4GW). PIT à ~20 kHz.
# Code de sortie : 0 ; 1 si le gestionnaire d'INT 08h a vu `incli` levé ; 2 si aucune IRQ 0 n'est arrivée.
    .code16
    .intel_syntax noprefix
    .text
    xor ax, ax
    mov es, ax
    cli
    mov eax, es:[0x08 * 4]
    mov [old08], eax
    mov word ptr es:[0x08 * 4], offset tick08
    mov word ptr es:[0x08 * 4 + 2], cs
    mov al, 0x34
    out 0x43, al
    mov ax, 60
    out 0x40, al
    mov al, ah
    out 0x40, al
    sti
    mov si, 20000
again:
    mov dx, 0x3C8
    xor al, al
    out dx, al                  # rafale
    cli
    mov byte ptr [incli], 1
    mov cx, 2000
1:  loop 1b
    mov byte ptr [incli], 0
    sti
    nop
    dec si
    jnz again
    cli
    mov al, 0x34
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    mov eax, [old08]
    mov es:[0x08 * 4], eax
    sti
    mov al, 1
    cmp word ptr [bad], 0
    jne done
    mov al, 2
    cmp word ptr [ticks], 0
    je done
    xor al, al
done:
    mov ah, 0x4C
    int 0x21

tick08:
    inc word ptr cs:[ticks]
    cmp byte ptr cs:[incli], 0
    je 1f
    inc word ptr cs:[bad]
1:  push ax
    mov al, 0x20
    out 0x20, al
    pop ax
    iret

incli:  .byte 0
ticks:  .word 0
bad:    .word 0
old08:  .long 0
