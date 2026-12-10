<div align="center">

<img src="docs/logo.png" width="96" alt="">

# Verger

Apple Music for Windows, running on Linux through Wine.

**English** | [Français](README.fr.md) | [日本語](README.ja.md)

[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-1689C6)](LICENSE)

</div>

> Unofficial and not affiliated with Apple or Microsoft. This repository contains no Apple or Microsoft code: you bring your own copy of the app, and the setup script downloads the rest from official sources.

## Status

Working: sign-in, library, private playlists, search, radio, playback (HTTP and HLS) including lossless ALAC, lyrics, queue, right-click menus, double-click to play, artist and album links, carousel arrows, drag and drop to playlists and the queue, seeking, smooth scrolling, the mini player, media keys and the desktop media controls (MPRIS, needs python-gobject), volume, settings, window resizing, mouse wheel, non-Latin titles.

Not yet: animated covers, the mini player's button back to the main window (click the main window in the taskbar instead), dragging along the progress bar from the track (click it or grab the handle: a fast drag can crash the audio agent, then restart the app).

## Install

### 1. Get the app

You need the Microsoft Store package of Apple Music, version **1.1792.39941.0** (product ID `9PFHDD62MXS1`). On Windows, the Store downloads it for you; from Linux, a site such as store.rg-adguard.net lists the direct links to Microsoft's servers for that product ID. Take the file named like `AppleInc.AppleMusicWin_1.1792.39941.0_neutral_~_nzyj5cx40ttqa.msixbundle`.

Other versions start, but the in-memory patches are skipped for them, so expect the mouse wheel and closing during playback to break.

### 2. Run the setup

```sh
git clone https://github.com/AnnoyedDev/verger
cd verger
./setup.sh ~/Downloads/AppleInc.AppleMusicWin_1.1792.39941.0_neutral_~_nzyj5cx40ttqa.msixbundle
```

The script does everything in one go and can be run again safely:

1. installs the build tools and libraries with your package manager (it asks for `sudo`);
2. downloads Wine 11.18 staging-tkg ([Kron4ek](https://github.com/Kron4ek/Wine-Builds), checksum pinned) into `wine/`;
3. unpacks the app into `app/`;
4. fetches the three Microsoft components described in [`stubs/redist/README.md`](stubs/redist/README.md);
5. creates the Wine prefix, builds the shims and installs WebView2;
6. points you to [Apple's terms](https://www.apple.com/legal/internet-services/itunes/), which the app asks you to accept on first launch (`--accept-eula` records your acceptance instead).

About 2 GB of disk space is needed.

### Your distribution

**Arch Linux and derivatives**: nothing to prepare, `setup.sh` uses `pacman`. If you have the `rust` package, accept its replacement by `rustup`.

**Debian, Ubuntu and derivatives**: nothing to prepare, `setup.sh` uses `apt`. When your release has no `rustup` package, the script installs it from rustup.rs.

**NixOS**: `setup.sh`, `env.sh` and `apple-music.sh` enter the FHS environment from `shell.nix` on their own. Add this to `configuration.nix`, then `sudo nixos-rebuild switch`:

```nix
boot.kernelModules = [ "ntsync" ];
services.udev.extraRules = ''KERNEL=="ntsync", MODE="0666"'';
services.pipewire = { enable = true; pulse.enable = true; };
hardware.graphics.enable = true;
fonts.packages = with pkgs; [ noto-fonts noto-fonts-cjk-sans ];
```

**Other distributions**: install the equivalents of `rustup`, the MinGW-w64 cross compiler for x86_64 (gcc, binutils, winpthreads), Python 3 with fontTools, `unzip`, `7z`, `cabextract`, `curl`, `xz`, `pactl`, Noto fonts, and Wine's runtime libraries (freetype, fontconfig, gnutls, Vulkan loader, Wayland, xkbcommon, PulseAudio, ALSA, Mesa). Then run `./setup.sh --no-deps <msixbundle>`.

## Usage

```sh
./apple-music.sh            # start
./env.sh wineserver -k      # quit, or recover after a freeze
```

Logs go to `logs/` and include account traces: read them before sharing. `./record-audio.sh` saves what the app plays as FLAC in `recordings/`, to check the quality in a spectrum analyzer such as Spek.

To uninstall, delete the folder. Everything, including your Apple session, lives inside it.

## Troubleshooting

| Symptom | Fix |
| --- | --- |
| The window stays frozen | `./env.sh wineserver -k`, then start again |
| No sound | check that PipeWire or PulseAudio runs (`pactl info`) |
| Asian titles show as boxes | install the Noto CJK fonts |
| `setup.sh` stops on a checksum error | delete `.setup-downloads/` and run it again |

Lines such as `err:combase:RoGetActivationFactory Failed to find library` or `Wayland compositor doesn't support` are normal Wine noise.

## How it works

Wine lacks parts of WinRT, WinUI 3 and DirectComposition that the app needs. `stubs/amshim` (Rust) provides them, `stubs/pkgshim.c` patches imports Wine gets wrong (listed in `stubs/missing.h`), and `stubs/gen.py` generates empty versions of the WinRT classes the app opens without using. The in-memory patches target the DLLs of version 1.1792.39941.0 and check the bytes before writing.

For development: `stubs/build.sh` rebuilds and reinstalls the shims, `cd stubs/amshim && cargo test --lib --target x86_64-unknown-linux-gnu` runs the tests, and `AMSHIM_TRACE=1` enables detailed traces.

## License

[PolyForm Noncommercial 1.0.0](LICENSE): use, modify and share it freely, except for commercial purposes. Apple Music and Apple are trademarks of Apple Inc.; Windows and WinUI are trademarks of Microsoft.
