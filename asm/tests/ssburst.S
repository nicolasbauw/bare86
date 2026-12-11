# Ombre d'interruption de `mov ss` dans une rafale de l'interpréteur : une écriture du DAC (3C8h) lance une
# rafale ; 255 `nop` puis `mov ss` en font la 256e instruction sans accès, où la rafale s'arrêtait par
# inactivité (IDLE_LIMIT), avant `mov sp`. Une IRQ 0 injectée là empile sur la nouvelle pile (segment `alt`)
# avec l'ancien SP : le gestionnaire voit SS = alt et SP au-dessus de 1000h. PIT à ~20 kHz.
# Code de sortie : 0 ; 1 si l'IRQ est tombée entre `mov ss` et `mov sp` ; 2 si aucune IRQ 0 n'est arrivée.
    .code16
    .intel_syntax noprefix
    .text
    mov ax, cs
    add ax, 0x1000
    mov [alt], ax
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
    mov bx, [alt]
    mov cx, cs
    mov bp, sp
    mov si, 20000
again:
    mov dx, 0x3C8
    xor al, al
    out dx, al                  # rafale
    .rept 255
    nop
    .endr
    mov ss, bx                  # 256e instruction de la rafale
    mov sp, 0x200
    mov ss, cx
    mov sp, bp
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
    push ax
    inc word ptr cs:[ticks]
    mov ax, ss
    cmp ax, cs:[alt]
    jne 1f
    mov ax, sp
    cmp ax, 0x1000
    jb 1f
    inc word ptr cs:[bad]
1:  mov al, 0x20
    out 0x20, al
    pop ax
    iret

alt:    .word 0
ticks:  .word 0
bad:    .word 0
old08:  .long 0
