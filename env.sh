#!/bin/bash
D="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -e /etc/NIXOS ] && [ -z "${VERGER_FHS:-}" ]; then
  F="$(nix-build --no-out-link "$D/shell.nix")" || exit 1
  exec "$F/bin/verger-fhs" "$D/env.sh" "$@"
fi
export HOME="$D/home" XDG_CONFIG_HOME="$D/home/.config" XDG_DATA_HOME="$D/home/.local/share" XDG_CACHE_HOME="$D/home/.cache"
export WINEPREFIX="$D/prefix" WINEARCH=win64
export WINEDLLOVERRIDES="winemenubuilder.exe=d;mscoree=d;mshtml=d;vcruntime140,vcruntime140_1,msvcp140,msvcp140_1,msvcp140_2,msvcp140_atomic_wait,msvcp140_codecvt_ids=n,b${WINEDLLOVERRIDES:+;$WINEDLLOVERRIDES}"
export PATH="$D/wine/bin:$PATH"
mkdir -p "$HOME"
exec "$@"
