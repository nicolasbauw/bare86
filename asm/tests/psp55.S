# AH=55h (PSP enfant) : la ligne de commande et les deux FCB du parent y sont
# recopiés (chargeurs qui lancent eux-mêmes leur extendeur). Code de sortie :
# 0, ou 1 (ligne de commande), 2 (FCB 1), 3 (FCB 2).
    .code16
    .intel_syntax noprefix
    .text
    mov dword ptr ds:[0x80], 0x0D626103     # longueur 3 : « ab » puis CR
    mov byte ptr ds:[0x5C], 1
    mov byte ptr ds:[0x6C], 2
    mov sp, 0x0FFE                  # le bloc est réduit à 4 Ko, pile dedans
    mov bx, 0x100
    mov ah, 0x4A
    int 0x21
    mov bx, 0x20                    # bloc du PSP enfant
    mov ah, 0x48
    int 0x21
    mov dx, ax
    mov si, ax
    add si, 0x20
    mov ah, 0x55
    int 0x21
    mov es, dx
    mov di, 1
    cmp dword ptr es:[0x80], 0x0D626103
    jne done
    mov di, 2
    cmp byte ptr es:[0x5C], 1
    jne done
    mov di, 3
    cmp byte ptr es:[0x6C], 2
    jne done
    xor di, di
done:
    mov bx, cs                      # retour au PSP du programme
    mov ah, 0x50
    int 0x21
    mov ax, di
    mov ah, 0x4C
    int 0x21
