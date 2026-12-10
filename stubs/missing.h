#include <winternl.h>
#include <psapi.h>

typedef LONG NTSTATUS_;
#define ST_OK 0
#define ST_PENDING 0x103
#define ST_NOTIMPL ((NTSTATUS_)0xC0000002)

typedef NTSTATUS_ (WINAPI *setiocompl_fn)(HANDLE, ULONG_PTR, ULONG_PTR, NTSTATUS_, ULONG_PTR);
static setiocompl_fn pNtSetIoCompletion;

typedef struct assoc { HANDLE iocp, wait, target; void *key, *apc; NTSTATUS_ st; ULONG_PTR info; volatile LONG state; } assoc;
#define NPKT 4096
static struct { HANDLE h; assoc *a; } pkts[NPKT];
static SRWLOCK pktlock = SRWLOCK_INIT;

static assoc **slot_for(HANDLE h, BOOL create)
{
    for (int i = 0; i < NPKT; i++) if (pkts[i].h == h) return &pkts[i].a;
    if (create) for (int i = 0; i < NPKT; i++) if (!pkts[i].h) { pkts[i].h = h; pkts[i].a = NULL; return &pkts[i].a; }
    return NULL;
}

static void CALLBACK wcp_fire(void *ctx, BOOLEAN timeout)
{
    assoc *a = ctx;
    if (InterlockedCompareExchange(&a->state, 2, 1) != 1) return;
    pNtSetIoCompletion(a->iocp, (ULONG_PTR)a->key, (ULONG_PTR)a->apc, a->st, a->info);
    CloseHandle(a->iocp); CloseHandle(a->target);
}

static BOOL wcp_disarm(assoc *a)
{
    if (!a || InterlockedCompareExchange(&a->state, 0, 1) != 1) return FALSE;
    UnregisterWaitEx(a->wait, INVALID_HANDLE_VALUE);
    CloseHandle(a->iocp); CloseHandle(a->target);
    return TRUE;
}

static NTSTATUS_ WINAPI my_NtCreateWaitCompletionPacket(HANDLE *out, ACCESS_MASK acc, void *attr)
{
    HANDLE h = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (!h) return (NTSTATUS_)0xC0000017;
    AcquireSRWLockExclusive(&pktlock);
    assoc **s = slot_for(h, TRUE);
    if (s) *s = NULL;
    ReleaseSRWLockExclusive(&pktlock);
    *out = h;
    return ST_OK;
}

static NTSTATUS_ WINAPI my_NtAssociateWaitCompletionPacket(HANDLE pkt, HANDLE iocp, HANDLE target, void *key, void *apc,
                                                           NTSTATUS_ st, ULONG_PTR info, BOOLEAN *already)
{
    assoc *a = calloc(1, sizeof(*a));
    HANDLE me = GetCurrentProcess();
    if (!DuplicateHandle(me, target, me, &a->target, 0, FALSE, DUPLICATE_SAME_ACCESS)) { free(a); return (NTSTATUS_)0xC0000008; }
    if (!DuplicateHandle(me, iocp, me, &a->iocp, 0, FALSE, DUPLICATE_SAME_ACCESS)) { CloseHandle(a->target); free(a); return (NTSTATUS_)0xC0000008; }
    a->key = key; a->apc = apc; a->st = st; a->info = info; a->state = 1;
    if (already) *already = FALSE;
    if (!RegisterWaitForSingleObject(&a->wait, a->target, wcp_fire, a, INFINITE, WT_EXECUTEONLYONCE)) { CloseHandle(a->iocp); CloseHandle(a->target); free(a); return (NTSTATUS_)0xC0000008; }
    AcquireSRWLockExclusive(&pktlock);
    assoc **s = slot_for(pkt, TRUE), *old = s ? *s : NULL;
    if (s) *s = a;
    ReleaseSRWLockExclusive(&pktlock);
    if (wcp_disarm(old)) OutputDebugStringA("pkgshim: wait packet re-associated while armed\n");
    return ST_OK;
}

static NTSTATUS_ WINAPI my_NtCancelWaitCompletionPacket(HANDLE pkt, BOOLEAN remove_signaled)
{
    AcquireSRWLockShared(&pktlock);
    assoc **s = slot_for(pkt, FALSE);
    assoc *a = s ? *s : NULL;
    ReleaseSRWLockShared(&pktlock);
    if (!a || wcp_disarm(a)) return ST_OK;
    return ST_PENDING;
}

static NTSTATUS_ WINAPI my_NtQueryWnfStateData(void *name, void *type, void *scope, ULONG *stamp, void *buf, ULONG *size)
{
    if (stamp) *stamp = 0;
    if (size) *size = 0;
    return ST_OK;
}
static NTSTATUS_ WINAPI my_RtlSubscribeWnf(void **sub, ...) { static int dummy; if (sub) *sub = &dummy; return ST_OK; }
static NTSTATUS_ WINAPI my_RtlUnsubscribeWnf(void *sub) { return ST_OK; }
static void WINAPI my_void(void) {}
static DWORD WINAPI my_zero(void) { return 0; }
static HRESULT WINAPI my_enotimpl(void) { return E_NOTIMPL; }
static HRESULT WINAPI my_ic_get_float(void *ctx, int param, float *v) { if (v) *v = 0; return S_OK; }
static DWORD WINAPI my_notfound(void) { return ERROR_NOT_FOUND; }
static UINT32 WINAPI my_GetFeatureVariant(UINT32 id, int t, UINT32 *payload, BOOL *notif)
{
    if (payload) *payload = 0;
    if (notif) *notif = FALSE;
    return 0;
}
static BOOL WINAPI my_SetThreadpoolWaitEx(PTP_WAIT w, HANDLE h, FILETIME *t, void *r) { SetThreadpoolWait(w, h, t); return FALSE; }
static BOOL WINAPI my_false(void) { return FALSE; }
static DWORD WINAPI my_status_zero(void *a, void *b, UINT32 *st) { if (st) *st = 0; return 0; }

static LONG WINAPI my_PackageFamilyNameFromFullName(PCWSTR full, UINT32 *len, PWSTR out)
{
    WCHAR fam[256];
    const WCHAR *us = wcschr(full, L'_'), *last = wcsrchr(full, L'_');
    if (!us || !last || us - full + lstrlenW(last) >= 255) return ERROR_INVALID_PARAMETER;
    memcpy(fam, full, (us - full) * sizeof(WCHAR));
    lstrcpyW(fam + (us - full), last);
    return put(fam, len, out);
}
static LONG WINAPI my_PackageFamilyNameFromId(const PACKAGE_ID *id, UINT32 *len, PWSTR out)
{
    return id && id->name && !lstrcmpiW(id->name, L"AppleInc.AppleMusicWin") ? put(FAMILY, len, out) : ERROR_NOT_FOUND;
}
static LONG WINAPI my_OpenPackageInfoByFullName(PCWSTR full, UINT32 r, void **ref)
{
    if (lstrcmpiW(full, FULL)) return ERROR_NOT_FOUND;
    *ref = (void *)1;
    return 0;
}
static LONG WINAPI my_GetPackageInfo(void *ref, UINT32 flags, UINT32 *len, BYTE *buf, UINT32 *count) { return pkginfo(flags, len, buf, count); }
static LONG WINAPI my_FindPackagesByPackageFamily(PCWSTR fam, UINT32 flags, UINT32 *count, PWSTR *names, UINT32 *buflen, WCHAR *buf, UINT32 *props)
{
    UINT32 need = lstrlenW(FULL) + 1;
    if (lstrcmpiW(fam, FAMILY)) { *count = 0; *buflen = 0; return 0; }
    if (!names || !buf || *count < 1 || *buflen < need) { *count = 1; *buflen = need; return ERROR_INSUFFICIENT_BUFFER; }
    lstrcpyW(buf, FULL); names[0] = buf; if (props) props[0] = 0;
    *count = 1; *buflen = need;
    return 0;
}

static void dbg(const char *fmt, ...)
{
    char b[512]; va_list ap; va_start(ap, fmt); wvsprintfA(b, fmt, ap); va_end(ap); OutputDebugStringA(b);
}
static HRESULT WINAPI my_CoWaitForMultipleObjects(DWORD flags, DWORD timeout, ULONG n, const HANDLE *h, DWORD *index)
{
    static HRESULT (WINAPI *wait)(DWORD, DWORD, ULONG, HANDLE *, DWORD *);
    if (!wait) wait = (void *)GetProcAddress(LoadLibraryW(L"combase.dll"), "CoWaitForMultipleHandles");
    DWORD cw = (flags & 1 ? 8 : 0) | (flags & 2 ? 0x10 : 0);
    return wait(cw, timeout, n, (HANDLE *)h, index);
}
static BOOL WINAPI my_RoTransformError(HRESULT old, HRESULT new_, void *msg) { return FALSE; }
static void WINAPI my_RoClearError(void)
{
    static HRESULT (WINAPI *set)(DWORD, void *);
    if (!set) set = (void *)GetProcAddress(LoadLibraryW(L"combase.dll"), "SetErrorInfo");
    if (set) set(0, NULL);
}
static HRESULT WINAPI my_RoGetMatchingRestrictedErrorInfo(HRESULT hr, void **out) { if (out) *out = NULL; return E_FAIL; }
static HRESULT WINAPI my_RoReportFailedDelegate(void *punk, void *info) { return S_OK; }
static BOOL WINAPI my_IsErrorPropagationEnabled(void) { return FALSE; }
static FARPROC WINAPI my_GetProcAddress(HMODULE m, LPCSTR name);
static void (WINAPI *real_Sleep)(DWORD);
static void WINAPI my_Sleep(DWORD ms)
{
    HMODULE m;
    if (ms == 1000 && GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                                         __builtin_return_address(0), &m) && m == GetModuleHandleW(L"dnssd.dll")) ms = 250;
    real_Sleep(ms);
}
static struct { const char *name; void *fn; } fixes[] = {
    {"RoTransformError", (void *)my_RoTransformError},
    {"RoClearError", (void *)my_RoClearError},
    {"RoGetMatchingRestrictedErrorInfo", (void *)my_RoGetMatchingRestrictedErrorInfo},
    {"RoReportFailedDelegate", (void *)my_RoReportFailedDelegate},
    {"IsErrorPropagationEnabled", (void *)my_IsErrorPropagationEnabled},
    {"HSTRING_UserSize64", NULL}, {"HSTRING_UserMarshal64", NULL}, {"HSTRING_UserUnmarshal64", NULL}, {"HSTRING_UserFree64", NULL},
    {"CoWaitForMultipleObjects", (void *)my_CoWaitForMultipleObjects},
    {"GetProcAddress", (void *)my_GetProcAddress},
    {"Sleep", (void *)my_Sleep},
    {"NtAlpcCreatePort", NULL}, {"NtAlpcAcceptConnectPort", NULL}, {"NtAlpcSendWaitReceivePort", NULL},
    {"NtAlpcDisconnectPort", NULL}, {"NtAlpcConnectPort", NULL}, {"NtAlpcImpersonateClientOfPort", NULL},
    {"NtAlpcQueryInformation", NULL}, {"AlpcInitializeMessageAttribute", NULL}, {"AlpcGetMessageAttribute", NULL},
    {"CoreUICreate", NULL}, {"D2D1CreateFactory", NULL}, {"D3DKMTQueryAdapterInfo", NULL}, {"NtCreateCompositionInputSink", NULL}, {"TF_Notify", NULL}, {"NdrStubCall3", NULL}, {"NtCloseCompositionInputSink", NULL}, {"SetWindowCompositionAttribute", NULL}, {"GetDispatcherQueueForCurrentThread", NULL}, {"CreateDispatcherQueueController", NULL}, {"DWriteCreateFactory", NULL}, {"D3D11CreateDevice", NULL}, {"GetWindowBand", NULL}, {"DCompositionCreateDevice", NULL}, {"DCompositionCreateDevice2", NULL}, {"DCompositionCreateDevice3", NULL}, {"DCompositionCreateSurfaceHandle", NULL}, {"GetApplicationLanguages", NULL}, {"LanguageListAsMuiForm", NULL}, {"VisualDiagnosticsPort_Register", NULL}, {"VisualDiagnosticsPort_Unregister", NULL},
    {"NtCreateWaitCompletionPacket", my_NtCreateWaitCompletionPacket},
    {"NtAssociateWaitCompletionPacket", my_NtAssociateWaitCompletionPacket},
    {"NtCancelWaitCompletionPacket", my_NtCancelWaitCompletionPacket},
    {"NtQueryWnfStateData", my_NtQueryWnfStateData},
    {"RtlSubscribeWnfStateChangeNotification", my_RtlSubscribeWnf},
    {"RtlUnsubscribeWnfStateChangeNotification", my_RtlUnsubscribeWnf},
    {"RecordFeatureError", my_void},
    {"UnsubscribeFeatureStateChangeNotification", my_void},
    {"GetFeatureVariant", my_GetFeatureVariant},
    {"SetThreadpoolWaitEx", my_SetThreadpoolWaitEx},
    {"PowerUnregisterFromEffectivePowerModeNotifications", my_zero},
    {"IsWindowInDestroy", my_false},
    {"ClosePackageInfo", my_zero},
    {"OpenPackageInfoByFullName", my_OpenPackageInfoByFullName},
    {"GetPackageInfo", my_GetPackageInfo},
    {"FindPackagesByPackageFamily", my_FindPackagesByPackageFamily},
    {"PackageFamilyNameFromFullName", my_PackageFamilyNameFromFullName},
    {"PackageFamilyNameFromId", my_PackageFamilyNameFromId},
    {"VerifyPackageFamilyName", my_zero},
    {"VerifyPackageFullName", my_zero},
    {"GetSystemMetadataPathForPackage", my_notfound},
    {"GetEffectivePackageStatusForUserSid", my_status_zero},
    {"OfferVirtualMemory", my_zero},
    {"ReclaimVirtualMemory", my_zero},
    {"DeriveAppContainerSidFromAppContainerName", my_enotimpl},
    {"GetThemeAnimationProperty", my_enotimpl},
    {"GetThemeAnimationTransform", my_enotimpl},
    {"GetThemeTimingFunction", my_enotimpl},
    {"EnableMouseInPointer", NULL}, {"EnableMouseInPointerForThread", NULL}, {"EnableMouseInPointerForWindow", NULL}, {"IsMouseInPointerEnabled", NULL},
    {"GetPointerType", NULL}, {"GetPointerInfo", NULL}, {"GetPointerFrameInfo", NULL}, {"GetPointerInfoHistory", NULL}, {"GetPointerFrameInfoHistory", NULL},
    {"GetPointerTouchInfo", NULL}, {"GetPointerPenInfo", NULL}, {"GetPointerDeviceRects", NULL}, {"GetPointerInputTransform", NULL},
    {"GetPointerDeviceProperties", NULL}, {"GetPointerCursorId", NULL},
    {"SHGetKnownFolderPath", NULL},
    {"FindResourceW", NULL}, {"FindResourceExW", NULL}, {"LoadResource", NULL},
    {"RaiseFailFastException", NULL},
    {"CreateWindowExW", NULL},
    {"OpenThemeData", NULL},
    {"AddPointerInteractionContext", my_zero}, {"RemovePointerInteractionContext", my_zero}, {"ProcessPointerFramesInteractionContext", NULL},
    {"ResetInteractionContext", my_zero}, {"StopInteractionContext", my_zero}, {"SetPivotInteractionContext", my_zero},
    {"SetMouseWheelParameterInteractionContext", my_zero}, {"SetInertiaParameterInteractionContext", my_zero},
    {"SetCrossSlideParametersInteractionContext", my_zero}, {"GetMouseWheelParameterInteractionContext", my_ic_get_float},
    {"GetInertiaParameterInteractionContext", my_ic_get_float}, {"GetCrossSlideParameterInteractionContext", my_ic_get_float},
    {"OutputPredictionInteractionContext", my_enotimpl},
    {"CreateInteractionContext", NULL}, {"DestroyInteractionContext", NULL}, {"RegisterOutputCallbackInteractionContext", NULL},
    {"SetInteractionConfigurationInteractionContext", NULL}, {"GetInteractionConfigurationInteractionContext", NULL},
    {"SetPropertyInteractionContext", NULL}, {"GetPropertyInteractionContext", NULL}, {"GetStateInteractionContext", NULL},
    {"BufferPointerPacketsInteractionContext", NULL}, {"ProcessBufferedPacketsInteractionContext", NULL},
    {"CoCreateInstance", NULL}, {"RoGetAgileReference", NULL},
};

static struct { const char *dll; WORD ord; const char *name; void *fn; } ordfixes[] = {
    {"profapi.dll", 114, "GetAppContainerRegistryHandleFromName", NULL},
    {"ext-ms-win-ntuser-private-l1-1-1.dll", 2574, "IsShellManagedWindow", NULL},
    {"dcomp.dll", 1038, "DCompositionCreateTargetForHandle", NULL},
    {"dcomp.dll", 1040, "DCompositionCreateSharedVisualHandle", NULL},
    {"api-ms-win-rtcore-ntuser-private-l1-1-1.dll", 2503, "DelegateInput", NULL},
    {"api-ms-win-rtcore-ntuser-private-l1-1-1.dll", 2505, "amshim_delegated_input_verdict", NULL},
    {"USER32.dll", 2557, "amshim_dpi_convert_point", NULL},
};

static void patch_slot(ULONG_PTR *slot, void *fn)
{
    DWORD old;
    if (*slot == (ULONG_PTR)fn || !VirtualProtect(slot, 8, PAGE_READWRITE, &old)) return;
    *slot = (ULONG_PTR)fn;
    VirtualProtect(slot, 8, old, &old);
}

static void patch_table(BYTE *base, const char *dll, IMAGE_THUNK_DATA *names, IMAGE_THUNK_DATA *iat)
{
    for (; names->u1.AddressOfData; names++, iat++) {
        if (IMAGE_SNAP_BY_ORDINAL(names->u1.Ordinal)) {
            for (size_t i = 0; i < sizeof(ordfixes) / sizeof(*ordfixes); i++)
                if (ordfixes[i].fn && IMAGE_ORDINAL(names->u1.Ordinal) == ordfixes[i].ord && !lstrcmpiA(dll, ordfixes[i].dll))
                    patch_slot(&iat->u1.Function, ordfixes[i].fn);
            continue;
        }
        const char *n = (const char *)((IMAGE_IMPORT_BY_NAME *)(base + names->u1.AddressOfData))->Name;
        for (size_t i = 0; i < sizeof(fixes) / sizeof(*fixes); i++)
            if (fixes[i].fn && !strcmp(n, fixes[i].name)) patch_slot(&iat->u1.Function, fixes[i].fn);
    }
}
static BOOL patch_module(BYTE *base)
{
    BOOL bound = TRUE;
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    IMAGE_DATA_DIRECTORY *dir = &nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    if (dir->VirtualAddress)
        for (IMAGE_IMPORT_DESCRIPTOR *d = (void *)(base + dir->VirtualAddress); d->Name; d++)
            if (d->OriginalFirstThunk) {
                IMAGE_THUNK_DATA *names = (void *)(base + d->OriginalFirstThunk), *iat = (void *)(base + d->FirstThunk);
                size_t n = 0;
                while (names[n].u1.AddressOfData) n++;
                bound = !n || iat[n - 1].u1.Function != names[n - 1].u1.AddressOfData;
                patch_table(base, (const char *)base + d->Name, names, iat);
            }
    dir = &nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT];
    if (dir->VirtualAddress)
        for (IMAGE_DELAYLOAD_DESCRIPTOR *d = (void *)(base + dir->VirtualAddress); d->DllNameRVA; d++)
            if (d->Attributes.RvaBased && d->ImportNameTableRVA)
                patch_table(base, (const char *)base + d->DllNameRVA, (void *)(base + d->ImportNameTableRVA), (void *)(base + d->ImportAddressTableRVA));
    return bound;
}

static BYTE *patched[1024];
static size_t npatched;
static BOOL is_patched(BYTE *base)
{
    for (size_t i = 0; i < npatched; i++) if (patched[i] == base) return TRUE;
    return FALSE;
}
static void patch_all(void)
{
    HMODULE mods[1024];
    DWORD n;
    if (!K32EnumProcessModules(GetCurrentProcess(), mods, sizeof(mods), &n)) return;
    for (DWORD i = 0; i < n / sizeof(HMODULE); i++)
        if (!is_patched((BYTE *)mods[i]) && patch_module((BYTE *)mods[i]) && npatched < 1024) patched[npatched++] = (BYTE *)mods[i];
}

static void CALLBACK on_dll(ULONG reason, const void *data, void *ctx)
{
    if (reason == 2) {
        BYTE *base = ((BYTE *const *)data)[3];
        for (size_t i = 0; i < npatched; i++) if (patched[i] == base) { patched[i] = patched[--npatched]; break; }
        return;
    }
    patch_all();
}

static const struct { const char *dll, *name; } procfixes[] = {
    {"coremessaging.dll", "GetDispatcherQueueForCurrentThread"},
    {"coremessaging.dll", "CreateDispatcherQueueController"},
    {"win32u.dll", "NtCreateCompositionInputSink"},
    {"win32u.dll", "NtCloseCompositionInputSink"},
    {"user32.dll", "EnableMouseInPointerForThread"},
    {"user32.dll", "GetPointerInfo"},
    {"user32.dll", "GetPointerType"},
    {"user32.dll", "GetPointerFrameInfo"},
    {"kernelbase.dll", "RaiseFailFastException"},
    {"kernel32.dll", "RaiseFailFastException"},
    {"msctf.dll", "TF_Notify"},
};
static FARPROC (WINAPI *real_GetProcAddress)(HMODULE, LPCSTR);
static FARPROC WINAPI my_GetProcAddress(HMODULE m, LPCSTR name)
{
    char path[MAX_PATH];
    if (!IS_INTRESOURCE(name) && GetModuleFileNameA(m, path, MAX_PATH)) {
        const char *base = strrchr(path, '\\') ? strrchr(path, '\\') + 1 : path;
        for (size_t i = 0; i < sizeof(procfixes) / sizeof(*procfixes); i++) {
            if (lstrcmpiA(base, procfixes[i].dll) || strcmp(name, procfixes[i].name)) continue;
            for (size_t j = 0; j < sizeof(fixes) / sizeof(*fixes); j++)
                if (fixes[j].fn && !strcmp(fixes[j].name, name)) return (FARPROC)fixes[j].fn;
        }
    }
    return real_GetProcAddress(m, name);
}

static void missing_init(void)
{
    real_GetProcAddress = (void *)GetProcAddress(GetModuleHandleW(L"kernelbase.dll"), "GetProcAddress");
    real_Sleep = (void *)GetProcAddress(GetModuleHandleW(L"kernelbase.dll"), "Sleep");
    HMODULE nt = GetModuleHandleW(L"ntdll.dll");
    NTSTATUS_ (WINAPI *reg)(ULONG, void *, void *, void **) = (void *)GetProcAddress(nt, "LdrRegisterDllNotification");
    void *cookie;
    pNtSetIoCompletion = (setiocompl_fn)GetProcAddress(nt, "NtSetIoCompletion");
    HMODULE cb = LoadLibraryW(L"combase.dll");
    for (size_t i = 0; i < sizeof(fixes) / sizeof(*fixes); i++)
        if (!fixes[i].fn && !strncmp(fixes[i].name, "HSTRING_User", 12)) {
            char n[64]; lstrcpynA(n, fixes[i].name, lstrlenA(fixes[i].name) - 1);
            fixes[i].fn = (void *)GetProcAddress(cb, n);
        }
    HMODULE alpc = LoadLibraryW(L"amshim.dll");
    if (!alpc) OutputDebugStringA("pkgshim: amshim.dll missing, WinUI will fail fast\n");
    for (size_t i = 0; alpc && i < sizeof(fixes) / sizeof(*fixes); i++)
        if (!fixes[i].fn) fixes[i].fn = (void *)GetProcAddress(alpc, fixes[i].name);
    for (size_t i = 0; alpc && i < sizeof(ordfixes) / sizeof(*ordfixes); i++)
        ordfixes[i].fn = (void *)GetProcAddress(alpc, ordfixes[i].name);
    void (WINAPI *init_d2d)(void) = alpc ? (void *)GetProcAddress(alpc, "amshim_init_d2d") : NULL;
    if (init_d2d) init_d2d();
    if (reg) reg(0, on_dll, NULL, &cookie);
    patch_all();
}
