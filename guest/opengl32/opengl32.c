/* SPDX-License-Identifier: GPL-3.0-or-later
 *
 * opengl32.dll de Bare86 : OpenGL 1.1 pour les programmes Win32 lancés par
 * HX DOS Extender. Aucun accès au matériel : chaque appel est rangé dans un
 * tampon de commandes, transmis à l'hôte par `out 0E3h, al` (EBX = tampon,
 * ECX = longueur, EAX en retour), qui le rejoue avec son propre OpenGL. Les
 * appels qui rendent une valeur ou passent un pointeur de taille variable
 * vident le tampon aussitôt ; l'hôte lit alors la mémoire du programme.
 * Protocole : src/opengl/mod.rs ; les 336 fonctions d'OpenGL 1.1 sont
 * produites par gen.py (gl_gen.c), à partir des prototypes de gl11.txt.
 *
 * Le GDI32 de HX (DGDI32.DLL) renvoie ChoosePixelFormat, SetPixelFormat,
 * DescribePixelFormat et SwapBuffers aux fonctions wgl* de cette DLL, comme
 * le GDI32 de Windows 9x.
 *
 * Compilé sans bibliothèque C (guest/opengl32/build.sh).
 */

typedef unsigned int u32;
typedef unsigned long long u64;
typedef unsigned char u8;

typedef unsigned int GLenum;
typedef unsigned char GLboolean;
typedef unsigned int GLbitfield;
typedef void GLvoid;
typedef signed char GLbyte;
typedef short GLshort;
typedef int GLint;
typedef unsigned char GLubyte;
typedef unsigned short GLushort;
typedef unsigned int GLuint;
typedef int GLsizei;
typedef float GLfloat;
typedef float GLclampf;
typedef double GLdouble;
typedef double GLclampd;
typedef char GLchar;
typedef unsigned int GLhandleARB;

#define GLAPI /* exportées par opengl32.def, sans décoration */
#define glapi __stdcall

/* Commandes propres à Bare86 (après celles d'OpenGL 1.1). */
enum {
    OP_MAKE_CURRENT = 0x401, /* actif (0/1) ; rend 1 si l'hôte a un OpenGL */
    OP_SWAP,                 /* intervalle de balayage */
    OP_MISSING,              /* nom (8 mots) d'une fonction absente */
    OP_ACTIVE_TEXTURE,       /* unité (GL_TEXTURE0_ARB + n) */
    OP_CLIENT_ACTIVE_TEXTURE,/* unité */
    OP_MULTI_TEXCOORD,       /* unité, s, t, r, q */
    OP_POINT_PARAMETER,      /* pname, 3 valeurs */
    OP_LOCK_ARRAYS,          /* premier, nombre : copie des tableaux */
    OP_UNLOCK_ARRAYS,
    OP_INLINE,               /* fonction, nombre d'arguments, arguments, pixels */
    OP_USE_FONT_BITMAPS,     /* premier caractère, nombre, première liste */
    OP_USE_FONT_OUTLINES,    /* premier caractère, nombre, première liste, épaisseur, format */
};

/* Sans bibliothèque C : ce que le compilateur peut appeler de lui-même. */
int _fltused = 0;
void *memset(void *d, int c, unsigned n) { u8 *p = d; while (n--) *p++ = (u8)c; return d; }
void *memcpy(void *d, const void *s, unsigned n) { u8 *p = d; const u8 *q = s; while (n--) *p++ = *q++; return d; }
int __stdcall _DllMainCRTStartup(void *h, u32 reason, void *r) { (void)h; (void)reason; (void)r; return 1; }

/* --- Tampon de commandes ----------------------------------------------- */
#define BUF_WORDS (1u << 19)          /* 2 Mo */
static u32 buf[BUF_WORDS];
static u32 pos;

static u32 flush(void) {
    u32 ret;
    __asm__ volatile("outb %%al, $0xE3" : "=a"(ret) : "a"(0), "b"(buf), "c"(pos * 4) : "memory");
    pos = 0;
    return ret;
}

/* En-tête : (numéro << 16) | nombre de mots ; à partir de FFFFh mots, le
 * nombre suit dans le mot d'après. */
static u32 *cmd(u32 op, u32 n) {
    u32 ext = n >= 0xFFFF;
    if (pos + 1 + ext + n > BUF_WORDS) flush();
    buf[pos] = op << 16 | (ext ? 0xFFFF : n);
    if (ext) buf[pos + 1] = n;
    u32 *a = &buf[pos + 1 + ext];
    pos += 1 + ext + n;
    return a;
}

static u32 fbits(float f) { union { float f; u32 u; } v; v.f = f; return v.u; }
static u64 dbits(double d) { union { double d; u64 u; } v; v.d = d; return v.u; }
static void put64(u32 *p, u64 v) { p[0] = (u32)v; p[1] = (u32)(v >> 32); }
static void vcopy(u32 *p, const void *v, u32 n) {
    const u8 *s = v;
    u8 *d = (u8 *)p;
    for (u32 i = 0; i < n; i++) d[i] = s[i];
    for (u32 i = n; i & 3; i++) d[i] = 0;
}

static u32 image_bytes(GLsizei w, GLsizei h, GLenum format, GLenum type);

/* --- GL_ARB_vertex_buffer_object, émulé dans la DLL --------------------
 * Les tampons vivent dans le tas du programme ; un pointeur de tableau
 * (ou d'indices) donné pendant qu'un tampon est lié est un décalage dans ce
 * tampon : la DLL le convertit en adresse avant l'envoi (gen.py, XLATE), et
 * l'hôte lit les sommets au dessin comme ceux d'un tableau ordinaire. Limite :
 * un tampon agrandi par glBufferData peut changer d'adresse ; les pointeurs
 * donnés avant restent sur l'ancienne (les programmes les redonnent en
 * général à chaque dessin). */
typedef unsigned long SIZE_T32;
__declspec(dllimport) void *__stdcall GetProcessHeap(void);
__declspec(dllimport) void *__stdcall HeapAlloc(void *heap, u32 flags, SIZE_T32 n);
__declspec(dllimport) void *__stdcall HeapReAlloc(void *heap, u32 flags, void *p, SIZE_T32 n);
__declspec(dllimport) int __stdcall HeapFree(void *heap, u32 flags, void *p);
#define MAX_BUFFERS 8192u
typedef struct { u8 *data; u32 size, cap, usage, access; u8 used, mapped; } Vbo;
static Vbo vbos[MAX_BUFFERS];
static u32 array_buffer, element_buffer, pack_buffer, unpack_buffer;

static const void *vbo_at(u32 name, const void *p) {
    if (name && name < MAX_BUFFERS && vbos[name].data) return vbos[name].data + (u32)p;
    return p;
}
static const void *vbo_array(const void *p) { return vbo_at(array_buffer, p); }
static const void *vbo_index(const void *p) { return vbo_at(element_buffer, p); }

/* Longueur d'une chaîne C (noms passés à glGetUniformLocationARB…). */
static u32 cstrlen(const char *s) { u32 n = 0; while (s[n]) n++; return n; }

#include "gl_gen.c"

/* --- glShaderSourceARB : morceaux réunis en un seul texte, envoyé dans la commande -------------------------------
 * (length nul ou longueur négative : chaîne terminée par un zéro). */
static void glapi shader_source(GLhandleARB shader, GLsizei count, const GLchar **string, const GLint *length) {
    u32 total = 0;
    for (GLsizei i = 0; i < count; i++)
        if (string[i]) total += length && length[i] >= 0 ? (u32)length[i] : cstrlen(string[i]);
    char *text = HeapAlloc(GetProcessHeap(), 0, total + 1);
    if (!text) return;
    u32 at = 0;
    for (GLsizei i = 0; i < count; i++) {
        if (!string[i]) continue;
        u32 n = length && length[i] >= 0 ? (u32)length[i] : cstrlen(string[i]);
        memcpy(text + at, string[i], n);
        at += n;
    }
    text[at] = 0;
    glShaderSourceBARE86(shader, (GLsizei)total, text);
    HeapFree(GetProcessHeap(), 0, text);
}

/* --- glArrayElement : synchrone, sauf tableaux verrouillés ------------ */
static int locked;
GLAPI void glapi glArrayElement(GLint i) {
    cmd(OP_glArrayElement, 1)[0] = (u32)i;
    if (!locked) flush();
}

/* --- Images copiées dans le tampon -------------------------------------
 * Les envois d'images (textures surtout : Quake II met à jour ses lightmaps
 * surface par surface) partent avec leurs pixels, sans attendre l'hôte. La
 * DLL suit pour cela l'état de déballage (glPixelStore, glPush/PopClient-
 * Attrib) afin de calculer la taille lue ; l'hôte, dans le même état, lit
 * les pixels au même endroit. Au-delà de INLINE_MAX, appel synchrone.
 */
#define INLINE_MAX (1u << 20)
#define GL_CLIENT_PIXEL_STORE_BIT 1u
enum { ROW_LENGTH, SKIP_ROWS, SKIP_PIXELS, ALIGNMENT };
static GLint unpack[4] = {0, 0, 0, 4};
#define GL_CLIENT_VERTEX_ARRAY_BIT 2u
static struct { GLbitfield mask; GLint unpack[4]; u32 array_buffer, element_buffer; } client_stack[16];
static u32 client_depth;

GLAPI void glapi glPixelStorei(GLenum pname, GLint param) {
    if (pname >= 0x0CF2 && pname <= 0x0CF5) unpack[pname - 0x0CF2] = param;
    u32 *p = cmd(OP_glPixelStorei, 2);
    p[0] = pname; p[1] = (u32)param;
}
GLAPI void glapi glPixelStoref(GLenum pname, GLfloat param) { glPixelStorei(pname, (GLint)param); }
GLAPI void glapi glPushClientAttrib(GLbitfield mask) {
    if (client_depth < 16) {
        client_stack[client_depth].mask = mask;
        memcpy(client_stack[client_depth].unpack, unpack, sizeof unpack);
        client_stack[client_depth].array_buffer = array_buffer;
        client_stack[client_depth].element_buffer = element_buffer;
        client_depth++;
    }
    cmd(OP_glPushClientAttrib, 1)[0] = mask;
}
GLAPI void glapi glPopClientAttrib(void) {
    if (client_depth) {
        client_depth--;
        if (client_stack[client_depth].mask & GL_CLIENT_PIXEL_STORE_BIT)
            memcpy(unpack, client_stack[client_depth].unpack, sizeof unpack);
        if (client_stack[client_depth].mask & GL_CLIENT_VERTEX_ARRAY_BIT) {
            array_buffer = client_stack[client_depth].array_buffer;
            element_buffer = client_stack[client_depth].element_buffer;
        }
    }
    cmd(OP_glPopClientAttrib, 0);
}

static u32 type_size(GLenum type) {
    switch (type) {
    case 0x1400: case 0x1401: return 1;
    case 0x1402: case 0x1403: return 2;
    default: return 4;
    }
}

/* Octets lus pour une image (même calcul que image_bytes de l'hôte). */
static u32 image_bytes(GLsizei w, GLsizei h, GLenum format, GLenum type) {
    if (w <= 0 || h <= 0) return 0;
    u32 row_len = unpack[ROW_LENGTH] > 0 ? (u32)unpack[ROW_LENGTH] : (u32)w;
    u32 skip_rows = unpack[SKIP_ROWS] > 0 ? (u32)unpack[SKIP_ROWS] : 0;
    u32 skip_pixels = unpack[SKIP_PIXELS] > 0 ? (u32)unpack[SKIP_PIXELS] : 0;
    u32 align = unpack[ALIGNMENT] > 0 ? (u32)unpack[ALIGNMENT] : 1;
    if (type == 0x1A00) {
        u32 stride = ((row_len + 7) / 8 + align - 1) / align * align;
        return (skip_rows + (u32)h - 1) * stride + (skip_pixels + (u32)w + 7) / 8;
    }
    u32 comps, size;
    switch (format) {
    case 0x1907: case 0x80E0: comps = 3; break;
    case 0x190A: comps = 2; break;
    case 0x1900: case 0x1901: case 0x1902: case 0x1903: case 0x1904:
    case 0x1905: case 0x1906: case 0x1909: comps = 1; break;
    default: comps = 4;
    }
    switch (type) {
    case 0x8032: case 0x8362: comps = 1; size = 1; break;
    case 0x8033: case 0x8034: case 0x8363: case 0x8364: case 0x8365: case 0x8366: comps = 1; size = 2; break;
    case 0x8035: case 0x8036: case 0x8367: case 0x8368: case 0x84FA: comps = 1; size = 4; break;
    default: size = type_size(type);
    }
    u32 group = comps * size, row = row_len * group;
    u32 stride = size >= align ? row : (row + align - 1) / align * align;
    return (skip_rows + (u32)h - 1) * stride + (skip_pixels + (u32)w) * group;
}

/* Range l'appel `op` (arguments `a`, pixels en dernier) avec ses pixels ;
 * faux si l'image est trop grande (l'appelant passe alors en synchrone). */
static int send_image(u32 op, const u32 *a, u32 nargs, const void *pixels, u32 bytes) {
    if (!pixels) bytes = 0;
    if (bytes > INLINE_MAX) return 0;
    u32 *p = cmd(OP_INLINE, 2 + nargs + (bytes + 3) / 4);
    p[0] = op; p[1] = nargs;
    for (u32 i = 0; i < nargs; i++) p[2 + i] = a[i];
    vcopy(p + 2 + nargs, pixels, bytes);
    return 1;
}
static void send_sync(u32 op, const u32 *a, u32 nargs, const void *pixels) {
    u32 *p = cmd(op, nargs + 1);
    for (u32 i = 0; i < nargs; i++) p[i] = a[i];
    p[nargs] = (u32)pixels;
    flush();
}
#define IMAGE(op, n, px, bytes) do { if (!send_image(op, a, n, px, bytes)) send_sync(op, a, n, px); } while (0)

GLAPI void glapi glTexImage1D(GLenum target, GLint level, GLint internal, GLsizei w, GLint border, GLenum format, GLenum type, const GLvoid *pixels) {
    u32 a[] = {target, (u32)level, (u32)internal, (u32)w, (u32)border, format, type};
    IMAGE(OP_glTexImage1D, 7, pixels, image_bytes(w, 1, format, type));
}
GLAPI void glapi glTexImage2D(GLenum target, GLint level, GLint internal, GLsizei w, GLsizei h, GLint border, GLenum format, GLenum type, const GLvoid *pixels) {
    u32 a[] = {target, (u32)level, (u32)internal, (u32)w, (u32)h, (u32)border, format, type};
    IMAGE(OP_glTexImage2D, 8, pixels, image_bytes(w, h, format, type));
}
GLAPI void glapi glTexSubImage1D(GLenum target, GLint level, GLint x, GLsizei w, GLenum format, GLenum type, const GLvoid *pixels) {
    u32 a[] = {target, (u32)level, (u32)x, (u32)w, format, type};
    IMAGE(OP_glTexSubImage1D, 6, pixels, image_bytes(w, 1, format, type));
}
GLAPI void glapi glTexSubImage2D(GLenum target, GLint level, GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, GLenum type, const GLvoid *pixels) {
    u32 a[] = {target, (u32)level, (u32)x, (u32)y, (u32)w, (u32)h, format, type};
    IMAGE(OP_glTexSubImage2D, 8, pixels, image_bytes(w, h, format, type));
}
GLAPI void glapi glDrawPixels(GLsizei w, GLsizei h, GLenum format, GLenum type, const GLvoid *pixels) {
    u32 a[] = {(u32)w, (u32)h, format, type};
    IMAGE(OP_glDrawPixels, 4, pixels, image_bytes(w, h, format, type));
}
GLAPI void glapi glBitmap(GLsizei w, GLsizei h, GLfloat xo, GLfloat yo, GLfloat xm, GLfloat ym, const GLubyte *bitmap) {
    u32 a[] = {(u32)w, (u32)h, fbits(xo), fbits(yo), fbits(xm), fbits(ym)};
    IMAGE(OP_glBitmap, 6, bitmap, image_bytes(w, h, 0x1900, 0x1A00));
}

/* --- glGetString : l'hôte écrit la chaîne dans un tampon de la DLL ----- */
static char strings[5][4096];

GLAPI const GLubyte *glapi glGetString(GLenum name) {
    /* GL_VENDOR…GL_EXTENSIONS, puis GL_SHADING_LANGUAGE_VERSION (8B8Ch) */
    if ((name < 0x1F00 || name > 0x1F03) && name != 0x8B8C) return 0;
    char *s = strings[name == 0x8B8C ? 4 : name - 0x1F00];
    u32 *p = cmd(OP_glGetString, 3);
    p[0] = name; p[1] = (u32)s; p[2] = sizeof strings[0];
    return flush() ? (const GLubyte *)s : 0;
}

/* --- WGL ---------------------------------------------------------------- */
typedef struct {
    unsigned short nSize, nVersion;
    u32 dwFlags;
    u8 iPixelType, cColorBits, cRedBits, cRedShift, cGreenBits, cGreenShift,
       cBlueBits, cBlueShift, cAlphaBits, cAlphaShift, cAccumBits,
       cAccumRedBits, cAccumGreenBits, cAccumBlueBits, cAccumAlphaBits,
       cDepthBits, cStencilBits, cAuxBuffers, iLayerType, bReserved;
    u32 dwLayerMask, dwVisibleMask, dwDamageMask;
} PIXELFORMATDESCRIPTOR;

#define CONTEXT 0x0B86A001u   /* seul contexte (valeur arbitraire, non nulle) */
static void *current_dc;
static u32 current;
static u32 pixel_format;
static int swap_interval = 1;

/* Signale à l'hôte une fonction non faite (nommée sur son terminal). */
static void missing(const char *name) {
    u32 *p = cmd(OP_MISSING, 8);
    u32 i = 0;
    for (; i < 31 && name[i]; i++) ((u8 *)p)[i] = (u8)name[i];
    for (; i < 32; i++) ((u8 *)p)[i] = 0;
    flush();
}

/* Un seul format : RGBA 32 bits, double tampon, profondeur 24, stencil 8,
 * accéléré (sans PFD_GENERIC_FORMAT : Quake II refuse un rendu logiciel). */
static void describe(PIXELFORMATDESCRIPTOR *d) {
    memset(d, 0, sizeof *d);
    d->nSize = sizeof *d;
    d->nVersion = 1;
    d->dwFlags = 0x4 | 0x20 | 0x1;   /* DRAW_TO_WINDOW, SUPPORT_OPENGL, DOUBLEBUFFER */
    d->cColorBits = 32;
    d->cRedBits = 8; d->cRedShift = 16;
    d->cGreenBits = 8; d->cGreenShift = 8;
    d->cBlueBits = 8; d->cBlueShift = 0;
    d->cAlphaBits = 8; d->cAlphaShift = 24;
    d->cDepthBits = 24;
    d->cStencilBits = 8;
}

GLAPI int glapi wglChoosePixelFormat(void *dc, const PIXELFORMATDESCRIPTOR *want) { (void)dc; (void)want; return 1; }
GLAPI int glapi wglDescribePixelFormat(void *dc, int format, u32 size, PIXELFORMATDESCRIPTOR *d) {
    (void)dc;
    if (d && format == 1 && size >= sizeof *d) describe(d);
    return 1;
}
GLAPI int glapi wglSetPixelFormat(void *dc, int format, const PIXELFORMATDESCRIPTOR *d) {
    (void)dc; (void)d;
    pixel_format = (u32)format;
    return format == 1;
}
GLAPI int glapi wglGetPixelFormat(void *dc) { (void)dc; return pixel_format ? (int)pixel_format : 1; }

/* Contextes : un seul contexte OpenGL chez l'hôte, mais un identifiant par wglCreateContext, transmis à
 * wglMakeCurrent : l'hôte garde pour chacun les tampons de dessin et de lecture et les FBO liés (wined3d crée
 * plusieurs contextes et suppose que chacun garde son état ; un contexte neuf : FBO 0, tampons arrière). */
#define MAX_CONTEXTS 256u
static u32 contexts;
static int valid_context(u32 rc) { return rc >= CONTEXT && rc < CONTEXT + contexts; }
GLAPI u32 glapi wglCreateContext(void *dc) { (void)dc; return contexts < MAX_CONTEXTS ? CONTEXT + contexts++ : CONTEXT + MAX_CONTEXTS - 1; }
GLAPI u32 glapi wglCreateLayerContext(void *dc, int layer) { return layer == 0 ? wglCreateContext(dc) : 0; }
GLAPI int glapi wglDeleteContext(u32 rc) {
    if (!valid_context(rc)) return 0;
    if (current && current == rc) {
        cmd(OP_MAKE_CURRENT, 1)[0] = 0;
        flush();
        current = 0;
        current_dc = 0;
    }
    return 1;
}
/* Zone cliente de la fenêtre du DC : le FBO de l'hôte en prend la taille (une démo en fenêtre rend dans sa
 * fenêtre, pas dans tout l'écran ; en plein écran, la fenêtre fait l'écran). 0 si inconnue. */
typedef struct { int left, top, right, bottom; } RECT32;
__declspec(dllimport) void *__stdcall WindowFromDC(void *dc);
__declspec(dllimport) int __stdcall GetClientRect(void *wnd, RECT32 *r);
static u32 dc_size(void *dc) {
    RECT32 r;
    void *w = dc ? WindowFromDC(dc) : 0;
    if (!w || !GetClientRect(w, &r) || r.right <= r.left || r.bottom <= r.top) return 0;
    return (u32)(r.right - r.left) | (u32)(r.bottom - r.top) << 16;
}

GLAPI int glapi wglMakeCurrent(void *dc, u32 rc) {
    if (rc && !valid_context(rc)) return 0;
    /* identifiant du contexte (l'hôte garde par contexte les tampons et les FBO liés), taille de la fenêtre */
    u32 *mc = cmd(OP_MAKE_CURRENT, 2);
    mc[0] = rc;
    mc[1] = rc ? dc_size(dc) : 0;
    u32 ok = flush();
    if (rc && !ok) return 0;
    current = rc;
    current_dc = rc ? dc : 0;
    return 1;
}
GLAPI u32 glapi wglGetCurrentContext(void) { return current; }
GLAPI void *glapi wglGetCurrentDC(void) { return current_dc; }
GLAPI int glapi wglCopyContext(u32 src, u32 dst, u32 mask) { (void)src; (void)dst; (void)mask; return 1; }
GLAPI int glapi wglShareLists(u32 a, u32 b) { (void)a; (void)b; return 1; }

GLAPI int glapi wglSwapBuffers(void *dc) {
    u32 *p = cmd(OP_SWAP, 2);
    p[0] = (u32)swap_interval;
    p[1] = dc_size(dc);   /* fenêtre redimensionnée depuis wglMakeCurrent */
    flush();
    return 1;
}
GLAPI int glapi wglSwapLayerBuffers(void *dc, u32 planes) { (void)planes; return wglSwapBuffers(dc); }

/* WGL_EXT_swap_control. */
static int glapi wglSwapIntervalEXT(int interval) { swap_interval = interval < 0 ? 0 : interval; return 1; }
static int glapi wglGetSwapIntervalEXT(void) { return swap_interval; }

/* WGL_ARB_extensions_string et sa variante EXT (wireframe_v appelle la première sans vérifier l'adresse). */
static const char wgl_extensions[] = "WGL_ARB_extensions_string WGL_EXT_extensions_string WGL_EXT_swap_control ";
static const char *glapi wglGetExtensionsStringARB(void *dc) { (void)dc; return wgl_extensions; }
static const char *glapi wglGetExtensionsStringEXT(void) { return wgl_extensions; }

/* GL_NV_vertex_array_range : annoncée, car kraah (GeForce exigée) appelle wglAllocateMemoryNV dans tous les
 * cas. Mémoire ordinaire, alignée sur 32 octets ; l'hôte lit les tableaux à chaque dessin : rien
 * à déclarer ni à vider. */
static void *glapi wglAllocateMemoryNV(GLsizei size, GLfloat read, GLfloat write, GLfloat priority) {
    (void)read; (void)write; (void)priority;
    if (size <= 0 || size > 0x7FFFFF00) return 0;
    u8 *raw = HeapAlloc(GetProcessHeap(), 0, (u32)size + 36);
    if (!raw) return 0;
    u32 *p = (u32 *)(((u32)raw + 35) & ~31u);
    p[-1] = (u32)raw;
    return p;
}
static void glapi wglFreeMemoryNV(void *p) { if (p) HeapFree(GetProcessHeap(), 0, (void *)((u32 *)p)[-1]); }
static void glapi glVertexArrayRangeNV(GLsizei length, const GLvoid *p) { (void)length; (void)p; }
static void glapi glFlushVertexArrayRangeNV(void) {}

static int streq(const char *a, const char *b) {
    while (*a && *a == *b) a++, b++;
    return *a == *b;
}

/* --- GL_ARB_multitexture et GL_SGIS_multitexture --------------------- */
#define GL_TEXTURE0_ARB 0x84C0u
#define GL_TEXTURE0_SGIS 0x835Eu

static void glapi glActiveTextureARB(GLenum unit) { cmd(OP_ACTIVE_TEXTURE, 1)[0] = unit; }
static void glapi glClientActiveTextureARB(GLenum unit) { cmd(OP_CLIENT_ACTIVE_TEXTURE, 1)[0] = unit; }
static void mtc(GLenum unit, float s, float t, float r, float q) {
    u32 *p = cmd(OP_MULTI_TEXCOORD, 5);
    p[0] = unit; p[1] = fbits(s); p[2] = fbits(t); p[3] = fbits(r); p[4] = fbits(q);
}
/* Les quatre types (d, f, i, s), en valeurs et en vecteurs, pour 1 à 4
 * coordonnées ; les absentes valent 0 (t, r) et 1 (q). */
#define MTC(T, ty) \
    static void glapi glMultiTexCoord1##T##ARB(GLenum u, ty s) { mtc(u, (float)s, 0, 0, 1); } \
    static void glapi glMultiTexCoord2##T##ARB(GLenum u, ty s, ty t) { mtc(u, (float)s, (float)t, 0, 1); } \
    static void glapi glMultiTexCoord3##T##ARB(GLenum u, ty s, ty t, ty r) { mtc(u, (float)s, (float)t, (float)r, 1); } \
    static void glapi glMultiTexCoord4##T##ARB(GLenum u, ty s, ty t, ty r, ty q) { mtc(u, (float)s, (float)t, (float)r, (float)q); } \
    static void glapi glMultiTexCoord1##T##vARB(GLenum u, const ty *v) { mtc(u, (float)v[0], 0, 0, 1); } \
    static void glapi glMultiTexCoord2##T##vARB(GLenum u, const ty *v) { mtc(u, (float)v[0], (float)v[1], 0, 1); } \
    static void glapi glMultiTexCoord3##T##vARB(GLenum u, const ty *v) { mtc(u, (float)v[0], (float)v[1], (float)v[2], 1); } \
    static void glapi glMultiTexCoord4##T##vARB(GLenum u, const ty *v) { mtc(u, (float)v[0], (float)v[1], (float)v[2], (float)v[3]); }
MTC(d, GLdouble)
MTC(f, GLfloat)
MTC(i, GLint)
MTC(s, GLshort)

/* SGIS : une seule unité choisie pour les deux usages (état et tableaux). */
static void glapi glSelectTextureSGIS(GLenum target) {
    GLenum unit = GL_TEXTURE0_ARB + (target - GL_TEXTURE0_SGIS);
    glActiveTextureARB(unit);
    glClientActiveTextureARB(unit);
}
static void glapi glMTexCoord2fSGIS(GLenum target, GLfloat s, GLfloat t) {
    mtc(GL_TEXTURE0_ARB + (target - GL_TEXTURE0_SGIS), s, t, 0, 1);
}
static void glapi glMTexCoord2fvSGIS(GLenum target, const GLfloat *v) { glMTexCoord2fSGIS(target, v[0], v[1]); }

/* --- GL_EXT_secondary_color : les types absents de glext.txt, ramenés à des réels (entiers : c/(2^n - 1) sans
 * signe, (2c + 1)/(2^n - 1) avec signe). */
#define SEC(T, ty, conv) \
    static void glapi glSecondaryColor3##T##EXT(ty r, ty g, ty b) { glSecondaryColor3fEXT(conv(r), conv(g), conv(b)); } \
    static void glapi glSecondaryColor3##T##vEXT(const ty *v) { glSecondaryColor3fEXT(conv(v[0]), conv(v[1]), conv(v[2])); }
#define SEC_D(c) ((float)(c))
#define SEC_B(c) ((2.0f * (float)(c) + 1.0f) / 255.0f)
#define SEC_S(c) ((2.0f * (float)(c) + 1.0f) / 65535.0f)
#define SEC_I(c) ((float)((2.0 * (double)(c) + 1.0) / 4294967295.0))
#define SEC_US(c) ((float)(c) / 65535.0f)
#define SEC_UI(c) ((float)((double)(c) / 4294967295.0))
SEC(d, GLdouble, SEC_D)
SEC(b, signed char, SEC_B)
SEC(s, GLshort, SEC_S)
SEC(i, GLint, SEC_I)
SEC(us, unsigned short, SEC_US)
SEC(ui, GLuint, SEC_UI)

/* --- GL_EXT_point_parameters ------------------------------------------- */
static void glapi glPointParameterfEXT(GLenum pname, GLfloat v) {
    u32 *p = cmd(OP_POINT_PARAMETER, 4);
    p[0] = pname; p[1] = fbits(v); p[2] = 0; p[3] = 0;
}
static void glapi glPointParameterfvEXT(GLenum pname, const GLfloat *v) {
    u32 *p = cmd(OP_POINT_PARAMETER, 4);
    /* GL_DISTANCE_ATTENUATION_EXT (8129h) : trois valeurs ; sinon une. */
    p[0] = pname; p[1] = fbits(v[0]);
    p[2] = pname == 0x8129 ? fbits(v[1]) : 0;
    p[3] = pname == 0x8129 ? fbits(v[2]) : 0;
}

/* --- GL_EXT_compiled_vertex_array : l'hôte copie une fois les éléments
 * verrouillés ; tant que le verrou tient, glArrayElement n'attend plus
 * l'hôte (Quake II dessine ainsi ses modèles, un appel par sommet). */
static void glapi glLockArraysEXT(GLint first, GLsizei count) {
    u32 *p = cmd(OP_LOCK_ARRAYS, 2);
    p[0] = (u32)first; p[1] = (u32)count;
    flush();
    locked = 1;
}
static void glapi glUnlockArraysEXT(void) { cmd(OP_UNLOCK_ARRAYS, 0); locked = 0; }

/* --- GL_ARB_vertex_buffer_object (voir vbo_at plus haut) ------------- */
#define GL_ARRAY_BUFFER 0x8892u
#define GL_ELEMENT_ARRAY_BUFFER 0x8893u
#define GL_PIXEL_PACK_BUFFER 0x88EBu
#define GL_PIXEL_UNPACK_BUFFER 0x88ECu
#define GL_INVALID_ENUM 0x0500u
#define GL_INVALID_VALUE 0x0501u
#define GL_INVALID_OPERATION 0x0502u
#define GL_OUT_OF_MEMORY 0x0505u
static u32 vbo_error;   /* rendue (une fois) par glGetError avant celle de l'hôte */

static u32 *binding(GLenum target) {
    switch (target) {
    case GL_ARRAY_BUFFER: return &array_buffer;
    case GL_ELEMENT_ARRAY_BUFFER: return &element_buffer;
    case GL_PIXEL_PACK_BUFFER: return &pack_buffer;
    case GL_PIXEL_UNPACK_BUFFER: return &unpack_buffer;
    default: return 0;
    }
}
/* Tampon lié à `target`, ou 0 (erreur notée). */
static Vbo *bound(GLenum target) {
    u32 *b = binding(target);
    if (!b) { vbo_error = GL_INVALID_ENUM; return 0; }
    if (!*b) { vbo_error = GL_INVALID_OPERATION; return 0; }
    return &vbos[*b];
}

static void glapi glGenBuffersARB(GLsizei n, GLuint *names) {
    u32 k = 1;
    for (GLsizei i = 0; i < n; i++) {
        while (k < MAX_BUFFERS && vbos[k].used) k++;
        if (k == MAX_BUFFERS) { names[i] = 0; vbo_error = GL_OUT_OF_MEMORY; continue; }
        vbos[k].used = 1;
        names[i] = k++;
    }
}
static void glapi glDeleteBuffersARB(GLsizei n, const GLuint *names) {
    for (GLsizei i = 0; i < n; i++) {
        u32 b = names[i];
        if (!b || b >= MAX_BUFFERS) continue;
        if (vbos[b].data) HeapFree(GetProcessHeap(), 0, vbos[b].data);
        memset(&vbos[b], 0, sizeof vbos[b]);
        if (array_buffer == b) array_buffer = 0;
        if (element_buffer == b) element_buffer = 0;
        if (pack_buffer == b) pack_buffer = 0;
        if (unpack_buffer == b) unpack_buffer = 0;
    }
}
static GLboolean glapi glIsBufferARB(GLuint b) { return b && b < MAX_BUFFERS && vbos[b].used; }
static void glapi glBindBufferARB(GLenum target, GLuint b) {
    u32 *t = binding(target);
    if (!t) { vbo_error = GL_INVALID_ENUM; return; }
    if (b >= MAX_BUFFERS) { vbo_error = GL_INVALID_VALUE; return; }
    if (b) vbos[b].used = 1;   /* un nom non réservé par glGenBuffers est permis */
    *t = b;
}
static void glapi glBufferDataARB(GLenum target, GLsizei size, const GLvoid *data, GLenum usage) {
    Vbo *v = bound(target);
    if (!v) return;
    if (size < 0) { vbo_error = GL_INVALID_VALUE; return; }
    u32 n = (u32)size;
    if (n > v->cap || !v->data) {
        u32 cap = n ? n : 4;
        u8 *p = v->data ? HeapReAlloc(GetProcessHeap(), 0, v->data, cap) : HeapAlloc(GetProcessHeap(), 0, cap);
        if (!p) { vbo_error = GL_OUT_OF_MEMORY; return; }
        v->data = p;
        v->cap = cap;
    }
    v->size = n;
    v->usage = usage;
    v->mapped = 0;
    if (data) memcpy(v->data, data, n);
}
static void glapi glBufferSubDataARB(GLenum target, GLint offset, GLsizei size, const GLvoid *data) {
    Vbo *v = bound(target);
    if (!v) return;
    if (offset < 0 || size < 0 || (u32)offset + (u32)size > v->size) { vbo_error = GL_INVALID_VALUE; return; }
    if (data) memcpy(v->data + offset, data, (u32)size);
}
static void glapi glGetBufferSubDataARB(GLenum target, GLint offset, GLsizei size, GLvoid *data) {
    Vbo *v = bound(target);
    if (!v) return;
    if (offset < 0 || size < 0 || (u32)offset + (u32)size > v->size) { vbo_error = GL_INVALID_VALUE; return; }
    memcpy(data, v->data + offset, (u32)size);
}
static GLvoid *glapi glMapBufferARB(GLenum target, GLenum access) {
    Vbo *v = bound(target);
    if (!v) return 0;
    if (v->mapped) { vbo_error = GL_INVALID_OPERATION; return 0; }
    v->mapped = 1;
    v->access = access;
    return v->data;
}
static GLboolean glapi glUnmapBufferARB(GLenum target) {
    Vbo *v = bound(target);
    if (!v) return 0;
    if (!v->mapped) { vbo_error = GL_INVALID_OPERATION; return 0; }
    v->mapped = 0;
    return 1;
}
/* GL_ARB_map_buffer_range : la copie est la mémoire même, rien à vider. */
static GLvoid *glapi glMapBufferRange(GLenum target, GLint offset, GLsizei length, GLbitfield access) {
    Vbo *v = bound(target);
    if (!v) return 0;
    if (offset < 0 || length < 0 || (u32)offset + (u32)length > v->size || v->mapped) { vbo_error = GL_INVALID_VALUE; return 0; }
    v->mapped = 1;
    v->access = access;
    return v->data + offset;
}
static void glapi glFlushMappedBufferRange(GLenum target, GLint offset, GLsizei length) { (void)target; (void)offset; (void)length; }
static void glapi glGetBufferParameterivARB(GLenum target, GLenum pname, GLint *params) {
    Vbo *v = bound(target);
    if (!v) return;
    switch (pname) {
    case 0x8764: *params = (GLint)v->size; break;            /* GL_BUFFER_SIZE */
    case 0x8765: *params = (GLint)(v->usage ? v->usage : 0x88E4); break;   /* GL_BUFFER_USAGE (STATIC_DRAW) */
    case 0x88BB: *params = (GLint)(v->access ? v->access : 0x88BA); break; /* GL_BUFFER_ACCESS (READ_WRITE) */
    case 0x88BC: *params = v->mapped; break;                 /* GL_BUFFER_MAPPED */
    default: vbo_error = GL_INVALID_ENUM;
    }
}
static void glapi glGetBufferPointervARB(GLenum target, GLenum pname, GLvoid **params) {
    Vbo *v = bound(target);
    if (!v) return;
    if (pname == 0x88BD) *params = v->mapped ? v->data : 0;  /* GL_BUFFER_MAP_POINTER */
    else vbo_error = GL_INVALID_ENUM;
}

/* Liaisons des tampons : connues de la DLL seule. */
GLAPI void glapi glGetIntegerv(GLenum pname, GLint *params) {
    switch (pname) {
    case 0x8894: *params = (GLint)array_buffer; return;      /* GL_ARRAY_BUFFER_BINDING */
    case 0x8895: *params = (GLint)element_buffer; return;    /* GL_ELEMENT_ARRAY_BUFFER_BINDING */
    case 0x88ED: *params = (GLint)pack_buffer; return;       /* GL_PIXEL_PACK_BUFFER_BINDING */
    case 0x88EF: *params = (GLint)unpack_buffer; return;     /* GL_PIXEL_UNPACK_BUFFER_BINDING */
    case 0x8520: *params = 65535; return;                    /* GL_MAX_VERTEX_ARRAY_RANGE_ELEMENT_NV */
    }
    u32 *p = cmd(OP_glGetIntegerv, 2);
    p[0] = pname; p[1] = (u32)params;
    flush();
}

GLAPI GLenum glapi glGetError(void) {
    if (vbo_error) { GLenum e = vbo_error; vbo_error = 0; return e; }
    cmd(OP_glGetError, 0);
    return (GLenum)flush();
}

#define P(f) {#f, (void *)f}
#define VBO_P(f) P(f##ARB), {#f, (void *)f##ARB}
#define MTC_P(T) P(glMultiTexCoord1##T##ARB), P(glMultiTexCoord2##T##ARB), P(glMultiTexCoord3##T##ARB), \
    P(glMultiTexCoord4##T##ARB), P(glMultiTexCoord1##T##vARB), P(glMultiTexCoord2##T##vARB), \
    P(glMultiTexCoord3##T##vARB), P(glMultiTexCoord4##T##vARB)
#define SEC_P(T) P(glSecondaryColor3##T##EXT), P(glSecondaryColor3##T##vEXT), \
    {"glSecondaryColor3" #T, (void *)glSecondaryColor3##T##EXT}, {"glSecondaryColor3" #T "v", (void *)glSecondaryColor3##T##vEXT}
static const struct { const char *name; void *fn; } procs[] = {
    P(wglGetExtensionsStringARB), P(wglGetExtensionsStringEXT),
    P(wglAllocateMemoryNV), P(wglFreeMemoryNV), P(glVertexArrayRangeNV), P(glFlushVertexArrayRangeNV),
    SEC_P(d), SEC_P(b), SEC_P(s), SEC_P(i), SEC_P(us), SEC_P(ui),
    P(wglSwapIntervalEXT), P(wglGetSwapIntervalEXT),
    P(glActiveTextureARB), P(glClientActiveTextureARB),
    MTC_P(d), MTC_P(f), MTC_P(i), MTC_P(s),
    P(glSelectTextureSGIS), P(glMTexCoord2fSGIS), P(glMTexCoord2fvSGIS),
    P(glPointParameterfEXT), P(glPointParameterfvEXT),
    P(glLockArraysEXT), P(glUnlockArraysEXT),
    VBO_P(glGenBuffers), VBO_P(glDeleteBuffers), VBO_P(glIsBuffer), VBO_P(glBindBuffer),
    VBO_P(glBufferData), VBO_P(glBufferSubData), VBO_P(glGetBufferSubData),
    VBO_P(glMapBuffer), VBO_P(glUnmapBuffer), VBO_P(glGetBufferParameteriv), VBO_P(glGetBufferPointerv),
    P(glMapBufferRange), P(glFlushMappedBufferRange),
    {"glShaderSourceARB", (void *)shader_source}, {"glShaderSource", (void *)shader_source},
};

GLAPI void *glapi wglGetProcAddress(const char *name) {
    if (!name) return 0;
    for (u32 i = 0; i < sizeof procs / sizeof procs[0]; i++)
        if (streq(name, procs[i].name)) return procs[i].fn;
    /* fonctions d'extension générées (glext.txt) */
    for (u32 i = 0; i < sizeof ext_procs / sizeof ext_procs[0]; i++)
        if (streq(name, ext_procs[i].name)) return ext_procs[i].fn;
    missing(name);   /* nommée sur le terminal de l'hôte (une fois) */
    return 0;
}
GLAPI void *glapi wglGetDefaultProcAddress(const char *name) { return wglGetProcAddress(name); }

/* Plans de recouvrement et polices : absents. */
GLAPI int glapi wglDescribeLayerPlane(void *dc, int f, int l, u32 n, void *d) { (void)dc; (void)f; (void)l; (void)n; (void)d; return 0; }
GLAPI int glapi wglGetLayerPaletteEntries(void *dc, int l, int s, int n, void *c) { (void)dc; (void)l; (void)s; (void)n; (void)c; return 0; }
GLAPI int glapi wglSetLayerPaletteEntries(void *dc, int l, int s, int n, const void *c) { (void)dc; (void)l; (void)s; (void)n; (void)c; return 0; }
GLAPI int glapi wglRealizeLayerPalette(void *dc, int l, int r) { (void)dc; (void)l; (void)r; return 0; }
/* Listes d'affichage de caractères (un glBitmap chacune), faites par l'hôte avec sa police 8x16 : la police du DC
 * n'est pas lue (HX ne rend pas les glyphes). */
static int use_font_bitmaps(u32 first, u32 count, u32 base) {
    u32 *p = cmd(OP_USE_FONT_BITMAPS, 3);
    p[0] = first; p[1] = count; p[2] = base;
    flush();
    return 1;
}
GLAPI int glapi wglUseFontBitmapsA(void *dc, u32 a, u32 b, u32 c) { (void)dc; return use_font_bitmaps(a, b, c); }
GLAPI int glapi wglUseFontBitmapsW(void *dc, u32 a, u32 b, u32 c) { (void)dc; return use_font_bitmaps(a, b, c); }
/* Caractères en volume : même police 8x16, un pavé par suite de points (listes faites par l'hôte). Unité : la hauteur
 * d'un caractère ; chasse 0,5. `metrics` : un GLYPHMETRICSFLOAT (6 réels) par caractère. */
static int use_font_outlines(u32 first, u32 count, u32 base, float extrusion, int format, float *metrics) {
    u32 *p = cmd(OP_USE_FONT_OUTLINES, 5);
    p[0] = first; p[1] = count; p[2] = base; p[3] = fbits(extrusion); p[4] = (u32)format;
    flush();
    for (u32 i = 0; metrics && i < count; i++, metrics += 6) {
        metrics[0] = 0.5f; metrics[1] = 1.0f;    /* boîte */
        metrics[2] = 0.0f; metrics[3] = 0.75f;   /* coin haut gauche */
        metrics[4] = 0.5f; metrics[5] = 0.0f;    /* avance */
    }
    return 1;
}
GLAPI int glapi wglUseFontOutlinesA(void *dc, u32 a, u32 b, u32 c, float deviation, float e, int f, void *g) {
    (void)dc; (void)deviation; return use_font_outlines(a, b, c, e, f, g);
}
GLAPI int glapi wglUseFontOutlinesW(void *dc, u32 a, u32 b, u32 c, float deviation, float e, int f, void *g) {
    (void)dc; (void)deviation; return use_font_outlines(a, b, c, e, f, g);
}
