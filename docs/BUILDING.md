# Building ASCII Circuit

## Requirements

- [Rust](https://rustup.rs), stable **1.92 or newer**. The project pins egui/eframe **0.34**, the newest version that builds with Rust 1.92; newer egui versions need Rust 1.95.
- Linux only, when building *on* Linux: the usual window-system headers, e.g. on Debian/Ubuntu
  `sudo apt install libxkbcommon-dev libgl1-mesa-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev`.

## Everyday commands

```sh
cargo run --release      # start the desktop app
cargo test               # unit tests and UI tests (simulated mouse and keyboard)
cargo test --release preview -- --ignored   # re-render the pictures in apps/ascii-circuit/web/ (needs a GPU: Metal, Vulkan or DX12)
cargo test --release readme_screenshots -- --ignored   # re-render the English README screenshots in docs/images/
```

On a synced folder (OneDrive, iCloud, Dropbox) set `CARGO_INCREMENTAL=0`: the sync tool can corrupt incremental build files, which shows up as strange linker errors. The packaging script does this automatically.

## Stand-alone packages

```sh
sh packaging/package.sh            # macOS + Windows + Linux (on a Mac)
sh packaging/package.sh mac        # only one platform: mac | windows | linux
```

The packages land in `release/`:

| File | Contents |
|---|---|
| `ASCII-Circuit-<v>-macOS-universal.dmg` | Disk image with the "drag to Applications" window. Holds `ASCII Circuit.app`: one binary for Apple Silicon and Intel (`lipo`), app icon (`.icns` made with `iconutil`), `Info.plist`, licences, ad-hoc code signature |
| `ASCII-Circuit-<v>-Windows-x64.zip` | `ASCII Circuit.exe` with embedded icon and version information. It uses only DLLs that ship with Windows 10/11. |
| `ASCII-Circuit-<v>-Linux-x86_64.tar.gz`, `…-Linux-arm64.tar.gz` | `ascii-circuit` (needs only glibc ≥ 2.28; X11/Wayland/OpenGL are loaded at run time), `.desktop` file, icon, `install.sh` |

### Cross-building from a Mac

- **Windows:** needs the MinGW-w64 tool chain (`brew install mingw-w64`) for the linker and `windres` (icon resource). Target `x86_64-pc-windows-gnu`.
- **Linux:** uses [zig](https://ziglang.org) as the linker through [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild). The script expects zig in `.tools/zig-dl/zig-*/` (or on the `PATH`) and installs `cargo-zigbuild` into `.tools/` if it is missing. Targets `x86_64-unknown-linux-gnu.2.28` and `aarch64-unknown-linux-gnu.2.28`.

The rustup targets are added automatically.

### Signing (optional)

The packages are not notarised (macOS) or code-signed (Windows), so the first start shows a warning (see the user guide). For distribution to many people:

- macOS: sign with a *Developer ID Application* certificate (`codesign --options runtime --sign "Developer ID Application: …"`), then notarise with `xcrun notarytool submit … --wait` and `xcrun stapler staple`.
- Windows: sign `ASCII Circuit.exe` with `signtool` and a code-signing certificate.

## macOS disk image

The `.dmg` is made with [dmgbuild](https://github.com/dmgbuild/dmgbuild) (BSD licence), which writes the Finder window layout directly, without remote-controlling Finder, so it also works on CI machines. `package.sh` uses a `dmgbuild` on the `PATH`, or installs it into `target/dmg-venv/` (needs Python 3).

- `packaging/macos/dmg-settings.py`: window size, icon size and positions, the link to `/Applications`
- `packaging/macos/dmg-background.tiff`: the window background (1× and 2× for Retina), drawn by `make_dmg_background.py`

To redraw the background (Python 3 with Pillow), keeping the positions in both files in step:

```sh
python3 packaging/macos/make_dmg_background.py assets/fonts /tmp/dmg-bg
tiffutil -cathidpicheck /tmp/dmg-bg/dmg-background.png /tmp/dmg-bg/dmg-background@2x.png -out packaging/macos/dmg-background.tiff
```

## Icon

`packaging/make_icon.py` (Python 3 with Pillow) draws the icon into `assets/icon/` (`icon-1024.png`, `icon-256.png`, `icon.ico`):

```sh
python3 packaging/make_icon.py assets/icon
```

The window icon is embedded from `icon-256.png`; `build.rs` embeds `icon.ico` into the Windows executable via `packaging/windows/app.rc`.

## Browser version

```sh
sh packaging/build-web.sh
```

It builds for `wasm32-unknown-unknown`, runs `wasm-bindgen` (installed into `.tools/` in the version that matches `Cargo.lock`) and writes static files to `dist/`. Serve that folder with any web server. Browsers without WebGL see a still picture instead of the live app.

## Continuous integration

`.github/workflows/release.yml` builds and tests on GitHub Actions for macOS (Apple Silicon and Intel), Windows (MSVC), Linux and the browser, and uploads the packages as build artefacts. It assumes that this folder is the root of the repository (the Cargo workspace root).
