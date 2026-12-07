#include <windows.h>
#include <appmodel.h>

#define FAMILY L"AppleInc.AppleMusicWin_nzyj5cx40ttqa"
#define FULL L"AppleInc.AppleMusicWin_1.1792.39941.0_x64__nzyj5cx40ttqa"
#define AUMID FAMILY L"!App"

static WCHAR path[MAX_PATH];

static LONG put(const WCHAR *s, UINT32 *len, PWSTR out)
{
    UINT32 n = lstrlenW(s) + 1;
    if (!len) return ERROR_INVALID_PARAMETER;
    if (!out || *len < n) { *len = n; return ERROR_INSUFFICIENT_BUFFER; }
    memcpy(out, s, n * sizeof(WCHAR)); *len = n;
    return ERROR_SUCCESS;
}

static LONG WINAPI full(UINT32 *len, PWSTR out) { return put(FULL, len, out); }
static LONG WINAPI family(UINT32 *len, PWSTR out) { return put(FAMILY, len, out); }
static LONG WINAPI pkgpath(UINT32 *len, PWSTR out) { return put(path, len, out); }
static LONG WINAPI aumid(UINT32 *len, PWSTR out) { return put(AUMID, len, out); }
static LONG WINAPI full_h(HANDLE h, UINT32 *len, PWSTR out) { return put(FULL, len, out); }
static LONG WINAPI family_h(HANDLE h, UINT32 *len, PWSTR out) { return put(FAMILY, len, out); }
static LONG WINAPI path_by_name(PCWSTR name, UINT32 *len, PWSTR out)
{
    return lstrcmpiW(name, FULL) ? ERROR_NOT_FOUND : put(path, len, out);
}

static UINT32 fill_id(PACKAGE_ID *id, BYTE *strs, BOOL write)
{
    static const WCHAR *s[] = {L"AppleInc.AppleMusicWin", L"CN=5BD5593D-A41B-4F89-884E-B4F3E0FBAA75", L"", L"nzyj5cx40ttqa"};
    UINT32 used = 0;
    for (int i = 0; i < 4; i++) {
        UINT32 n = (lstrlenW(s[i]) + 1) * sizeof(WCHAR);
        if (write) {
            memcpy(strs + used, s[i], n);
            PWSTR p = (PWSTR)(strs + used);
            if (i == 0) id->name = p; else if (i == 1) id->publisher = p; else if (i == 2) id->resourceId = p; else id->publisherId = p;
        }
        used += n;
    }
    if (write) {
        id->reserved = 0; id->processorArchitecture = PROCESSOR_ARCHITECTURE_AMD64;
        id->version.Major = 1; id->version.Minor = 1792; id->version.Build = 39941; id->version.Revision = 0;
    }
    return used;
}

static LONG WINAPI pkgid(UINT32 *len, BYTE *buf)
{
    UINT32 need = sizeof(PACKAGE_ID) + fill_id(NULL, NULL, FALSE);
    if (!buf || *len < need) { *len = need; return ERROR_INSUFFICIENT_BUFFER; }
    fill_id((PACKAGE_ID *)buf, buf + sizeof(PACKAGE_ID), TRUE);
    *len = need;
    return ERROR_SUCCESS;
}

static LONG WINAPI pkginfo(UINT32 flags, UINT32 *len, BYTE *buf, UINT32 *count)
{
    UINT32 ns[] = {lstrlenW(path) + 1, lstrlenW(FULL) + 1, lstrlenW(FAMILY) + 1};
    UINT32 need = sizeof(PACKAGE_INFO) + fill_id(NULL, NULL, FALSE) + (ns[0] + ns[1] + ns[2]) * sizeof(WCHAR);
    if (count) *count = 1;
    if (!buf || *len < need) { *len = need; return ERROR_INSUFFICIENT_BUFFER; }
    PACKAGE_INFO *pi = (PACKAGE_INFO *)buf;
    BYTE *p = buf + sizeof(PACKAGE_INFO);
    const WCHAR *src[] = {path, FULL, FAMILY};
    PWSTR *dst[] = {&pi->path, &pi->packageFullName, &pi->packageFamilyName};
    pi->reserved = 0; pi->flags = 0;
    for (int i = 0; i < 3; i++) { memcpy(p, src[i], ns[i] * sizeof(WCHAR)); *dst[i] = (PWSTR)p; p += ns[i] * sizeof(WCHAR); }
    fill_id(&pi->packageId, p, TRUE);
    *len = need;
    return ERROR_SUCCESS;
}

static void hook(HMODULE m, const char *name, void *fn)
{
    BYTE *t = (BYTE *)GetProcAddress(m, name);
    DWORD old;
    if (!t || !VirtualProtect(t, 12, PAGE_EXECUTE_READWRITE, &old)) return;
    t[0] = 0x48; t[1] = 0xb8; memcpy(t + 2, &fn, 8); t[10] = 0xff; t[11] = 0xe0;
    VirtualProtect(t, 12, old, &old);
    FlushInstructionCache(GetCurrentProcess(), t, 12);
}

#include "missing.h"

BOOL WINAPI DllMain(HINSTANCE h, DWORD reason, void *r)
{
    if (reason != DLL_PROCESS_ATTACH) return TRUE;
    missing_init();
    LoadLibraryW(L"rsaenh.dll");
    GetModuleFileNameW(NULL, path, MAX_PATH);
    *wcsrchr(path, L'\\') = 0;
    HMODULE kb = GetModuleHandleW(L"kernelbase.dll");
    hook(kb, "GetCurrentPackageFullName", full);
    hook(kb, "GetCurrentPackageFamilyName", family);
    hook(kb, "GetCurrentPackagePath", pkgpath);
    hook(kb, "GetCurrentApplicationUserModelId", aumid);
    hook(kb, "GetCurrentPackageId", pkgid);
    hook(kb, "GetCurrentPackageInfo", pkginfo);
    hook(kb, "GetPackageFullName", full_h);
    hook(kb, "GetPackageFamilyName", family_h);
    hook(kb, "GetPackagePathByFullName", path_by_name);
    return TRUE;
}
