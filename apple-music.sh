#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$D/logs"; [ -f "$D/logs/last-run.log" ] && mv "$D/logs/last-run.log" "$D/logs/prev-run.log"
export WINEDEBUG="${WINEDEBUG:-fixme-all,err+all,warn+debugstr,warn+seh,warn+cryptnet,warn+chain,warn+secur32}"
cd "$D/app" && "$D/env.sh" wine AppleMusic.exe "$@" 2>&1 | tee "$D/logs/last-run.log"
