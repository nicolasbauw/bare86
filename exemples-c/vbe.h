/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Calling the VBE functions (VESA BIOS Extensions, INT 10h AH=4Fh) from a
 * 32-bit protected mode program.
 *
 * The video BIOS is 16-bit real mode code: a protected mode program cannot
 * call it directly, nor pass it an ordinary pointer. It has to
 *   1. allocate a buffer in low memory (< 1 MB), which the BIOS can see;
 *   2. ask the DPMI host (here DOS/4GW or DOS/32A, through INT 31h) to
 *      simulate a real mode interrupt with the registers of our choice.
 */
#ifndef VBE_H
#define VBE_H

#include <string.h>
#include <i86.h>

/* Real mode registers, in the format expected by DPMI 0300h. */
struct rmregs {
    unsigned long edi, esi, ebp, reserved, ebx, edx, ecx, eax;
    unsigned short flags, es, ds, fs, gs, ip, cs, sp, ss;
};

#pragma pack(push, 1)
/* Answer of function 4F00h (information about the card). */
struct vbe_info {
    char           signature[4];    /* "VESA" */
    unsigned short version;         /* 0x0200 = VBE 2.0 */
    unsigned long  oem_string;      /* seg:off pointer (real mode) */
    unsigned long  capabilities;
    unsigned long  mode_list;       /* seg:off, list of modes ended by FFFFh */
    unsigned short memory_64k;      /* video memory, in 64 KB blocks */
    unsigned short oem_rev;
    unsigned long  vendor_name;     /* seg:off, VBE 2.0 */
    unsigned long  product_name;
    unsigned long  product_rev;
    char           reserved[222];
    char           oem_data[256];
};

/* Answer of function 4F01h (information about a mode). */
struct vbe_mode_info {
    unsigned short attributes;      /* bit 0: mode available, bit 7: LFB */
    unsigned char  win_a, win_b;
    unsigned short granularity, win_size, seg_a, seg_b;
    unsigned long  win_func;
    unsigned short pitch;           /* bytes per line */
    unsigned short width, height;
    unsigned char  char_w, char_h, planes, bpp, banks, model, bank_size, pages, reserved1;
    unsigned char  red_size, red_pos, green_size, green_pos, blue_size, blue_pos, rsv_size, rsv_pos;
    unsigned char  direct_color;
    unsigned long  phys_base;       /* physical address of the LFB (VBE 2.0) */
    unsigned long  reserved2;
    unsigned short reserved3;
    char           reserved4[206];
};
#pragma pack(pop)

#define VBE_LFB 0x0080              /* "LFB available" bit of the attributes */

/* Buffer in low memory: real mode segment and linear address. */
static unsigned short vbe_seg;
static void          *vbe_buf;

/* Allocates 1 KB of DOS memory (DPMI 0100h). Returns 0 on failure. */
static int vbe_init(void)
{
    union REGS r;

    r.w.ax = 0x0100;
    r.w.bx = 64;                    /* 64 paragraphs of 16 bytes */
    int386(0x31, &r, &r);
    if (r.w.cflag) return 0;
    vbe_seg = r.w.ax;
    vbe_buf = (void *)((unsigned long)vbe_seg << 4);   /* low memory: linear address = segment * 16 */
    return 1;
}

/* Runs INT 10h in real mode (DPMI 0300h). */
static unsigned vbe_call(unsigned ax, unsigned bx, unsigned cx, unsigned di)
{
    union REGS r;
    struct SREGS s;
    struct rmregs rm;

    memset(&rm, 0, sizeof rm);
    rm.eax = ax;
    rm.ebx = bx;
    rm.ecx = cx;
    rm.edi = di;
    rm.es = vbe_seg;                /* ES:DI points to our buffer */
    segread(&s);
    r.w.ax = 0x0300;
    r.w.bx = 0x0010;                /* interrupt 10h, no flags */
    r.w.cx = 0;
    s.es = FP_SEG(&rm);
    r.x.edi = FP_OFF(&rm);
    int386x(0x31, &r, &r, &s);
    return (unsigned)(rm.eax & 0xFFFF);   /* AX: 004Fh = success */
}

/* Linear address of a real mode seg:off pointer. */
static const char *vbe_far(unsigned long p)
{
    return (const char *)(((p >> 16) << 4) + (p & 0xFFFF));
}

/* 4F00h: information about the card. */
static int vbe_get_info(struct vbe_info *out)
{
    memset(vbe_buf, 0, 512);
    memcpy(vbe_buf, "VBE2", 4);     /* asks for the VBE 2.0 information */
    if (vbe_call(0x4F00, 0, 0, 0) != 0x004F) return 0;
    memcpy(out, vbe_buf, sizeof *out);
    return 1;
}

/* 4F01h: information about a mode. */
static int vbe_get_mode_info(unsigned mode, struct vbe_mode_info *out)
{
    memset(vbe_buf, 0, 256);
    if (vbe_call(0x4F01, 0, mode, 0) != 0x004F) return 0;
    memcpy(out, vbe_buf, sizeof *out);
    return 1;
}

#endif
