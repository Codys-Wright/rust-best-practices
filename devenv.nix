# This repo's environment on top of devenv-fleet/rust (the fleet's stable
# 1.99.1, mold, kache-safe env):
#
#   cargo …              stable, the fleet toolchain
#   nightly cargo …      the newest nightly that has every component below,
#                        building into target/nightly so it never evicts
#                        stable's artifacts
#   hyperfine            for timing rebuilds
{ pkgs, lib, inputs, ... }:
let
  nightlyPkgs = pkgs.extend inputs.rust-overlay-nightly.overlays.default;
  nightly = nightlyPkgs.rust-bin.selectLatestNightlyWith (t: t.default.override {
    extensions = [ "rust-src" "clippy" "rustfmt" "rustc-codegen-cranelift-preview" ];
  });
in
{
  # alsa-lib: MIDI output in examples/daw-lite (midir).
  # webkitgtk and friends: the daw-lite desktop app (a Dioxus webview window).
  packages = [
    pkgs.hyperfine
    pkgs.alsa-lib
    pkgs.webkitgtk_4_1
    pkgs.gtk3
    pkgs.libsoup_3
    pkgs.xdotool
    pkgs.glib
    pkgs.glib-networking
    pkgs.openssl # dioxus-desktop links it (through native-tls)
    pkgs.pkg-config
  ];

  # Builds go to the dev drive, not the main disk (fleet project-drives rule).
  env.CARGO_TARGET_DIR = "/run/media/Development/scratch/rust-best-practices-target";
  env.NIGHTLY_TOOLCHAIN = "${nightly}";

  scripts.nightly = {
    description = "Run a command with the nightly toolchain first on PATH";
    exec = ''
      export PATH="${nightly}/bin:$PATH"
      export RUSTC="${nightly}/bin/rustc" RUSTDOC="${nightly}/bin/rustdoc"
      export CARGO_TARGET_DIR="''${CARGO_TARGET_DIR:-$DEVENV_ROOT/target}/nightly"
      exec "$@"
    '';
  };

  enterTest = ''
    cargo --version | grep -q '1.99.1'
    nightly rustc --version | grep -q nightly
  '';
}
