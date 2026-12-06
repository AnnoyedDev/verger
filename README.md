<div align="center">

<img src="docs/logo.png" width="96" alt="">

# Verger

Apple Music for Windows, running on Linux through Wine.

**English** | [Français](README.fr.md) | [日本語](README.ja.md)

[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-1689C6)](LICENSE)

</div>

> Unofficial and not affiliated with Apple or Microsoft. There is no Apple or Microsoft code in this repository: you bring your own copy of the app.

## Status

Working: sign-in, library, private playlists, search, radio, song playback (HTTP and HLS) with lossless (ALAC), lyrics, queue, volume, settings, window resizing, mouse wheel, and non-Latin titles when Noto fonts are installed.

Not yet: right-click menus, double-click to play, seeking from the progress bar, the mini player, media keys, animated covers, hover colors on the window buttons, smooth scrolling.

## How it works

Wine lacks parts of WinRT, WinUI 3 and DirectComposition that the app needs. `stubs/amshim` (Rust) provides them, `stubs/pkgshim.c` patches imports Wine gets wrong (listed in `stubs/missing.h`), and `stubs/gen.py` generates empty versions of the WinRT classes the app touches without using. A few in-memory patches target the DLLs shipped with app version 1.1540.23041.0; they check the bytes first and skip any other build.

## Setup

You need wine-tkg 11.18 (staging, ntsync) installed in `wine/`, Rust with the `x86_64-pc-windows-gnu` target, mingw-w64, `widl`, Python 3 with `fontTools`, your own `AppleMusic.msixbundle` (1.1540.23041.0), and three Microsoft files described in [`stubs/redist/README.md`](stubs/redist/README.md).

```sh
mkdir bundle app
unzip AppleMusic.msixbundle -d bundle
unzip bundle/MusicPackage_*_x64.msix -d app
./env.sh wineboot -i
stubs/build.sh
```

## Usage

```sh
./apple-music.sh            # start
./env.sh wineserver -k      # quit, or recover after a freeze
```

Logs go to `logs/` and include account traces, so read them before sharing. `./record-audio.sh` saves what the app plays as FLAC in `recordings/`, for a spectrum analyzer such as Spek.

Tests: `cd stubs/amshim && cargo test --lib --target x86_64-unknown-linux-gnu`. Set `AMSHIM_TRACE=1` for detailed traces.

## License

[PolyForm Noncommercial 1.0.0](LICENSE): use, modify and share it freely, except for commercial purposes. Apple Music and Apple are trademarks of Apple Inc.; Windows and WinUI are trademarks of Microsoft.
