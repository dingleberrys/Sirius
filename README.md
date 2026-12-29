# Sirius

Sirius uses Rust 2024, the standard library, and native Windows APIs.
It has no third-party dependencies and builds offline with a stable Rust
toolchain and a working linker.

## Run

On Windows, run `cargo run` or double-click `sirius.exe` to open the window.
Windows 11 draws the window shadow, rounded corners, and thin outline. The left sidebar
spans the full height and opens at 300 pixels wide.
The main area shows one ASCII shooting star at a time. Each pass takes
22 seconds. Increase `SECONDS_PER_PASS` in [sky.rs](src/window/sky.rs)
to slow the animation.
Drag anywhere inside to move the window, drag an edge or corner to resize it,
and press **Alt+F4** to close it.
Each launch starts at **1165 × 744** pixels. Change `WIDTH` and
`HEIGHT` in [src/window.rs](src/window.rs) to adjust the default.

On other platforms, running without arguments prints help in the terminal.
To run a terminal command on any platform, pass it after `--` in Cargo.

```powershell
cargo run -- info
cargo run -- --version
cargo run -- --help
```

The example `info` command prints the OS, CPU architecture, and working directory.
Sirius returns exit code 0 on success, 1 for an I/O failure, and 2 for invalid arguments.

## Build and check

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --locked --offline
.\target\release\sirius.exe info
```

On macOS and Linux, run `./target/release/sirius info` after building.

## Sidebar icons

The [icon set](assets/icons/preview.png) uses a 24 × 24 grid with rounded strokes.
Click the top-left sidebar icon to collapse the panel to 60 pixels.
Click it again to expand the sidebar. **New chat** opens a local draft field.
In the collapsed sidebar, use the speech bubble with a plus. Press **Esc** to
hide the draft. Reopening it restores the text until Sirius closes. Sending
messages is not connected. Both the header magnifier and the **Search** row
search the local draft. Press **Enter** to open a matching draft or **Esc**
to close search. Filter is a visual placeholder.
Edit the SVGs in [assets/icons](assets/icons) and run
`pwsh -File tools/export-icons.ps1` on Windows to regenerate the transparent
96 × 96 PNGs, preview, and opacity masks. Cargo embeds the masks in the app.
The export script is optional for building and running Sirius.

## Add a command

In [src/cli.rs](src/cli.rs), add a variant to `Command`, recognize it in
`parse`, and implement it in `Command::run`. Update `HELP` and add a test in
[tests/cli.rs](tests/cli.rs). The entry point in [src/main.rs](src/main.rs)
handles output errors and process exit codes.
