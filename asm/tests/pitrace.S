# Canal 0 du PIT lu interruptions coupées (chronomètre de « Meep »). Sur la puce, à l'échéance, le compte
# repart et l'IRQ 0 attend au PIC ; `popf` la fait servir avant l'instruction suivante. 20 tours : sous
# `cli`, attendre que le compte reparte (au plus 200 000 lectures), puis `popf` et relire le cumul tenu par
# le gestionnaire, qui doit avoir avancé d'exactement un. IRQ 0 à 500 Hz (mode 2, 2386 coups). Affiche en
# hexadécimal les tours où le compte n'est pas reparti, puis ceux où l'IRQ n'a pas été servie à `popf`.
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
    mov ax, 2386
    out 0x40, al
    mov al, ah
    out 0x40, al
    sti
    mov word ptr [rounds], 20
round:
    pushf
    cli
    mov eax, dword ptr [acc]
    mov dword ptr [a0], eax
    call latch
    mov word ptr [prev], bx
    mov ecx, 200000
1:  call latch
    cmp bx, word ptr [prev]
    ja wrapped                  # le compte décroît : il est reparti
    mov word ptr [prev], bx
    dec ecx
    jnz 1b
    inc word ptr [nowrap]
    popf
    jmp next
wrapped:
    popf
    mov eax, dword ptr [acc]
    sub eax, dword ptr [a0]
    cmp eax, 1
    je next
    inc word ptr [late]
next:
    movzx ecx, word ptr [rounds]   # interruptions ouvertes, une phase différente à chaque tour
    imul ecx, ecx, 3001
2:  dec ecx
    jnz 2b
    dec word ptr [rounds]
    jnz round
    cli
    mov al, 0x36                # réglage du BIOS
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    mov eax, dword ptr [old08]
    mov dword ptr es:[0x08 * 4], eax
    sti
    mov ax, word ptr [nowrap]
    call hex
    mov ax, word ptr [late]
    call hex
    mov ax, 0x4C00
    int 0x21

latch:                          # BX = compte du canal 0
    xor al, al
    out 0x43, al
    in al, 0x40
    mov bl, al
    in al, 0x40
    mov bh, al
    ret

irq_h:
    inc dword ptr cs:[acc]
    push ax
    mov al, 0x20
    out 0x20, al
    pop ax
    iret

hex:                            # AX en 4 chiffres, puis une espace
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
    mov dl, ' '
    mov ah, 2
    int 0x21
    ret

old08:  .long 0
acc:    .long 0
a0:     .long 0
prev:   .word 0
rounds: .word 0
nowrap: .word 0
late:   .word 0
