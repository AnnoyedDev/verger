#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"
R=0; for p in $(pgrep -x AppleMusic.exe); do [ "$(readlink /proc/$p/cwd)" = "$D/app" ] && R=1; done; pgrep -f AMPLibraryAgent.exe >/dev/null || R=0
[ $R = 0 ] && "$D/env.sh" wineserver -k 2>/dev/null && "$D/env.sh" wineserver -w 2>/dev/null
mkdir -p "$D/logs"; [ -f "$D/logs/last-run.log" ] && mv "$D/logs/last-run.log" "$D/logs/prev-run.log"
export WINEDEBUG="${WINEDEBUG:-fixme-all,err+all,warn+debugstr,warn+seh,warn+cryptnet,warn+chain,warn+secur32}"
L=1; gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance color-scheme 2>/dev/null | grep -q "uint32 1" && L=0
"$D/env.sh" wine reg add 'HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' /v AppsUseLightTheme /t REG_DWORD /d $L /f >/dev/null 2>&1
B=(); python3 -c "import gi" 2>/dev/null && B=(python3 "$D/stubs/mpris.py")
cd "$D/app" && "${B[@]}" "$D/env.sh" wine AppleMusic.exe "$@" 2>&1 | tee "$D/logs/last-run.log"
