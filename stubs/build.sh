#!/bin/bash
set -euo pipefail
S="$(cd "$(dirname "$0")" && pwd)"
export PATH="$S/../wine/bin:$PATH"
SYS="$S/../prefix/drive_c/windows/system32"
CC="x86_64-w64-mingw32-gcc -O2 -shared -s"
cd "$S"
$CC -o pkgshim.dll pkgshim.c -lpsapi
$CC -o Windows.Globalization.NumberFormatting.dll nst.c -lruntimeobject
$CC -o winrtstubs.dll winrtstubs.c -lruntimeobject
I="$S/../wine/include/wine/windows"
(cd inspps && widl -I "$I" -m64 -p -o inspectable_p.c "$I/inspectable.idl" && widl -I "$I" -m64 -u -o inspectable_i.c "$I/inspectable.idl" \
  && widl -I "$I" -I. -m64 -h -o winrtps.h winrtps.idl && widl -I "$I" -I. -m64 -p -o winrtps_p.c winrtps.idl && widl -I "$I" -I. -m64 -u -o winrtps_i.c winrtps.idl \
  && widl -I "$I" -m64 --dlldata-only -o dlldata.c inspectable winrtps && x86_64-w64-mingw32-dlltool -d combase.def -l libcombase.a \
  && $CC -DPROXY_DELEGATION -I"$I" -o inspps.dll inspectable_p.c inspectable_i.c winrtps_p.c winrtps_i.c dlldata.c -L. -lrpcrt4 -lole32 -loleaut32 -lcombase -luuid)
(cd amshim && cargo build --release -q)
(cd missingdlls && cargo build --release -q)
cp inspps/inspps.dll pkgshim.dll Windows.Globalization.NumberFormatting.dll winrtstubs.dll amshim/target/x86_64-pc-windows-gnu/release/amshim.dll "$SYS/"
cp redist/d3dcompiler_47.dll "$SYS/"
cp redist/vcrt/*.dll "$SYS/"
mkdir -p "$SYS/../Fonts" && cp redist/fonts/*.ttf "$SYS/../Fonts/"
for n in webauthn bcp47mrm elscore; do cp missingdlls/target/x86_64-pc-windows-gnu/release/missingdlls.dll "$SYS/$n.dll"; done
APP="$("$S/../env.sh" wine winepath -w "$S/../app" 2>/dev/null | tr -d '\r')"
{
  echo 'Windows Registry Editor Version 5.00'
  A="${APP//\\/\\\\}"
  echo; echo '[HKEY_CLASSES_ROOT\CLSID\{68E7097C-F969-4006-AAC3-95115F0ED1C4}]'; echo '@="AMP.Core.IAMPMusicLibrary"'
  echo; echo '[HKEY_CLASSES_ROOT\CLSID\{68E7097C-F969-4006-AAC3-95115F0ED1C4}\LocalServer32]'; echo "@=\"\\\"$A\\\\AMPLibraryAgent.exe\\\"\""
  echo; echo '[HKEY_CLASSES_ROOT\CLSID\{F707A913-E0CE-4FD4-BCE3-425DD153285B}\InprocServer32]'; echo "@=\"$A\\\\AMPLibraryAgent.Proxies.dll\""; echo '"ThreadingModel"="Both"'
  echo; echo '[HKEY_CLASSES_ROOT\CLSID\{AF86E2E0-B12D-4C6A-9C5A-D7AA65101E90}\InprocServer32]'; echo '@="inspps.dll"'; echo '"ThreadingModel"="Both"'
  echo; echo '[HKEY_CLASSES_ROOT\Interface\{AF86E2E0-B12D-4C6A-9C5A-D7AA65101E90}\ProxyStubClsid32]'; echo '@="{AF86E2E0-B12D-4C6A-9C5A-D7AA65101E90}"'
  for iid in B79A741F-7FB5-50AE-9E99-911201EC3D41 3E1FE603-F897-5263-B328-0806426B8A79 00000036-0000-0000-C000-000000000046; do
    echo; echo "[HKEY_CLASSES_ROOT\\Interface\\{$iid}\\ProxyStubClsid32]"; echo '@="{AF86E2E0-B12D-4C6A-9C5A-D7AA65101E90}"'
  done
  for iid in $(sed -n '/activatableClass.proxyStub/,/<\/ProxyStub>/p' "$S/../app/AppxManifest.xml" | grep -o 'InterfaceId="[^"]*"' | cut -d'"' -f2); do
    echo; echo "[HKEY_CLASSES_ROOT\\Interface\\{$iid}\\ProxyStubClsid32]"; echo '@="{F707A913-E0CE-4FD4-BCE3-425DD153285B}"'
  done
} > "$S/applib.reg"
for r in winrtstubs.reg amshim.reg applib.reg; do "$S/../env.sh" wine regedit /S "Z:$S/$r" 2>/dev/null; done
echo "shims installed in $SYS"
