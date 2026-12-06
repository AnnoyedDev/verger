{ pkgs ? import <nixpkgs> {} }:
let
  mingw = pkgs.pkgsCross.mingwW64;
  gcc = pkgs.writeShellScriptBin "x86_64-w64-mingw32-gcc" ''
    exec ${mingw.buildPackages.gcc}/bin/x86_64-w64-mingw32-gcc "$@" \
      -L${pkgs.lib.getLib mingw.windows.mcfgthreads}/lib \
      -L${pkgs.lib.getLib mingw.windows.pthreads}/lib -static
  '';
in
pkgs.buildFHSEnv {
  name = "verger-fhs";
  targetPkgs = p: with p; [
    rustup mingw.buildPackages.gcc (python3.withPackages (ps: [ ps.fonttools ]))
    git unzip p7zip cabextract curl xz which fontconfig
    pulseaudio ffmpeg flac
    freetype gnutls libunwind libGL vulkan-loader wayland libxkbcommon alsa-lib libpulseaudio
    libx11 libxext libxrandr libxi libxcursor libxfixes libxrender
  ];
  profile = ''
    export VERGER_FHS=1
    export PATH="${gcc}/bin:$HOME/.cargo/bin:$PATH"
  '';
  runScript = "bash";
}
