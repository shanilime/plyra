# Plyra

A modern, native, open-source chess platform.

Everything chess. No compromises.

Plyra aims to become a free, fast and extensible alternative to legacy chess
software, combining analysis, databases, training and engine competitions.

## Status

Early development (0.0.1). The native application opens in a dark analysis workspace with a static
starting-position board preview and game and engine panels. Legal moves and
engine integration are not implemented yet.

## Development

The application uses Rust 2024, GPUI and GPUI Component via GPUI Kit. It does
not use a browser for its interface.

On NixOS (or Linux with Nix and flakes enabled):

```sh
nix develop
cargo run
```

A graphical Wayland or X11 session and compatible Vulkan driver are required on
Linux. To inspect the driver in the development shell, run
`vulkaninfo --summary`. The loader alone does not provide a GPU driver.

On Windows, install Rustup, the Visual Studio C++ build tools with a Windows
SDK, and CMake; then run `cargo run` with the MSVC Rust toolchain.

The first build downloads and compiles dependencies and can be lengthy.
Both Cargo.lock and flake.lock are committed. Update them deliberately and
verify the resulting build before committing dependency upgrades.

The window should support navigation between Home, Analysis and Settings.
Use Settings to switch between light and dark themes for the current session.
Use Flip board to reverse the board preview orientation.

Checks:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

See [roadmap](docs/ROADMAP.md) and [development guidelines](AGENTS.md).

## License

Plyra source code: GPL-3.0-or-later. See [LICENSE](LICENSE).

The bundled Staunty chess pieces are by sadsnake1 and are licensed separately
under CC BY-NC-SA 4.0. See [artwork attribution](assets/pieces/staunty/NOTICE.md).
The artwork has noncommercial-use restrictions; the source code does not.
