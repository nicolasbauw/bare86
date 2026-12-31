# Un service DOS rend les interruptions, comme un vrai DOS : après `cli`, le tic d'horloge en attente passe
# pendant l'INT 21h (« Lonely », Hype 98, qui coupe IF sans le vouloir en restaurant des drapeaux). Poser ou
# lire un vecteur (25h, 35h) ne les rend pas. IF de l'appelant reste coupé au retour dans les deux cas.
# Code de sortie : 0, ou le numéro du contrôle en échec.
    .code16
    .intel_syntax noprefix
    .text
    mov ax, 0x40
    mov fs, ax
    cli
    mov ecx, 3000000            # plus d'une période du minuteur (55 ms) : une IRQ 0 attend
0:  in al, 0x80
    loop 0b
    mov edx, fs:[0x6C]
    mov ax, 0x3508
    int 0x21
    mov bl, 1
    cmp edx, fs:[0x6C]          # 35h : interruptions restées coupées
    jne 9f
    mov ah, 0x30
    int 0x21
    mov bl, 2
    cmp edx, fs:[0x6C]          # 30h : le tic est passé
    je 9f
    mov bl, 3
    pushf
    pop ax
    test ax, 0x200              # IF de l'appelant inchangé
    jnz 9f
    mov bl, 0
9:  mov al, bl
    mov ah, 0x4C
    int 0x21
