# IRQ en attente pendant un passage au mode protégé inachevé (extendeur « pmode » de wanda5) :
# `cli`, IRQ 0 rendue pendante (PIT en mode 0, attente de l'IRR), `lidt`, PE levé, segments
# chargés, puis `popf` rend IF alors que CS garde son descripteur du mode réel ; seul le saut
# lointain qui suit le recharge. Une IRQ livrée entre les deux empile ce CS de mode réel, que
# l'`iret` du gestionnaire refuse (#GP). Sur un vrai PC la fenêtre est d'une instruction ; sous
# KVM, la sortie de la fenêtre d'interruption tombe toujours là : Bare86 doit attendre le
# rechargement de CS (`Pc::cs_in_transition`).
#
# Deux passes : CS de mode réel dont le bit 2 est nul (lu comme sélecteur de GDT), puis levé (lu
# comme sélecteur de LDT, LDTR nul). Le code de la fenêtre s'exécute sous ce CS (même adresse
# linéaire, décalage corrigé). Code de sortie : 0 ; 1 = #GP (CS empilé périmé), 2 = IRQ jamais
# reçue ; +10 pour la seconde passe.
    .code16
    .intel_syntax noprefix
    .text
    mov ax, cs
    mov word ptr [rm_seg], ax
    movzx ebx, ax
    shl ebx, 4                  # base linéaire du programme
    add dword ptr [gdtr + 2], ebx
    add dword ptr [idtr + 2], ebx
    mov word ptr [gdt + 0x0A], bx
    mov word ptr [gdt + 0x12], bx
    shr ebx, 16
    mov byte ptr [gdt + 0x0C], bl
    mov byte ptr [gdt + 0x14], bl
    in al, 0x21
    mov byte ptr [oldmask], al

    mov byte ptr [ti], 0
    call pass
    test bl, bl
    jnz done
    mov byte ptr [ti], 4
    call pass
    test bl, bl
    jz done
    add bl, 10
done:
    cli                         # PIT à 18,2 Hz, masque d'origine
    mov al, 0x36
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    mov al, byte ptr [oldmask]
    out 0x21, al
    sti
    mov al, bl
    mov ah, 0x4C
    int 0x21

# Une passe ; résultat dans BL.
pass:
    mov word ptr [saved_sp], sp
    mov byte ptr [irq_seen], 0
    cli
    lgdt [gdtr]
    mov al, 0xFE                # IRQ 0 seule
    out 0x21, al
    mov al, 0x30                # canal 0, mode 0, compte de 20 (≈ 17 µs)
    out 0x43, al
    mov al, 20
    out 0x40, al
    xor al, al
    out 0x40, al
1:  mov al, 0x0A                # attente de l'IRQ 0 dans l'IRR
    out 0x20, al
    in al, 0x20
    test al, 1
    jz 1b
    mov bx, cs                  # CS' = (CS & ~7) - 8 + ti, même adresse linéaire
    mov ax, bx
    and ax, 0xFFF8
    sub ax, 8
    or al, byte ptr [ti]
    sub bx, ax
    shl bx, 4
    add bx, offset window
    push ax
    push bx
    retf

# Sous CS', sans référence à CS.
window:
    lidt [idtr]
    mov eax, cr0
    or al, 1
    mov cr0, eax
    jmp 2f
2:  mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov ss, ax
    push 0x0202
    popf                        # IF rendu, CS encore périmé
    .byte 0xFF, 0x2E            # jmp far [farpm] : 08h:pm
    .word farpm

pm:
    mov ecx, 2000000
3:  cmp byte ptr [irq_seen], 1
    je 4f
    dec ecx
    jnz 3b
    mov bl, 2
    jmp back
4:  xor bl, bl
back:
    cli
    mov eax, cr0
    and al, 0xFE
    mov cr0, eax
    .byte 0xEA                  # jmp far CS:rm_back
    .word rm_back
rm_seg:
    .word 0
rm_back:
    mov ax, cs
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, word ptr [saved_sp]
    lidt [rm_idtr]
    ret

irq_h:
    push ax
    mov al, 0x20
    out 0x20, al
    mov byte ptr [irq_seen], 1
    pop ax
    iret                        # #GP si le CS empilé est celui du mode réel
gp_h:
    mov bl, 1
    jmp back

ti: .byte 0
irq_seen: .byte 0
oldmask: .byte 0
saved_sp: .word 0
farpm:
    .word pm, 0x08
    .balign 8
gdt:
    .quad 0
    .quad 0x00009A000000FFFF    # 08h : code 16 bits, base du programme
    .quad 0x000092000000FFFF    # 10h : données 16 bits, base du programme
gdt_end:
idt:                            # portes d'interruption 286 vers 08h
    .rept 8
    .quad 0
    .endr
    .word irq_h, 0x08, 0x8600, 0    # 08h : IRQ 0 (PIC non reprogrammé)
    .rept 4
    .quad 0
    .endr
    .word gp_h, 0x08, 0x8600, 0     # 0Dh : #GP
idt_end:
gdtr:
    .word gdt_end - gdt - 1
    .long gdt
idtr:
    .word idt_end - idt - 1
    .long idt
rm_idtr:
    .word 0x3FF
    .long 0
