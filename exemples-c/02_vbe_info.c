/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Example 2: identity of the graphics card and list of the VESA (VBE) modes.
 *
 * Build (see build.sh): wcl386 -bt=dos 02_vbe_info.c
 * Run:                  bare86 02_vbe_info.exe
 */
#include <stdio.h>
#include <conio.h>
#include "vbe.h"

int main(void)
{
    struct vbe_info vi;
    struct vbe_mode_info mi;
    const unsigned short *modes;
    int n = 0, lines = 0;

    if (!vbe_init()) {
        printf("No low memory available.\n");
        return 1;
    }
    if (!vbe_get_info(&vi) || memcmp(vi.signature, "VESA", 4) != 0) {
        printf("No VESA (VBE) BIOS on this card.\n");
        return 1;
    }

    printf("VBE %d.%d\n", vi.version >> 8, vi.version & 0xFF);
    printf("Card     : %s\n", vbe_far(vi.oem_string));
    if (vi.version >= 0x0200) {
        printf("Vendor   : %s\n", vbe_far(vi.vendor_name));
        printf("Product  : %s\n", vbe_far(vi.product_name));
        printf("Revision : %s\n", vbe_far(vi.product_rev));
    }
    printf("Memory   : %u KB\n", vi.memory_64k * 64u);
    printf("8-bit DAC: %s\n\n", (vi.capabilities & 1) ? "yes" : "no");

    printf("Mode  Resolution  Bits  LFB  LFB address\n");
    printf("----  ----------  ----  ---  ------------\n");
    lines = 10;
    for (modes = (const unsigned short *)vbe_far(vi.mode_list); *modes != 0xFFFF; modes++) {
        if (!vbe_get_mode_info(*modes, &mi)) continue;
        if (!(mi.attributes & 1) || mi.width == 0) continue;   /* mode not available */
        printf("%04X  %4ux%-5u  %4u  %-3s  ", *modes, mi.width, mi.height, mi.bpp,
               (mi.attributes & VBE_LFB) ? "yes" : "no");
        if (mi.attributes & VBE_LFB) printf("%08lX\n", mi.phys_base);
        else printf("-\n");
        n++;
        if (++lines >= 23) {        /* paging: the screen has 25 lines */
            printf("-- press a key to continue --");
            getch();
            printf("\r                              \r");
            lines = 0;
        }
    }
    printf("\n%d modes.\n", n);
    return 0;
}
