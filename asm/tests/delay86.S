# INT 15h AH=86h (attente de CX:DX µs, ici 200 ms) : comme sur un vrai BIOS, les IRQ 0 continuent
# pendant l'attente (18,2 Hz : au moins 3 tics). Code de sortie : nombre de tics vus pendant l'attente.
    .code16
    .intel_syntax noprefix
    .text
    xor ax, ax
    mov es, ax
    cli
    mov eax, es:[0x1C * 4]
    mov dword ptr [old1c], eax
    mov word ptr es:[0x1C * 4], offset tick
    mov word ptr es:[0x1C * 4 + 2], cs
    sti
    mov word ptr [count], 0
    mov ah, 0x86
    mov cx, 0x0003              # 0003 0D40h = 200 000 µs
    mov dx, 0x0D40
    int 0x15
    cli
    mov bl, byte ptr [count]
    mov eax, dword ptr [old1c]
    mov dword ptr es:[0x1C * 4], eax
    sti
    mov al, bl
    mov ah, 0x4C
    int 0x21

tick:
    inc word ptr cs:[count]
    iret

count: .word 0
old1c: .long 0
