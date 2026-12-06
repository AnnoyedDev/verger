<div align="center">

<img src="docs/logo.png" width="96" alt="">

# Verger

Windows 版 Apple Music を、Wine を使って Linux で。

[English](README.md) | [Français](README.fr.md) | **日本語**

[![ライセンス: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-1689C6)](LICENSE)

</div>

> 非公式プロジェクトで、Apple・Microsoft とは関係ありません。両社のコードは含まれていないので、アプリ本体はご自身で用意してください。

## できること・できないこと

サインインからライブラリ、非公開プレイリスト、検索、ラジオ、曲の再生（ロスレス ALAC を含む）まで使えます。歌詞、再生キュー、音量、設定画面、ウィンドウのサイズ変更、マウスホイールも動きます。Noto フォントがあれば、日本語などの曲名も正しく表示されます。

まだ動かないのは、右クリックメニュー、ダブルクリックでの再生、プログレスバーでのシーク、ミニプレーヤー、メディアキー、アニメーションするアートワーク、ウィンドウボタンのホバー色、なめらかなスクロールです。

## 仕組み

アプリが必要とする WinRT・WinUI 3・DirectComposition の一部が Wine にはありません。その穴を Rust 製の `stubs/amshim` が埋めます。Wine で正しく動かないインポートは `stubs/pkgshim.c` が差し替え（一覧は `stubs/missing.h`）、アプリが読み込むだけで使わない WinRT クラスは `stubs/gen.py` が空の実装として生成します。メモリ上のパッチはアプリのバージョン 1.1540.23041.0 専用で、書き込む前にバイト列を確かめ、別のビルドには手を出しません。

## セットアップ

用意するもの：`wine/` に入れた wine-tkg 11.18（staging、ntsync）、`x86_64-pc-windows-gnu` ターゲット付きの Rust、mingw-w64、`widl`、`fontTools` 入りの Python 3、ご自身の `AppleMusic.msixbundle`（1.1540.23041.0）、そして [`stubs/redist/README.ja.md`](stubs/redist/README.ja.md) で説明している Microsoft のファイル 3 種類。

```sh
mkdir bundle app
unzip AppleMusic.msixbundle -d bundle
unzip bundle/MusicPackage_*_x64.msix -d app
./env.sh wineboot -i
stubs/build.sh
```

## 使い方

```sh
./apple-music.sh            # 起動
./env.sh wineserver -k      # 終了（固まったときもこれで復帰）
```

ログは `logs/` に残ります。アカウント関連の情報が入っているので、人に渡す前に中身を確認してください。`./record-audio.sh` を使うと、再生中の音を FLAC で `recordings/` に録音でき、Spek などで音質を確かめられます。

開発者向け：テストは `cd stubs/amshim && cargo test --lib --target x86_64-unknown-linux-gnu`、詳しいトレースは `AMSHIM_TRACE=1` で出せます。

## ライセンス

[PolyForm Noncommercial 1.0.0](LICENSE)。営利目的でなければ、使うのも改変するのも配布するのも自由です。Apple Music と Apple は Apple Inc. の商標、Windows と WinUI は Microsoft の商標です。
