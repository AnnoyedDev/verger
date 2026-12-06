#include <windows.h>
#include <winstring.h>
#include <string.h>

typedef struct { const WCHAR *name; int n; const int *itf; int def; } ctype;
typedef struct { const WCHAR *name; int fac; int inst; } fac_t;
struct sobj;
typedef struct tear { void **vtbl; struct sobj *o; } tear;
typedef struct sobj { LONG ref; const ctype *t; int n; tear w; tear tears[]; } sobj;

static void *mk(const ctype *t);
static HRESULT WINAPI qi(tear *t, REFIID iid, void **out);
static ULONG WINAPI addref(tear *t) { return InterlockedIncrement(&t->o->ref); }
static ULONG WINAPI release(tear *t) { return InterlockedDecrement(&t->o->ref); }
static HRESULT WINAPI getiids(tear *t, ULONG *n, IID **iids) { *n = 0; *iids = NULL; return S_OK; }
static HRESULT WINAPI getname(tear *t, HSTRING *s) { return WindowsCreateString(t->o->t->name, wcslen(t->o->t->name), s); }
static HRESULT WINAPI gettrust(tear *t, int *l) { *l = 0; return S_OK; }

#include "winrtstubs_gen.h"

static const GUID G_IUnknown = {0x00000000, 0, 0, {0xc0, 0, 0, 0, 0, 0, 0, 0x46}};
static const GUID G_IInspectable = {0xaf86e2e0, 0xb12d, 0x4c6a, {0x9c, 0x5a, 0xd7, 0xaa, 0x65, 0x10, 0x1e, 0x90}};
static const GUID G_IAgile = {0x94ea2b94, 0xe9cc, 0x49e0, {0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90}};
static const GUID G_IActFac = {0x00000035, 0, 0, {0xc0, 0, 0, 0, 0, 0, 0, 0x46}};
static const GUID G_IWeakSrc = {0x00000038, 0, 0, {0xc0, 0, 0, 0, 0, 0, 0, 0x46}};
static const GUID G_IWeak = {0x00000037, 0, 0, {0xc0, 0, 0, 0, 0, 0, 0, 0x46}};

static HRESULT WINAPI activate(tear *t, void **out)
{
    for (int i = 0; i < NFAC; i++)
        if (&CT[FAC[i].fac] == t->o->t) {
            *out = FAC[i].inst >= 0 ? mk(&CT[FAC[i].inst]) : NULL;
            return *out ? S_OK : E_NOTIMPL;
        }
    return E_NOTIMPL;
}
static void *VFAC[] = {qi, addref, release, getiids, getname, gettrust, activate};

static HRESULT WINAPI weak_get(tear *t, void **out) { *out = &t->o->w; addref(t); return S_OK; }
static HRESULT WINAPI weak_resolve(tear *t, REFIID iid, void **out) { return qi(&t->o->tears[0], iid, out); }
static void *VWEAKSRC[] = {qi, addref, release, weak_get};
static void *VWEAK[] = {qi, addref, release, weak_resolve};

static int is_factory(const ctype *t) { return t->def < 0; }

static void *mk(const ctype *t)
{
    int extra = is_factory(t);
    sobj *o = calloc(1, sizeof(sobj) + sizeof(tear) * (t->n + extra + 1));
    o->ref = 1; o->t = t; o->n = t->n + extra;
    o->w.vtbl = VWEAK; o->w.o = o;
    if (extra) { o->tears[0].vtbl = VFAC; o->tears[0].o = o; }
    for (int i = 0; i < t->n; i++) { o->tears[i + extra].vtbl = VT[t->itf[i]]; o->tears[i + extra].o = o; }
    o->tears[o->n].vtbl = VWEAKSRC; o->tears[o->n].o = o;
    return &o->tears[extra ? 0 : t->def];
}

static HRESULT WINAPI qi(tear *t, REFIID iid, void **out)
{
    sobj *o = t->o;
    int extra = is_factory(o->t);
    *out = NULL;
    if (t == &o->w) {
        if (IsEqualGUID(iid, &G_IUnknown) || IsEqualGUID(iid, &G_IWeak)) *out = t;
    } else if (IsEqualGUID(iid, &G_IUnknown) || IsEqualGUID(iid, &G_IInspectable) || IsEqualGUID(iid, &G_IAgile)) {
        *out = &o->tears[extra ? 0 : o->t->def];
    } else if (IsEqualGUID(iid, &G_IWeakSrc)) {
        *out = &o->tears[o->n];
    } else if (extra && IsEqualGUID(iid, &G_IActFac)) {
        *out = &o->tears[0];
    } else {
        for (int i = 0; i < o->t->n; i++)
            if (IsEqualGUID(iid, &IIDS[o->t->itf[i]])) { *out = &o->tears[i + extra]; break; }
    }
    if (!*out) return E_NOINTERFACE;
    addref(t);
    return S_OK;
}

HRESULT WINAPI DllGetActivationFactory(HSTRING cls, void **out)
{
    const WCHAR *name = WindowsGetStringRawBuffer(cls, NULL);
    for (int i = 0; i < NFAC; i++)
        if (!wcscmp(FAC[i].name, name)) { *out = mk(&CT[FAC[i].fac]); return S_OK; }
    *out = NULL;
    return CLASS_E_CLASSNOTAVAILABLE;
}

HRESULT WINAPI DllCanUnloadNow(void) { return S_FALSE; }
