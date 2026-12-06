<div align="center">

<img src="docs/logo.png" width="96" alt="">

# Verger

Faire tourner l'app Windows d'Apple Music sous Linux, avec Wine.

[English](README.md) | **Français** | [日本語](README.ja.md)

[![Licence : PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/licence-PolyForm%20Noncommercial%201.0.0-1689C6)](LICENSE)

</div>

> Projet indépendant, sans lien avec Apple ni Microsoft. Le dépôt ne contient le code d'aucun des deux : l'app, c'est vous qui la fournissez.

## Où en est le projet

On peut se connecter, parcourir sa bibliothèque et ses playlists privées, chercher, écouter la radio et les morceaux, y compris en lossless (ALAC). Les paroles, la file d'attente, le volume, les réglages, le redimensionnement et la molette marchent aussi, tout comme les titres en écritures non latines si les polices Noto sont installées.

Il manque encore les menus du clic droit, le double-clic pour lancer un morceau, le déplacement dans la barre de progression, le mini-lecteur, les touches multimédia, les pochettes animées, la couleur de survol des boutons de fenêtre et le défilement fluide.

## Comment ça marche

L'app a besoin de morceaux de WinRT, WinUI 3 et DirectComposition que Wine n'a pas. C'est le rôle de `stubs/amshim`, écrit en Rust. À côté, `stubs/pkgshim.c` corrige les imports que Wine gère mal (la liste est dans `stubs/missing.h`), et `stubs/gen.py` génère des classes WinRT vides pour celles que l'app ouvre sans s'en servir. Quelques patchs en mémoire visent la version 1.1540.23041.0 de l'app : chacun vérifie les octets avant d'écrire, et ne touche à rien sur une autre version.

## Installation

Prérequis : wine-tkg 11.18 (staging, ntsync) installé dans `wine/`, Rust avec la cible `x86_64-pc-windows-gnu`, mingw-w64, `widl`, Python 3 avec `fontTools`, votre propre `AppleMusic.msixbundle` (1.1540.23041.0), et trois fichiers Microsoft présentés dans [`stubs/redist/README.fr.md`](stubs/redist/README.fr.md).

```sh
mkdir bundle app
unzip AppleMusic.msixbundle -d bundle
unzip bundle/MusicPackage_*_x64.msix -d app
./env.sh wineboot -i
stubs/build.sh
```

## Utilisation

```sh
./apple-music.sh            # lancer
./env.sh wineserver -k      # quitter, ou débloquer après un gel
```

Chaque lancement écrit un log dans `logs/`. Il contient des traces du compte : relisez-le avant de le partager. Pour analyser le son dans Spek, `./record-audio.sh` enregistre ce que joue l'app en FLAC dans `recordings/`.

Côté développement, les tests se lancent avec `cd stubs/amshim && cargo test --lib --target x86_64-unknown-linux-gnu`, et `AMSHIM_TRACE=1` active les traces détaillées.

## Licence

Sous [PolyForm Noncommercial 1.0.0](LICENSE) : vous pouvez l'utiliser, le modifier et le partager, tant que ce n'est pas pour un usage commercial. Apple Music et Apple sont des marques d'Apple Inc. ; Windows et WinUI, des marques de Microsoft.
