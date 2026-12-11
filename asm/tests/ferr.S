# Erreur x87 démasquée en mode PC (CR0.NE = 0) : FERR# demande l'IRQ 13, le BIOS (INT 75h) écrit le port F0h
# (IGNNE#) puis appelle l'INT 02h, et le calcul reprend. Le gestionnaire du vecteur 10h (#MF, que le processeur
# virtuel livre faute de NE à 0) revient sans FNCLEX, comme celui de DJGPP sous mabinogi : sans FERR#, boucle sans fin.
# Code de sortie : 0 si l'INT 02h a été appelée une fois et l'erreur effacée ; 1 sinon ; 2 si ES reste levé.
    .code16
    .intel_syntax noprefix
    .text
    cli
    xor ax, ax
    mov es, ax
    mov eax, es:[0x02 * 4]
    mov [old02], eax
    mov eax, es:[0x10 * 4]
    mov [old10], eax
    mov word ptr es:[0x02 * 4], offset nmi
    mov es:[0x02 * 4 + 2], cs
    mov word ptr es:[0x10 * 4], offset mf
    mov es:[0x10 * 4 + 2], cs
    sti
    fninit
    fldcw [cw]
    fld1
    fldz
    fdivp st(1), st             # 1/0, division par zéro démasquée : ES levé
    fld1                        # instruction x87 suivante : erreur signalée ici
    fstp st(0)
    fstp st(0)
    fnstsw ax
    cli
    mov ecx, [old02]
    mov es:[0x02 * 4], ecx
    mov ecx, [old10]
    mov es:[0x10 * 4], ecx
    sti
    mov bl, 2
    test al, 0x80
    jnz done
    mov bl, 0
    cmp byte ptr [nmis], 1
    je done
    mov bl, 1
done:
    mov al, bl
    mov ah, 0x4C
    int 0x21

nmi:
    inc byte ptr cs:[nmis]
    iret
mf:
    iret

cw:     .word 0x037B            # seule la division par zéro démasquée
nmis:   .byte 0
old02:  .long 0
old10:  .long 0
