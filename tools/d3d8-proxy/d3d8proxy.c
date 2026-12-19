#include <windows.h>
#include <stdarg.h>
typedef unsigned long U;
static HANDLE LG;
static void lp(const char *fmt, ...) { char b[600]; DWORD n; va_list a; va_start(a, fmt); n = wvsprintfA(b, fmt, a); va_end(a); if (!LG) LG = CreateFileA("d3dproxy.log", GENERIC_WRITE, FILE_SHARE_READ, 0, CREATE_ALWAYS, 0, 0); WriteFile(LG, b, n, &n, 0); FlushFileBuffers(LG); }
typedef struct { void **vt; } Obj;
static Obj *real;
static void **rv(void) { return real->vt; }
#define R(i) ((void *)rv()[i])
typedef long (__stdcall *F0)(void *);
static long __stdcall qi(Obj *t, void *a, void **b) { long r = ((long (__stdcall *)(void *, void *, void **))R(0))(real, a, b); lp("QueryInterface -> %lx\n", r); return r; }
static U __stdcall addref(Obj *t) { return ((U (__stdcall *)(void *))R(1))(real); }
static U __stdcall rel(Obj *t) { U r = ((U (__stdcall *)(void *))R(2))(real); lp("Release -> %lu\n", r); return r; }
static long __stdcall reg(Obj *t, U a) { long r = ((long (__stdcall *)(void *, U))R(3))(real, a); lp("RegisterSoftwareDevice -> %lx\n", r); return r; }
static U __stdcall cnt(Obj *t) { U r = ((U (__stdcall *)(void *))R(4))(real); lp("GetAdapterCount -> %lu\n", r); return r; }
static long __stdcall ident(Obj *t, U a, U b, void *c) { long r = ((long (__stdcall *)(void *, U, U, void *))R(5))(real, a, b, c); lp("GetAdapterIdentifier %lu %lx -> %lx\n", a, b, r); return r; }
static U __stdcall mcnt(Obj *t, U a) { U r = ((U (__stdcall *)(void *, U))R(6))(real, a); lp("GetAdapterModeCount %lu -> %lu\n", a, r); return r; }
static long __stdcall enm(Obj *t, U a, U b, U *c) { if (a == 0 && b == 0) lp("Enum ret addr %lx\n", (U)__builtin_return_address(0)); long r = ((long (__stdcall *)(void *, U, U, U *))R(7))(real, a, b, c); lp("EnumAdapterModes %lu %lu -> %lx (%lux%lu @%lu fmt %lu)\n", a, b, r, c[0], c[1], c[2], c[3]); return r; }
static long __stdcall dm(Obj *t, U a, U *c) { long r = ((long (__stdcall *)(void *, U, U *))R(8))(real, a, c); lp("GetAdapterDisplayMode %lu -> %lx (%lux%lu fmt %lu)\n", a, r, c[0], c[1], c[3]); return r; }
static long __stdcall cdt(Obj *t, U a, U b, U c, U d, U e) { long r = ((long (__stdcall *)(void *, U, U, U, U, U))R(9))(real, a, b, c, d, e); lp("CheckDeviceType %lu type %lu disp %lu bb %lu win %lu -> %lx\n", a, b, c, d, e, r); return r; }
static long __stdcall cdf(Obj *t, U a, U b, U c, U d, U e, U f) { long r = ((long (__stdcall *)(void *, U, U, U, U, U, U))R(10))(real, a, b, c, d, e, f); lp("CheckDeviceFormat %lu type %lu adapterfmt %lu usage %lx rtype %lu fmt %lu -> %lx\n", a, b, c, d, e, f, r); return r; }
static long __stdcall cms(Obj *t, U a, U b, U c, U d, U e) { long r = ((long (__stdcall *)(void *, U, U, U, U, U))R(11))(real, a, b, c, d, e); lp("CheckDeviceMultiSampleType %lu %lu fmt %lu win %lu ms %lu -> %lx\n", a, b, c, d, e, r); return r; }
static long __stdcall cds(Obj *t, U a, U b, U c, U d, U e) { long r = ((long (__stdcall *)(void *, U, U, U, U, U))R(12))(real, a, b, c, d, e); lp("CheckDepthStencilMatch %lu %lu adapterfmt %lu rt %lu ds %lu -> %lx\n", a, b, c, d, e, r); return r; }
static long __stdcall caps(Obj *t, U a, U b, void *c) { long r = ((long (__stdcall *)(void *, U, U, void *))R(13))(real, a, b, c); lp("GetDeviceCaps %lu %lu -> %lx\n", a, b, r); return r; }
static void *__stdcall mon(Obj *t, U a) { void *r = ((void *(__stdcall *)(void *, U))R(14))(real, a); lp("GetAdapterMonitor %lu\n", a); return r; }
static void dump(void) {
    HANDLE o = CreateFileA("exe.dump", GENERIC_WRITE, 0, 0, CREATE_ALWAYS, 0, 0); DWORD n;
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)((char *)0x400000 + ((IMAGE_DOS_HEADER *)0x400000)->e_lfanew);
    WriteFile(o, (void *)0x400000, nt->OptionalHeader.SizeOfImage, &n, 0); CloseHandle(o);
}

typedef long (__stdcall *FN)();
#define MAXO 64
static void *orig_dev[40] = {(void*)1}, *orig_tex[24] = {(void*)1}, *orig_surf[16] = {(void*)1};
static void patch(void **vt, int idx, void *nf, void **save, int *done) {
    DWORD old;
    if (done[idx]) return;
    if (idx) done[idx] = 1; save[idx] = vt[idx];
    VirtualProtect(&vt[idx], 4, PAGE_READWRITE, &old); vt[idx] = nf; VirtualProtect(&vt[idx], 4, old, &old);
}
static int dd[40] = {1}, td[24] = {1}, sd[16] = {1};
/* surface */
static long __stdcall s_lock(void *s, U *lr, void *rc, U fl) { long r = ((long (__stdcall *)(void *, U *, void *, U))orig_surf[9])(s, lr, rc, fl); { long *q = (long *)rc; if (rc) lp("Surface %08lx LockRect rect=%ld,%ld,%ld,%ld flags=%lx -> %lx\n", (U)s, q[0], q[1], q[2], q[3], fl, r); else lp("Surface %08lx LockRect rect=NULL flags=%lx -> %lx\n", (U)s, fl, r); } return r; }
static long __stdcall s_unlock(void *s) { long r = ((long (__stdcall *)(void *))orig_surf[10])(s); lp("Surface %08lx UnlockRect -> %lx\n", (U)s, r); return r; }
static void *surfpatch_vt;
static void patch_surf(void *s) { if (!s) return; void **vt = *(void ***)s; if (!sd[9]) { patch(vt, 9, s_lock, orig_surf, sd); patch(vt, 10, s_unlock, orig_surf, sd); } }
static void descs(const char *w, void *s) { U d[8]; void **vt = *(void ***)s; long r = ((long (__stdcall *)(void *, U *))vt[8])(s, d); lp("   %s desc: fmt %lu type %lu usage %lx pool %lu size %lu ms %lu %lux%lu -> %lx\n", w, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], r); }
/* texture */
static long __stdcall t_lock(void *t, U lvl, U *lr, void *rc, U fl) { long r = ((long (__stdcall *)(void *, U, U *, void *, U))orig_tex[16])(t, lvl, lr, rc, fl); lp("Texture %08lx LockRect lvl %lu flags=%lx -> %lx\n", (U)t, lvl, fl, r); return r; }
static long __stdcall t_gsl(void *t, U lvl, void **s) { long r = ((long (__stdcall *)(void *, U, void **))orig_tex[15])(t, lvl, s); lp("Texture %08lx GetSurfaceLevel %lu -> %lx %08lx\n", (U)t, lvl, r, r == 0 ? (U)*s : 0); if (r == 0) { patch_surf(*s); descs("surf", *s); } return r; }
static void patch_tex(void *t) { void **vt = *(void ***)t; patch(vt, 16, t_lock, orig_tex, td); patch(vt, 15, t_gsl, orig_tex, td); }
/* device */
static long __stdcall d_ctex(void *d, U w, U h, U lv, U us, U fm, U pl, void **t) { long r = ((long (__stdcall *)(void *, U, U, U, U, U, U, void **))orig_dev[20])(d, w, h, lv, us, fm, pl, t); lp("CreateTexture %lux%lu levels %lu usage %lx fmt %lu pool %lu -> %lx %08lx\n", w, h, lv, us, fm, pl, r, r == 0 ? (U)*t : 0); if (r == 0) patch_tex(*t); return r; }
static long __stdcall d_crt(void *d, U w, U h, U fm, U ms, U lk, void **s) { long r = ((long (__stdcall *)(void *, U, U, U, U, U, void **))orig_dev[25])(d, w, h, fm, ms, lk, s); lp("CreateRenderTarget %lux%lu fmt %lu ms %lu lockable %lu -> %lx %08lx\n", w, h, fm, ms, lk, r, r == 0 ? (U)*s : 0); if (r == 0) patch_surf(*s); return r; }
static long __stdcall d_cds(void *d, U w, U h, U fm, U ms, void **s) { long r = ((long (__stdcall *)(void *, U, U, U, U, void **))orig_dev[26])(d, w, h, fm, ms, s); lp("CreateDepthStencilSurface %lux%lu fmt %lu ms %lu -> %lx\n", w, h, fm, ms, r); if (r == 0) patch_surf(*s); return r; }
static long __stdcall d_cvb(void *d, U len, U us, U fvf, U pl, void **v) { long r = ((long (__stdcall *)(void *, U, U, U, U, void **))orig_dev[23])(d, len, us, fvf, pl, v); lp("CreateVertexBuffer len %lu usage %lx fvf %lx pool %lu -> %lx %08lx\n", len, us, fvf, pl, r, r == 0 ? (U)*v : 0); return r; }
static long __stdcall d_cib(void *d, U len, U us, U fm, U pl, void **v) { long r = ((long (__stdcall *)(void *, U, U, U, U, void **))orig_dev[24])(d, len, us, fm, pl, v); lp("CreateIndexBuffer len %lu usage %lx fmt %lu pool %lu -> %lx %08lx\n", len, us, fm, pl, r, r == 0 ? (U)*v : 0); return r; }
static long __stdcall d_cis(void *d, U w, U h, U fm, void **s) { long r = ((long (__stdcall *)(void *, U, U, U, void **))orig_dev[27])(d, w, h, fm, s); lp("CreateImageSurface %lux%lu fmt %lu -> %lx\n", w, h, fm, r); if (r == 0) patch_surf(*s); return r; }
static long __stdcall d_grt(void *d, void **s) { long r = ((long (__stdcall *)(void *, void **))orig_dev[32])(d, s); lp("GetRenderTarget -> %lx\n", r); if (r == 0) patch_surf(*s); return r; }
static long __stdcall d_gds(void *d, void **s) { long r = ((long (__stdcall *)(void *, void **))orig_dev[33])(d, s); lp("GetDepthStencilSurface -> %lx\n", r); if (r == 0) patch_surf(*s); return r; }
static long __stdcall d_gbb(void *d, U i, U ty, void **s) { long r = ((long (__stdcall *)(void *, U, U, void **))orig_dev[16])(d, i, ty, s); lp("GetBackBuffer %lu %lu -> %lx\n", i, ty, r); if (r == 0) patch_surf(*s); return r; }
static long __stdcall d_copy(void *d, void *a, void *b, U c, void *e, void *f) { long r = ((long (__stdcall *)(void *, void *, void *, U, void *, void *))orig_dev[28])(d, a, b, c, e, f); lp("CopyRects src %08lx dst %08lx -> %lx\n", (U)a, (U)e, r); return r; }
static long __stdcall d_upd(void *d, void *a, void *b) { long r = ((long (__stdcall *)(void *, void *, void *))orig_dev[29])(d, a, b); lp("UpdateTexture -> %lx\n", r); return r; }
static long __stdcall d_srt(void *d, void *a, void *b) { long r = ((long (__stdcall *)(void *, void *, void *))orig_dev[31])(d, a, b); lp("SetRenderTarget %08lx %08lx -> %lx\n", (U)a, (U)b, r); return r; }
static void patch_dev(void *dev) {
    void **vt = *(void ***)dev;
    patch(vt, 20, d_ctex, orig_dev, dd); patch(vt, 23, d_cvb, orig_dev, dd); patch(vt, 24, d_cib, orig_dev, dd); patch(vt, 25, d_crt, orig_dev, dd); patch(vt, 26, d_cds, orig_dev, dd); patch(vt, 27, d_cis, orig_dev, dd);
    patch(vt, 32, d_grt, orig_dev, dd); patch(vt, 33, d_gds, orig_dev, dd); patch(vt, 16, d_gbb, orig_dev, dd); patch(vt, 28, d_copy, orig_dev, dd);
    patch(vt, 29, d_upd, orig_dev, dd); patch(vt, 31, d_srt, orig_dev, dd);
}

static void dumpmod(const char *n) {
    char *b = (char *)GetModuleHandleA(n); DWORD w; if (!b) return;
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)(b + ((IMAGE_DOS_HEADER *)b)->e_lfanew);
    char fn[64]; wsprintfA(fn, "%s.dump", n);
    HANDLE o = CreateFileA(fn, GENERIC_WRITE, 0, 0, CREATE_ALWAYS, 0, 0);
    WriteFile(o, b, nt->OptionalHeader.SizeOfImage, &w, 0); CloseHandle(o); lp("dumped %s at %08lx\n", n, (U)b);
}
static long __stdcall cd(Obj *t, U a, U b, U hw, U fl, U *pp, void **dev) {
    lp("CreateDevice adapter %lu type %lu flags %lx pp %lux%lu fmt %lu bb %lu win %lu autods %lu dsfmt %lu\n", a, b, fl, pp[0], pp[1], pp[2], pp[3], pp[7], pp[8], pp[9]);
    long r = ((long (__stdcall *)(void *, U, U, U, U, U *, void **))R(15))(real, a, b, hw, fl, pp, dev); lp("  -> %lx\n", r);
    if (r == 0) patch_dev(*dev); return r; }
static void *vt[16] = {qi, addref, rel, reg, cnt, ident, mcnt, enm, dm, cdt, cdf, cms, cds, caps, mon, cd};
static Obj wrap = {vt};
__declspec(dllexport) void *__stdcall Direct3DCreate8(U ver) {
    HMODULE m = LoadLibraryA("wined8.dll");
    void *(__stdcall *f)(U) = (void *)GetProcAddress(m, "Direct3DCreate8");
    { static int dn; if (!dn) { dn = 1; dump(); dumpmod("neo3d.dll"); dumpmod("syswin.dll"); dumpmod("a3dloader.dll"); } }
    real = f ? f(ver) : 0;
    return real ? &wrap : 0;
}
BOOL WINAPI DllMain(HINSTANCE h, DWORD r, void *x) { return TRUE; }
