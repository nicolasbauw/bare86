# Coût d'une lecture verrouillée du compteur 0 du PIT (`out 43h` puis deux `in 40h`), comme les chronomètres des
# démos (« Meep » : l'heure est lue sous `cli`). 20 000 lectures à la suite ; chaque tour est mesuré par le
# compteur lui-même (1 coup = 0,838 µs). Affiche en hexadécimal : le nombre de tours de plus de 10, 50 et
# 200 µs, le plus long (en coups) et la durée totale (en coups). Puis 600 lectures interruptions ouvertes, en
# rafale, que Bare86 doit au contraire ralentir pour céder le processeur à l'hôte.
    .code16
    .intel_syntax noprefix
    .text
    mov al, 0x34                # canal 0, mode 2, période maximale
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    call latch
    mov bp, bx
    mov cx, 20000
1:  call latch
    mov ax, bp
    sub ax, bx                  # le compte décroît ; modulo 65536
    mov bp, bx
    movzx eax, ax
    add dword ptr [total], eax
    cmp ax, word ptr [worst]
    jbe 2f
    mov word ptr [worst], ax
2:  cmp ax, 12
    jbe 3f
    inc word ptr [over10]
    cmp ax, 60
    jbe 3f
    inc word ptr [over50]
    cmp ax, 239
    jbe 3f
    inc word ptr [over200]
3:  loop 1b
    mov al, 0x36                # réglage du BIOS
    out 0x43, al
    xor al, al
    out 0x40, al
    out 0x40, al
    mov ax, word ptr [over10]
    call hex
    mov ax, word ptr [over50]
    call hex
    mov ax, word ptr [over200]
    call hex
    mov ax, word ptr [worst]
    call hex
    mov ax, word ptr [total + 2]
    call hex4
    mov ax, word ptr [total]
    call hex
    sti                         # interruptions ouvertes : la pause doit avoir lieu
    mov cx, 300
4:  in al, 0x40
    in al, 0x40
    loop 4b
    mov ax, 0x4C00
    int 0x21

latch:                          # BX = compte du canal 0
    cli
    xor al, al
    out 0x43, al
    in al, 0x40
    mov bl, al
    in al, 0x40
    mov bh, al
    sti
    ret

hex:                            # AX en 4 chiffres, puis une espace
    call hex4
    mov dl, ' '
    mov ah, 2
    int 0x21
    ret
hex4:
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

total:   .long 0
worst:   .word 0
over10:  .word 0
over50:  .word 0
over200: .word 0
