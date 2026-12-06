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
