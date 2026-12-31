# `INT 06h` écrit par le programme, répété au-delà de la limite de la garde « instruction invalide » : ce n'est
# pas une faute (« phakedx »). Code de sortie 0 si la boucle va à son terme.
    .code16
    .intel_syntax noprefix
    .text
    mov ecx, 60000
1:  int 0x06
    dec ecx
    jnz 1b
    mov ax, 0x4C00
    int 0x21
