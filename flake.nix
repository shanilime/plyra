{
  description = "Plyra native desktop development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
    in {
      devShells = nixpkgs.lib.genAttrs systems (system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ (import rust-overlay) ];
          };
          rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          libraries = with pkgs; [
            fontconfig
            freetype
            wayland
            libxkbcommon
            libxcb
            libx11
            libxcursor
            libxi
            libxrandr
            libxrender
            libxfixes
            libxext
            vulkan-loader
            vulkan-headers
            openssl
            zstd
            glib
          ];
        in {
          default = pkgs.mkShell {
            nativeBuildInputs = with pkgs; [
              rust
              pkg-config
              cmake
              clang
              rustPlatform.bindgenHook
              vulkan-tools
            ];
            buildInputs = libraries;
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath libraries;
            RUST_BACKTRACE = "1";
          };
        });
    };
}
