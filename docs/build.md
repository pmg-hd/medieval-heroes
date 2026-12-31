# Building Medieval Heroes

Install stable Rust with [rustup](https://rustup.rs/) and put CMake on your `PATH`. Cargo fetches the locked SDL3 source crate and compiles it with CMake for static linking. The game embeds its assets and does not require a separate SDL3 installation. The initial build needs network access unless the dependencies are already cached.

## Platform setup

- **Windows x64** — Install Visual Studio Build Tools with Desktop development with C++ and the Windows SDK. Use the `x86_64-pc-windows-msvc` Rust host. If the linker cannot find `link.exe`, check the C++ workload and reopen an x64 Developer PowerShell window.
- **Linux x64** — Install a C/C++ toolchain, pkg-config, and the X11, Wayland, graphics and audio headers. The [Ubuntu install step](../.github/workflows/ci.yml) lists the packages used in CI. See the [SDL Linux guide](https://wiki.libsdl.org/SDL3/README-linux) for other distributions. Missing headers can disable a desktop backend during configuration. After installing them, run `cargo clean -p sdl3-sys --release` and rebuild.
- **macOS** — Install Xcode Command Line Tools with `xcode-select --install`. Install CMake separately. Use a native terminal and a matching Rust toolchain on Apple silicon to avoid mixing ARM64 and Intel libraries.

## Build and verify

Run these commands from the repository root.

```sh
cargo build --locked --release
cargo test --locked --release --all-targets
cargo run --locked --release
```

The executable is `target/release/medieval-heroes` with a `.exe` suffix on Windows. Once the release build is complete, you can run it directly offline.

[CI](../.github/workflows/ci.yml) builds and tests on Windows x64, Ubuntu x64 and macOS ARM64. Windows also checks formatting and Clippy warnings. To review the renderer locally, run `cargo run --locked --release -- --qa` in a graphical desktop session with a compatible GPU driver. Review the PNG captures in `qa/` against the [arena checklist](arenas.md). Hosted build jobs skip the interactive renderer.
