/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Example 3: 320x200 graphics screen (256 colors) through the VESA LFB.
 * Draws a color test pattern and the address of the LFB (Linear Frame
 * Buffer), then waits for a key.
 *
 * Steps:
 *   1. look in the VBE mode list for a 320x200, 8-bit mode with LFB;
 *   2. set it with bit 14 (4000h): "use the LFB";
 *   3. read the physical address of the LFB and have it mapped into the
 *      address space of the program (DPMI 0800h);
 *   4. write the pixels straight into that memory.
 *
 * Build (see build.sh): wcl386 -bt=dos 03_mire.c
 * Run:                  bare86 03_mire.exe
 */
#include <stdio.h>
#include <conio.h>
#include "vbe.h"

/* 5x7 font: only the characters needed here. */
static const struct { char c; unsigned char rows[7]; } font[] = {
    {'0', {0x0E,0x11,0x13,0x15,0x19,0x11,0x0E}}, {'1', {0x04,0x0C,0x04,0x04,0x04,0x04,0x0E}},
    {'2', {0x0E,0x11,0x01,0x02,0x04,0x08,0x1F}}, {'3', {0x1E,0x01,0x01,0x0E,0x01,0x01,0x1E}},
    {'4', {0x02,0x06,0x0A,0x12,0x1F,0x02,0x02}}, {'5', {0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E}},
    {'6', {0x06,0x08,0x10,0x1E,0x11,0x11,0x0E}}, {'7', {0x1F,0x01,0x02,0x04,0x08,0x08,0x08}},
    {'8', {0x0E,0x11,0x11,0x0E,0x11,0x11,0x0E}}, {'9', {0x0E,0x11,0x11,0x0F,0x01,0x02,0x0C}},
    {'A', {0x0E,0x11,0x11,0x1F,0x11,0x11,0x11}}, {'B', {0x1E,0x11,0x11,0x1E,0x11,0x11,0x1E}},
    {'C', {0x0E,0x11,0x10,0x10,0x10,0x11,0x0E}}, {'D', {0x1E,0x11,0x11,0x11,0x11,0x11,0x1E}},
    {'E', {0x1F,0x10,0x10,0x1E,0x10,0x10,0x1F}}, {'F', {0x1F,0x10,0x10,0x1E,0x10,0x10,0x10}},
    {'L', {0x10,0x10,0x10,0x10,0x10,0x10,0x1F}}, {'x', {0x00,0x00,0x11,0x0A,0x04,0x0A,0x11}},
    {':', {0x00,0x04,0x00,0x00,0x00,0x04,0x00}},
};

static unsigned char *lfb;          /* start of the video memory */
static unsigned       pitch;        /* bytes per line */

static void pixel(int x, int y, unsigned char color)
{
    lfb[y * pitch + x] = color;
}

static void rect(int x0, int y0, int w, int h, unsigned char color)
{
    int x, y;

    for (y = y0; y < y0 + h; y++)
        for (x = x0; x < x0 + w; x++)
            pixel(x, y, color);
}

/* One character of the font, enlarged `k` times. */
static void glyph(int x0, int y0, char c, int k, unsigned char color)
{
    int i, x, y;

    for (i = 0; i < (int)(sizeof font / sizeof font[0]); i++) {
        if (font[i].c != c) continue;
        for (y = 0; y < 7; y++)
            for (x = 0; x < 5; x++)
                if (font[i].rows[y] & (0x10 >> x))
                    rect(x0 + x * k, y0 + y * k, k, k, color);
    }
}

static void text(int x, int y, const char *s, int k, unsigned char color)
{
    for (; *s; s++, x += 6 * k)
        glyph(x, y, *s, k, color);
}

/* VGA palette: one DAC register = 3 values of 6 bits (0..63). */
static void palette(int index, int r, int g, int b)
{
    outp(0x3C8, index);
    outp(0x3C9, r);
    outp(0x3C9, g);
    outp(0x3C9, b);
}

/* Looks for a 320x200, 8-bit mode with LFB. Returns 0 if none. */
static unsigned find_mode(const struct vbe_info *vi, struct vbe_mode_info *mi)
{
    const unsigned short *m;

    for (m = (const unsigned short *)vbe_far(vi->mode_list); *m != 0xFFFF; m++)
        if (vbe_get_mode_info(*m, mi) && (mi->attributes & 1) && (mi->attributes & VBE_LFB) &&
            mi->width == 320 && mi->height == 200 && mi->bpp == 8)
            return *m;
    return 0;
}

/* Maps a physical address to a linear address the program can use
 * (DPMI 0800h). Returns 0 on failure. */
static void *map_physical(unsigned long phys, unsigned long size)
{
    union REGS r;

    r.w.ax = 0x0800;
    r.w.bx = (unsigned short)(phys >> 16);
    r.w.cx = (unsigned short)phys;
    r.w.si = (unsigned short)(size >> 16);
    r.w.di = (unsigned short)size;
    int386(0x31, &r, &r);
    if (r.w.cflag) return 0;
    return (void *)(((unsigned long)r.w.bx << 16) | r.w.cx);
}

int main(void)
{
    static const unsigned char bars[8][3] = {   /* white, yellow, cyan, green, magenta, red, blue, black */
        {63,63,63}, {63,63,0}, {0,63,63}, {0,63,0}, {63,0,63}, {63,0,0}, {0,0,63}, {0,0,0}
    };
    struct vbe_info vi;
    struct vbe_mode_info mi;
    union REGS r;
    unsigned mode;
    unsigned long phys;
    char buf[32];
    int i;

    if (!vbe_init() || !vbe_get_info(&vi) || memcmp(vi.signature, "VESA", 4) != 0) {
        printf("No VESA (VBE) BIOS.\n");
        return 1;
    }
    mode = find_mode(&vi, &mi);
    if (!mode) {
        printf("No 320x200x8 mode with LFB.\n");
        return 1;
    }
    phys = mi.phys_base;
    pitch = mi.pitch;
    lfb = map_physical(phys, 320UL * 200);
    if (!lfb) {
        printf("DPMI refuses to map the LFB.\n");
        return 1;
    }

    if (vbe_call(0x4F02, mode | 0x4000, 0, 0) != 0x004F) {   /* 4F02h: set mode, bit 14 = LFB */
        printf("Mode %04X cannot be set.\n", mode);
        return 1;
    }

    /* Palette: 8 bars, then a gray ramp (indices 16 to 79). */
    for (i = 0; i < 8; i++)
        palette(i, bars[i][0], bars[i][1], bars[i][2]);
    for (i = 0; i < 64; i++)
        palette(16 + i, i, i, i);

    for (i = 0; i < 8; i++)
        rect(i * 40, 0, 40, 130, i);                    /* 8 bars of 40 pixels */
    for (i = 0; i < 64; i++)
        rect(i * 5, 130, 5, 30, 16 + i);                /* gray ramp */
    rect(0, 160, 320, 40, 7);                           /* black band for the text */

    sprintf(buf, "LFB: 0x%08lX", phys);
    text(20, 168, buf, 3, 0);                           /* index 0 = white */
    getch();

    r.w.ax = 0x0003;                                    /* back to text mode */
    int386(0x10, &r, &r);
    printf("Mode %04X, 320x200x8, pitch %u bytes.\n", mode, pitch);
    printf("LFB physical: 0x%08lX, linear: 0x%08lX\n", phys, (unsigned long)lfb);
    return 0;
}
