# Fichiers Microsoft

[English](README.md) | **Français** | [日本語](README.ja.md)

Ce dossier contient trois composants Microsoft que `build.sh` copie dans le préfixe Wine. Je n'ai pas le droit de les distribuer : voici d'où viennent les miens, et à quoi ils servent.

`../../setup.sh` télécharge et vérifie tout ça à votre place ; les commandes ci-dessous sont celles qu'il exécute.

## `d3dcompiler_47.dll`

Le compositeur de WinUI (`dwmcorei.dll`) assemble ses shaders au lancement avec `D3DCreateFunctionLinkingGraph` et `D3DCreateLinker`. Wine répond `E_NOTIMPL` aux deux. J'ai donc repris la DLL de Microsoft dans l'installeur 64 bits de Firefox 62.0.3, comme le fait winetricks :

```sh
curl -LO "https://download-installer.cdn.mozilla.net/pub/firefox/releases/62.0.3/win64/ach/Firefox%20Setup%2062.0.3.exe"
7z e "Firefox Setup 62.0.3.exe" core/d3dcompiler_47.dll
sha256sum d3dcompiler_47.dll
# 0427b16ffb7d2f6f2d611cc9f0520f42c70bcbfbdc2fc0d47e8735fd1c79a308
```

L'empreinte attendue de l'installeur : `721977f36c008af2b637aedd3f1b529f3cfed6feb10f68ebe17469acb1934986`.

## `fonts/segoeui*.ttf`

Par défaut, XAML demande la police « Segoe UI ». Je pars de Selawik 1.01, la police libre de Microsoft (licence OFL) qui a les mêmes métriques, et je renomme sa famille :

```sh
curl -LO https://github.com/microsoft/Selawik/releases/download/1.01/Selawik_Release.zip
unzip Selawik_Release.zip -d selawik
python3 ../segoe.py selawik fonts
```

## `vcrt/*.dll`

C'est le runtime Visual C++ 2015–2022 en x64 (`vcruntime140.dll`, `vcruntime140_1.dll`, `msvcp140*.dll`). La version intégrée à Wine de `vcruntime140_1` plante dans les blocs `catch` C++ d'AMP.Services ; `env.sh` charge donc ces fichiers en priorité. Je les sors de l'installeur officiel de Microsoft, sans l'exécuter :

```sh
curl -LO https://aka.ms/vs/17/release/vc_redist.x64.exe
cabextract -d outer vc_redist.x64.exe
for c in outer/*; do cabextract -d inner "$c"; done
mkdir -p vcrt
for f in vcruntime140 vcruntime140_1 msvcp140 msvcp140_1 msvcp140_2 msvcp140_atomic_wait msvcp140_codecvt_ids; do
  cp inner/$f.dll_amd64 vcrt/$f.dll
done
```
