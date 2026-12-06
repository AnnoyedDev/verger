# Microsoft files

**English** | [Français](README.fr.md) | [日本語](README.ja.md)

`build.sh` copies three Microsoft components from this folder into the Wine prefix. I can't ship them, so here is where I got mine and why each one is needed.

`../../setup.sh` downloads and checks all of this for you; the commands below are what it runs.

## `d3dcompiler_47.dll`

The WinUI compositor (`dwmcorei.dll`) links its pixel shaders at run time with `D3DCreateFunctionLinkingGraph` and `D3DCreateLinker`, and Wine's built-in DLL returns `E_NOTIMPL` for both. I extracted Microsoft's DLL from the 64-bit Firefox 62.0.3 installer, the same source winetricks uses:

```sh
curl -LO "https://download-installer.cdn.mozilla.net/pub/firefox/releases/62.0.3/win64/ach/Firefox%20Setup%2062.0.3.exe"
7z e "Firefox Setup 62.0.3.exe" core/d3dcompiler_47.dll
sha256sum d3dcompiler_47.dll
# 0427b16ffb7d2f6f2d611cc9f0520f42c70bcbfbdc2fc0d47e8735fd1c79a308
```

The installer itself should hash to `721977f36c008af2b637aedd3f1b529f3cfed6feb10f68ebe17469acb1934986`.

## `fonts/segoeui*.ttf`

XAML asks for "Segoe UI" by default. I took Microsoft's open Selawik 1.01 font (OFL, metric-compatible) and renamed its family:

```sh
curl -LO https://github.com/microsoft/Selawik/releases/download/1.01/Selawik_Release.zip
unzip Selawik_Release.zip -d selawik
python3 ../segoe.py selawik fonts
```

## `vcrt/*.dll`

These are the x64 Visual C++ 2015–2022 runtime files (`vcruntime140.dll`, `vcruntime140_1.dll`, `msvcp140*.dll`). Wine's built-in `vcruntime140_1` crashes inside the C++ `catch` blocks of AMP.Services, so `env.sh` loads these first. I unpack them from Microsoft's official installer without running it:

```sh
curl -LO https://aka.ms/vs/17/release/vc_redist.x64.exe
cabextract -d outer vc_redist.x64.exe
for c in outer/*; do cabextract -d inner "$c"; done
mkdir -p vcrt
for f in vcruntime140 vcruntime140_1 msvcp140 msvcp140_1 msvcp140_2 msvcp140_atomic_wait msvcp140_codecvt_ids; do
  cp inner/$f.dll_amd64 vcrt/$f.dll
done
```
