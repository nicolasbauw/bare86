# IRQ 0 à 1 kHz pendant de longues écritures `rep stosw` dans la VRAM des plans (mode 12h, servies par
# l'interpréteur) : un `rep` est découpé en tranches qui consultent le battement, sinon chaque copie
# de 64 000 octets retenait l'IRQ 1 à 2 ms. La latence est mesurée par Bare86 (`Stats::irq0_latency`).
    .code16
    .intel_syntax noprefix
    .text
    mov ax, 0x0012
    int 0x10
    xor ax, ax
    mov es, ax
    cli
    mov eax, es:[0x08 * 4]
    mov dword ptr [old08], eax
    mov word ptr es:[0x08 * 4], offset irq_h
    mov word ptr es:[0x08 * 4 + 2], cs
    mov al, 0x34                # canal 0, mode 2, 1193 coups (1 ms)
    out 0x43, al
    mov ax, 1193
    out 0x40, al
    mov al, ah
    out 0x40, al
    sti
    mov ax, 0xA000
    mov es, ax
    cld
1:  xor di, di
    mov cx, 32000
    mov ax, word ptr [ticks]
    rep stosw
    cmp word ptr [ticks], 300
    jb 1b
    cli
    mov al, 0x36
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    xor ax, ax
    mov es, ax
    mov eax, dword ptr [old08]
    mov dword ptr es:[0x08 * 4], eax
    sti
    mov ax, 0x0003
    int 0x10
    mov ax, 0x4C00
    int 0x21

irq_h:
    push ax
    inc word ptr cs:[ticks]
    mov al, 0x20
    out 0x20, al
    pop ax
    iret

ticks: .word 0
old08: .long 0
