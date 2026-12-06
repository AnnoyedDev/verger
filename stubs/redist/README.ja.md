# Microsoft のファイル

[English](README.md) | [Français](README.fr.md) | **日本語**

`build.sh` はこのフォルダーから Microsoft のコンポーネントを 3 つ Wine プレフィックスにコピーします。私には再配布できないので、自分がどこから入手したか、なぜ必要なのかをここにまとめておきます。

これらはすべて `../../setup.sh` が取得・検証します。以下は、スクリプトが実際に実行しているコマンドです。

## `d3dcompiler_47.dll`

WinUI のコンポジター（`dwmcorei.dll`）は、起動時に `D3DCreateFunctionLinkingGraph` と `D3DCreateLinker` でピクセルシェーダーをリンクします。Wine 内蔵の DLL はどちらにも `E_NOTIMPL` を返すため、私は winetricks と同じく、64 ビット版 Firefox 62.0.3 のインストーラーから Microsoft の DLL を取り出しました。

```sh
curl -LO "https://download-installer.cdn.mozilla.net/pub/firefox/releases/62.0.3/win64/ach/Firefox%20Setup%2062.0.3.exe"
7z e "Firefox Setup 62.0.3.exe" core/d3dcompiler_47.dll
sha256sum d3dcompiler_47.dll
# 0427b16ffb7d2f6f2d611cc9f0520f42c70bcbfbdc2fc0d47e8735fd1c79a308
```

インストーラー本体の SHA-256 は `721977f36c008af2b637aedd3f1b529f3cfed6feb10f68ebe17469acb1934986` です。

## `fonts/segoeui*.ttf`

XAML は標準で「Segoe UI」フォントを要求します。そこで私は、メトリクス互換で OFL ライセンスの Microsoft 製フォント Selawik 1.01 を使い、ファミリー名だけ書き換えています。

```sh
curl -LO https://github.com/microsoft/Selawik/releases/download/1.01/Selawik_Release.zip
unzip Selawik_Release.zip -d selawik
python3 ../segoe.py selawik fonts
```

## `vcrt/*.dll`

x64 版 Visual C++ 2015–2022 ランタイム（`vcruntime140.dll`、`vcruntime140_1.dll`、`msvcp140*.dll`）です。Wine 内蔵の `vcruntime140_1` は AMP.Services の C++ `catch` ブロックの中でクラッシュするので、`env.sh` がこちらを優先して読み込みます。私は Microsoft 公式のインストーラーを実行せずに、中身だけを取り出しています。

```sh
curl -LO https://aka.ms/vs/17/release/vc_redist.x64.exe
cabextract -d outer vc_redist.x64.exe
for c in outer/*; do cabextract -d inner "$c"; done
mkdir -p vcrt
for f in vcruntime140 vcruntime140_1 msvcp140 msvcp140_1 msvcp140_2 msvcp140_atomic_wait msvcp140_codecvt_ids; do
  cp inner/$f.dll_amd64 vcrt/$f.dll
done
```
