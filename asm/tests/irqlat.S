# Latence de l'IRQ 0 à la façon du lecteur MIDAS : le canal 0 du PIT est réarmé en mode 0 à chaque
# IRQ (délai variable, ≈ 2 ms), et l'attente se fait de trois façons, 250 IRQ chacune : en interrogeant le clavier
# (INT 16h AH=01h, comme Singularity), en tournant sur un octet en mémoire (aucune sortie de VM :
# seul le battement peut livrer l'IRQ, et le bridage `--mips` y dort), et sur HLT. La latence est
# mesurée par Bare86 (`Stats::irq0_latency`) ; le programme ne fait que la provoquer.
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
    mov byte ptr [phase], 0
next_phase:
    mov word ptr [left], 250
arm:
    mov byte ptr [seen], 0
    cli
    mov al, 0x30                # canal 0, mode 0, de 1500 à 3547 coups (1,26 à 2,98 ms) : une
    out 0x43, al                # échéance sans phase commune avec les sommeils de l'hôte
    imul ax, word ptr [left], 523
    and ax, 0x7FF
    add ax, 1500
    out 0x40, al
    mov al, ah
    out 0x40, al
    sti
wait:
    cmp byte ptr [phase], 1
    je check                    # phase 1 : rotation sans sortie
    ja 1f
    mov ah, 0x01                # phase 0 : interrogation du clavier
    int 0x16
    jmp check
1:  hlt                         # phase 2
check:
    cmp byte ptr [seen], 0
    je wait
    dec word ptr [left]
    jnz arm
    inc byte ptr [phase]
    cmp byte ptr [phase], 3
    jb next_phase
    cli                         # PIT à 18,2 Hz, vecteur d'origine
    mov al, 0x36
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    mov eax, dword ptr [old08]
    mov dword ptr es:[0x08 * 4], eax
    sti
    mov ax, 0x4C00
    int 0x21

irq_h:
    push ax
    mov byte ptr cs:[seen], 1
    mov al, 0x20
    out 0x20, al
    pop ax
    iret

phase: .byte 0
seen: .byte 0
left: .word 0
old08: .long 0
