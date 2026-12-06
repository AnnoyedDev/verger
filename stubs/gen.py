#!/usr/bin/env python3

import sys, uuid, struct, glob
import dnfile

PRIM = {0x02: 'b1', 0x03: 'c2', 0x04: 'i1', 0x05: 'u1', 0x06: 'i2', 0x07: 'u2', 0x08: 'i4', 0x09: 'u4',
        0x0a: 'i8', 0x0b: 'u8', 0x0c: 'f4', 0x0d: 'f8', 0x18: 'i8', 0x19: 'u8'}
PSIZE = {'b1': 1, 'c2': 2, 'i1': 1, 'u1': 1, 'i2': 2, 'u2': 2, 'i4': 4, 'u4': 4, 'i8': 8, 'u8': 8, 'f4': 4, 'f8': 8, 'g16': 16}
PINS = uuid.UUID('11f47ad5-7b73-42c0-abae-878b1e16adee')

db = {}

def cuint(b, i):
    x = b[i]
    if x & 0x80 == 0: return x, i + 1
    if x & 0xc0 == 0x80: return ((x & 0x3f) << 8) | b[i + 1], i + 2
    return ((x & 0x1f) << 24) | (b[i + 1] << 16) | (b[i + 2] << 8) | b[i + 3], i + 4

class Mod:
    def __init__(s, path):
        s.t = dnfile.dnPE(path).net.mdtables

    def tname(s, table, row):
        if table == 'TypeDef' or table == 0:
            r = s.t.TypeDef.rows[row - 1]
            return f'{r.TypeNamespace}.{r.TypeName}'
        if table == 'TypeRef' or table == 1:
            r = s.t.TypeRef.rows[row - 1]
            return f'{r.TypeNamespace}.{r.TypeName}'
        sig = s.t.TypeSpec.rows[row - 1].Signature.value
        return s.sigtype(sig, 0)[0]

    def ci(s, c):
        return s.tname(c.table.name, c.row_index)

    def sigtype(s, b, i):
        e = b[i]; i += 1
        while e in (0x1f, 0x20):
            _, i = cuint(b, i); e = b[i]; i += 1
        if e in PRIM: return ('prim', PRIM[e]), i
        if e == 0x01: return ('void',), i
        if e == 0x0e: return ('string',), i
        if e == 0x1c: return ('object',), i
        if e in (0x11, 0x12):
            tok, i = cuint(b, i)
            n = s.tname(tok & 3, tok >> 2)
            if isinstance(n, tuple): return n, i
            if n == 'System.Guid': return ('prim', 'g16'), i
            if n == 'System.Object': return ('object',), i
            return ('named', n, ()), i
        if e == 0x15:
            g, i = s.sigtype(b, i)
            cnt, i = cuint(b, i)
            args = []
            for _ in range(cnt):
                a, i = s.sigtype(b, i); args.append(a)
            return ('named', g[1], tuple(args)), i
        if e in (0x13, 0x1e):
            n, i = cuint(b, i); return ('var', n), i
        if e == 0x1d:
            a, i = s.sigtype(b, i); return ('szarray', a), i
        if e == 0x10:
            a, i = s.sigtype(b, i); return ('byref', a), i
        if e == 0x0f:
            a, i = s.sigtype(b, i); return ('prim', 'u8'), i
        raise ValueError(f'sig elem {e:#x}')

    def load(s):
        t = s.t
        TD = t.TypeDef.rows
        attrs = {}
        for c in t.CustomAttribute.rows:
            try:
                an = c.Type.row.Class.row.TypeName if c.Type.table.name == 'MemberRef' else c.Type.row.Name
            except Exception:
                continue
            attrs.setdefault((c.Parent.table.name, c.Parent.row_index), []).append((an, c.Value.value))
        ifaceimpl = {}
        for k, r in enumerate(t.InterfaceImpl.rows if t.InterfaceImpl else [], 1):
            dflt = any(a == 'DefaultAttribute' for a, _ in attrs.get(('InterfaceImpl', k), []))
            ifaceimpl.setdefault(r.Class.row_index, []).append((s.ci(r.Interface), dflt))
        ngen = {}
        for g in (t.GenericParam.rows if t.GenericParam else []):
            if g.Owner.table.name == 'TypeDef':
                ngen[g.Owner.row_index] = ngen.get(g.Owner.row_index, 0) + 1
        params = t.Param.rows if t.Param else []
        for k, r in enumerate(TD, 1):
            if not r.TypeNamespace: continue
            name = f'{r.TypeNamespace}.{r.TypeName}'
            ext = s.ci(r.Extends) if r.Extends and r.Extends.row_index else None
            if r.Flags.tdInterface: kind = 'interface'
            elif ext == 'System.Enum': kind = 'enum'
            elif ext == 'System.ValueType': kind = 'struct'
            elif ext == 'System.MulticastDelegate': kind = 'delegate'
            elif ext == 'System.Attribute': continue
            else: kind = 'class'
            d = dict(kind=kind, guid=None, methods=[], ifaces=[], fields=[], ngen=ngen.get(k, 0), statics=[])
            for an, v in attrs.get(('TypeDef', k), []):
                if an == 'GuidAttribute':
                    a, b2, c2 = struct.unpack_from('<IHH', v, 2)
                    d['guid'] = uuid.UUID(fields=(a, b2, c2, v[10], v[11], int.from_bytes(v[12:18], 'big')))
                elif an in ('StaticAttribute', 'ActivatableAttribute', 'ComposableAttribute'):
                    d['statics'].append(v)
            d['ifaces'] = ifaceimpl.get(k, [])
            for fi in (r.FieldList or []):
                f = fi.row
                ft, _ = s.sigtype(f.Signature.value, 1)
                if f.Name == 'value__': d['underlying'] = ft[1]
                elif not f.Flags.fdStatic: d['fields'].append(ft)
            for mi in (r.MethodList or []):
                m = mi.row
                b = m.Signature.value
                i = 1
                cnt, i = cuint(b, i)
                ret, i = s.sigtype(b, i)
                ps = []
                for _ in range(cnt):
                    p, i = s.sigtype(b, i); ps.append(p)
                outs = {}
                for pi in (m.ParamList or []):
                    p = pi.row
                    if p.Sequence: outs[p.Sequence - 1] = bool(p.Flags.pdOut)
                d['methods'].append((m.Name, [(p, outs.get(j, False)) for j, p in enumerate(ps)], ret))
            db[name] = d

def subst(ty, args):
    if ty[0] == 'var': return args[ty[1]]
    if ty[0] == 'named': return ('named', ty[1], tuple(subst(a, args) for a in ty[2]))
    if ty[0] in ('szarray', 'byref'): return (ty[0], subst(ty[1], args))
    return ty

def parse_statics(v):
    out, i = [], 2
    while i < len(v):
        n = v[i]
        if 0 < n < 0x80 and i + 1 + n <= len(v):
            try:
                s = v[i + 1:i + 1 + n].decode()
                if s in db and db[s]['kind'] == 'interface':
                    out.append(s); i += 1 + n; continue
            except UnicodeDecodeError:
                pass
        i += 1
    return out

def default_iface(name):
    d = db[name]
    for n, dflt in d['ifaces']:
        if dflt: return n
    return d['ifaces'][0][0] if d['ifaces'] else None

def sigstr(ty):
    k = ty[0]
    if k == 'prim': return ty[1]
    if k == 'string': return 'string'
    if k == 'object': return 'cinterface(IInspectable)'
    n, args = ty[1], ty[2]
    d = db[n]
    if args:
        return 'pinterface({%s};%s)' % (d['guid'], ';'.join(sigstr(a) for a in args))
    if d['kind'] == 'interface': return '{%s}' % d['guid']
    if d['kind'] == 'delegate': return 'delegate({%s})' % d['guid']
    if d['kind'] == 'enum': return 'enum(%s;%s)' % (n, d['underlying'])
    if d['kind'] == 'struct': return 'struct(%s;%s)' % (n, ';'.join(sigstr(f) for f in d['fields']))
    di = default_iface(n)
    return 'rc(%s;%s)' % (n, sigstr(di if isinstance(di, tuple) else ('named', di, ())))

def iid(ty):
    if not ty[2]: return db[ty[1]]['guid']
    return uuid.uuid5(PINS, sigstr(ty))

def size_align(ty):
    k = ty[0]
    if k == 'prim': s = PSIZE[ty[1]]; return s, min(s, 8) if ty[1] != 'g16' else 4
    if k != 'named' or ty[2]: return 8, 8
    d = db.get(ty[1])
    if not d: return 8, 8
    if d['kind'] == 'enum': return 4, 4
    if d['kind'] == 'struct':
        off, al = 0, 1
        for f in d['fields']:
            s, a = size_align(f)
            off = (off + a - 1) // a * a + s; al = max(al, a)
        return (off + al - 1) // al * al, al
    return 8, 8

ctypes = {}
ctype_defs = []
ifaces = {}
iface_defs = []
funcs = {}
queue = []

def tykey(ty): return ty

def is_objtype(ty):
    if ty[0] != 'named' or ty[1] not in db: return False
    d = db[ty[1]]
    if d['kind'] == 'interface': return d['guid'] is not None
    return d['kind'] == 'class' and not ty[2] and default_iface(ty[1]) is not None

def iface_closure(ty, acc):
    if ty in acc or ty[1] not in db: return
    acc.append(ty)
    for n, _ in db[ty[1]]['ifaces']:
        sub = n if isinstance(n, tuple) else ('named', n, ())
        iface_closure(subst(sub, ty[2]), acc)

def ctype_for(ty):
    d = db[ty[1]]
    if d['kind'] == 'class':
        key = ('class', ty[1])
        if key in ctypes: return ctypes[key]
        lst, dflt = [], None
        for n, isd in d['ifaces']:
            sub = n if isinstance(n, tuple) else ('named', n, ())
            if isd and dflt is None: dflt = sub
            iface_closure(sub, lst)
        di = lst.index(dflt) if dflt in lst else 0
        name = ty[1]
    else:
        key = ('iface', ty)
        if key in ctypes: return ctypes[key]
        lst = []
        iface_closure(ty, lst)
        di, name = 0, ty[1]
    ctypes[key] = len(ctype_defs)
    ctype_defs.append((name, lst, di))
    for t in lst: iface_idx(t)
    return ctypes[key]

def iface_idx(ty):
    if ty in ifaces: return ifaces[ty]
    ifaces[ty] = len(iface_defs)
    iface_defs.append([ty, None])
    queue.append(ty)
    return ifaces[ty]

def writer(ty, slot):
    p = f'a{slot}'
    if ty[0] in ('string', 'object', 'szarray'): return f'if({p})*(void**){p}=0;'
    if ty[0] == 'prim' or (ty[0] == 'named' and ty[1] in db and db[ty[1]]['kind'] in ('enum', 'struct') and not ty[2]):
        return f'if({p})memset((void*){p},0,{size_align(ty)[0]});'
    if is_objtype(ty) and all(a[0] != 'var' for a in ty[2]):
        try:
            c = ctype_for(ty)
            return f'if({p})*(void**){p}=mk(&CT[{c}]);'
        except (KeyError, TypeError, AttributeError):
            pass
    return f'if({p})*(void**){p}=0;'

def gen_method(owner, name, params, ret):
    slot, body = 1, []
    for ty, out in params:
        if ty[0] == 'byref':
            inner = ty[1]
            if inner[0] == 'szarray':
                body.append(f'if(a{slot})*(UINT32*)a{slot}=0;'); body.append(writer(('object',), slot + 1)); slot += 2
            else:
                body.append(writer(inner, slot)); slot += 1
        elif ty[0] == 'szarray':
            slot += 2
        else:
            slot += 1
    if ret[0] == 'szarray':
        body.append(f'if(a{slot})*(UINT32*)a{slot}=0;'); body.append(writer(('object',), slot + 1)); slot += 2
    elif ret[0] != 'void':
        body.append(writer(ret, slot)); slot += 1
    gdef = owner[1]
    if name == 'put_Completed' and gdef.startswith('Windows.Foundation.IAsync'):
        body = ['if(a1)((HRESULT(WINAPI*)(void*,void*,int))(*(void***)a1)[3])((void*)a1,t,1);']
    if name == 'get_Status' and gdef == 'Windows.Foundation.IAsyncInfo':
        body = ['if(a1)*(int*)a1=1;']
    nargs = max(slot - 1, 0)
    sig = 'tear*t' + ''.join(f',UINT_PTR a{i}' for i in range(1, nargs + 1))
    code = f'static HRESULT WINAPI F({sig}){{{"".join(body)}return S_OK;}}'
    if code not in funcs: funcs[code] = f'f{len(funcs)}'
    return funcs[code]

def process_queue():
    while queue:
        ty = queue.pop()
        d = db[ty[1]]
        fns = [gen_method(ty, n, [(subst(p, ty[2]), o) for p, o in ps], subst(r, ty[2])) for n, ps, r in d['methods']]
        iface_defs[ifaces[ty]][1] = fns

def cguid(u):
    f = u.fields
    b = u.bytes[8:]
    return '{0x%08x,0x%04x,0x%04x,{%s}}' % (f[0], f[1], f[2], ','.join('0x%02x' % x for x in b))

def main():
    classes_file, outdir, *paths = sys.argv[1:]
    for p in paths: Mod(p).load()
    want = [l.strip() for l in open(classes_file) if l.strip()]
    stubbed, factories = [], []
    for c in want:
        d = db.get(c)
        if not d or d['kind'] != 'class': continue
        inst = ctype_for(('named', c, ())) if default_iface(c) else None
        sts = [s for v in d['statics'] for s in parse_statics(v)]
        lst = []
        for s in sts: iface_closure(('named', s, ()), lst)
        for t in lst: iface_idx(t)
        ctypes[('factory', c)] = len(ctype_defs)
        ctype_defs.append((c, lst, -1))
        factories.append((c, len(ctype_defs) - 1, inst))
        stubbed.append(c)
    process_queue()
    iids = []
    for ty, _ in iface_defs:
        try: iids.append(iid(ty))
        except Exception as e:
            iids.append(uuid.UUID(int=0))
    with open(f'{outdir}/winrtstubs_gen.h', 'w') as o:
        o.write('extern const ctype CT[];\n')
        for code, fn in funcs.items(): o.write(code.replace(' F(', f' {fn}(', 1) + '\n')
        for k, (ty, fns) in enumerate(iface_defs):
            o.write(f'static void *V{k}[]={{qi,addref,release,getiids,getname,gettrust{"".join(","+f for f in fns)}}};\n')
        o.write('static const GUID IIDS[]={%s};\n' % ','.join(cguid(u) for u in iids))
        o.write('static void **const VT[]={%s};\n' % ','.join(f'V{k}' for k in range(len(iface_defs))))
        for k, (name, lst, di) in enumerate(ctype_defs):
            o.write(f'static const int CI{k}[]={{{",".join(str(ifaces[t]) for t in lst) or "-1"}}};\n')
        o.write('const ctype CT[]={%s};\n' % ','.join(
            f'{{L"{name}",{len(lst)},CI{k},{di}}}' for k, (name, lst, di) in enumerate(ctype_defs)))
        o.write('static const fac_t FAC[]={%s};\n' % ','.join(
            f'{{L"{c}",{fi},{inst if inst is not None else -1}}}' for c, fi, inst in factories))
        o.write(f'#define NFAC {len(factories)}\n')
    with open(f'{outdir}/winrtstubs.reg', 'w') as o:
        o.write('Windows Registry Editor Version 5.00\r\n\r\n')
        for c in stubbed:
            o.write(f'[HKEY_LOCAL_MACHINE\\Software\\Microsoft\\WindowsRuntime\\ActivatableClassId\\{c}]\r\n'
                    '"DllPath"="C:\\\\windows\\\\system32\\\\winrtstubs.dll"\r\n"ActivationType"=dword:00000000\r\n"Threading"=dword:00000000\r\n\r\n')
    print(f'{len(stubbed)} classes, {len(iface_defs)} interfaces, {len(funcs)} functions', file=sys.stderr)

if __name__ == '__main__':
    main()
