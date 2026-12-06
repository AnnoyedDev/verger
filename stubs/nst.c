#define COBJMACROS
#include <windows.h>
#include <winstring.h>
#include <roapi.h>
#include <inspectable.h>
#include <activation.h>

typedef struct obj { void **vtbl; LONG ref; } obj;

static HRESULT WINAPI qi(obj *o, REFIID iid, void **out) { *out = o; InterlockedIncrement(&o->ref); return S_OK; }
static ULONG WINAPI addref(obj *o) { return InterlockedIncrement(&o->ref); }
static ULONG WINAPI release(obj *o) { return InterlockedDecrement(&o->ref); }
static HRESULT WINAPI getiids(obj *o, ULONG *n, IID **iids) { *n = 0; *iids = NULL; return S_OK; }
static HRESULT WINAPI getname(obj *o, HSTRING *s) { return WindowsCreateString(L"Windows.Globalization.NumberFormatting.NumeralSystemTranslator", 62, s); }
static HRESULT WINAPI gettrust(obj *o, TrustLevel *t) { *t = BaseTrust; return S_OK; }

static HRESULT WINAPI get_languages(obj *o, void **v) { *v = NULL; return E_NOTIMPL; }
static HRESULT WINAPI get_resolved(obj *o, HSTRING *s) { return WindowsCreateString(L"en-US", 5, s); }
static HRESULT WINAPI get_numsys(obj *o, HSTRING *s) { return WindowsCreateString(L"Latn", 4, s); }
static HRESULT WINAPI put_numsys(obj *o, HSTRING s) { return S_OK; }
static HRESULT WINAPI translate(obj *o, HSTRING in, HSTRING *out) { return WindowsDuplicateString(in, out); }
static void *inst_vtbl[] = { qi, addref, release, getiids, getname, gettrust, get_languages, get_resolved, get_numsys, put_numsys, translate };
static obj inst = { inst_vtbl, 1 };

static HRESULT WINAPI activate(obj *o, void **out) { *out = &inst; return S_OK; }
static HRESULT WINAPI create(obj *o, void *langs, void **out) { *out = &inst; return S_OK; }
static void *fac_vtbl[] = { qi, addref, release, getiids, getname, gettrust, activate };
static void *fac2_vtbl[] = { qi, addref, release, getiids, getname, gettrust, create };
static obj fac = { fac_vtbl, 1 }, fac2 = { fac2_vtbl, 1 };

static const GUID IID_INumeralSystemTranslatorFactory = {0x9630c8da, 0x36ef, 0x4d88, {0xa8, 0x5c, 0x6f, 0x0d, 0x98, 0xd6, 0x20, 0xa6}};

HRESULT WINAPI DllGetActivationFactory(HSTRING cls, void **out)
{
    *out = &fac;
    return S_OK;
}

static HRESULT WINAPI fac_qi(obj *o, REFIID iid, void **out)
{
    *out = IsEqualGUID(iid, &IID_INumeralSystemTranslatorFactory) ? &fac2 : (void *)o;
    return S_OK;
}

BOOL WINAPI DllMain(HINSTANCE h, DWORD r, void *p) { if (r == DLL_PROCESS_ATTACH) { fac_vtbl[0] = fac_qi; LoadLibraryW(L"pkgshim.dll"); } return TRUE; }
HRESULT WINAPI DllCanUnloadNow(void) { return S_FALSE; }
