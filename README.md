<div align="center">

<img src="assets/icon/icon-256.png" width="96" alt="ASCII Circuit icon">

# ASCII Circuit

**Draw electronic circuits with plain text characters.**
Paste them into e-mails, code comments, forum posts, chats and docs, and they look right everywhere.

![Rust](https://img.shields.io/badge/Rust-1.92%2B-orange?logo=rust)
![egui](https://img.shields.io/badge/UI-egui%200.34-blue)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Web-lightgrey)
![License](https://img.shields.io/badge/license-GPL--3.0--or--later-green)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/images/main-light.png">
  <img src="docs/images/main-dark.png" alt="ASCII Circuit main window with a transistor circuit on the canvas, tools on the left and properties on the right" width="100%">
</picture>

</div>

## What it makes

```
      .-------------------o-------------o-----o +9V
      |                   |             |
     .-.                 .-.           .-.
     | | 10k             | | 1k        | | 470
     '-'                 '-'           '-'
      |                   |             |
      o--------.          o             |
      |        |        |/              v //
     .-.       '--------|              ---
     '-'                |\              |
      |                   v             |
      '-------------------o-------------o-----o GND
```

That is the whole output: text. No image to host, no attachment to open, and no diff noise in a repository.

## Highlights

<table>
<tr>
<td width="50%" valign="top">

### 80+ components, four directions each

Resistors, capacitors, inductors, transformers, diodes, LEDs, transistors, MOSFETs, op-amps, relays, switches, sources, meters, connectors and more. Press `R` to turn a part while placing it or after it is placed: each direction has its own drawing, so labels stay readable.

</td>
<td width="50%" valign="top">

<img src="docs/images/component-opamp.png" alt="Placing an op-amp from the component library">

</td>
</tr>
<tr>
<td width="50%" valign="top">

<img src="docs/images/logic-gates.png" alt="Placing a NAND gate in the European IEC 60617 form">

</td>
<td width="50%" valign="top">

### European logic gates

AND, OR, XOR, NOT and their negated forms in the IEC 60617 style (`&`, `>=1`, `=1`, `1`), plus flip-flops, voltage regulators and generic ICs. Search the library with the filter at the top.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Copies that stay aligned

Copy into Word, Outlook or Teams and the columns stay in place. ASCII Circuit adds a monospaced HTML block and protects leading spaces. You can also choose a Markdown code block for chats and GitHub, or solid Unicode box lines (`─ │ ┌ ┐ └ ┘`).

</td>
<td width="50%" valign="top">

<img src="docs/images/unicode-export.png" alt="ASCII preview dialog with Unicode box lines switched on">

</td>
</tr>
</table>

### Also included

- **Smart wires:** one bend per drag (`Shift` flips it), round `.'` or square `+` corners, automatic junction dots `o`, optional hops `)` at crossings
- **Drawing tools:** Select, Component, Wire, Line, Box, Text, Character and Eraser, each with a single-key shortcut
- **Editing:** select by click or rectangle, move, nudge with arrow keys, copy, cut, paste, turn, mirror, and 200 steps of undo/redo
- **Your own parts:** save any selection as a component, then import and export libraries as JSON
- **Files:** drawings as `.json`; export to `.txt` or `.svg`; import existing ASCII art
- **Canvas:** resizable (120 × 60 by default), dot grid, zoom, insert or delete rows and columns with a right-click
- **Comfort:** dark and light themes, German and English interface, and your last drawing, settings and components are remembered

### Works on small screens too

The browser version adapts to phones: the side panels slide in from the top bar.

<p>
<img src="docs/images/mobile.png" alt="Phone layout showing the canvas" width="240">
&nbsp;&nbsp;
<img src="docs/images/mobile-drawer.png" alt="Phone layout with the tools drawer open" width="240">
</p>

## Download

Get the package for your system from the **[Releases](../../releases)** page. Each one is a single self-contained program: no installer, no runtime and no internet connection needed.

| System | Package | First start |
|---|---|---|
| macOS 11+ (Apple Silicon and Intel) | `ASCII-Circuit-<version>-macOS-universal.dmg` | Open the disk image and drag **ASCII Circuit** onto *Applications*. The app is not notarised: on first start, right-click → *Open*, or on newer macOS *System Settings → Privacy & Security → Open Anyway*. |
| Windows 10/11 (64-bit) | `ASCII-Circuit-<version>-Windows-x64.zip` | Unzip, then double-click **ASCII Circuit.exe**. If SmartScreen warns you, choose *More info* → *Run anyway* (the app is not code-signed). |
| Linux x86_64 / arm64 (glibc 2.28+) | `ASCII-Circuit-<version>-Linux-<arch>.tar.gz` | `tar -xzf …`, then `./ascii-circuit`, or `./install.sh` to add a menu entry. |

More detail is in [packaging/INSTALL.txt](packaging/INSTALL.txt), which also comes inside every package.

## Quick start

| Key | Tool | | Key | Action |
|---|---|---|---|---|
| `V` | Select | | `R` / `Shift+R` | Turn right / left |
| `C` | Component | | `M` | Mirror selection |
| `W` | Wire | | `⌘/Ctrl+Z` | Undo |
| `L` | Line | | `⌘/Ctrl+C` | Copy |
| `B` | Box | | `⌘/Ctrl+E` | Export ASCII |
| `T` | Text | | `G` | Grid on/off |
| `E` | Eraser | | Space + drag | Move the view |

The **[user guide](docs/USER-GUIDE.md)** covers every tool, all shortcuts and the file formats.

## Build from source

You need [Rust](https://rustup.rs) (stable, 1.92 or newer).

```sh
cargo run --release              # build and start the desktop app
cargo test                       # unit tests and UI tests driven by simulated mouse input
sh packaging/package.sh          # macOS .dmg, Windows .zip, Linux .tar.gz -> release/
sh packaging/build-web.sh        # browser version -> dist/ (static files)
```

Cross-compiling, signing, the browser build and CI are covered in **[docs/BUILDING.md](docs/BUILDING.md)**.

<details>
<summary><b>Project layout</b></summary>

| Path | What it is |
|---|---|
| `apps/ascii-circuit/src/` | The application: state and actions (`app.rs`), interface (`view.rs`), character grid (`grid.rs`), component library (`symbols.rs`), wires and boxes (`draw.rs`), export (`export.rs`), files and clipboard (`io.rs`), theme and widgets, UI tests (`preview.rs`) |
| `apps/ascii-circuit/web/` | Page and fallback pictures for the browser version |
| `assets/` | Fonts and app icon |
| `docs/` | User guide, build guide, README screenshots (`images/`) |
| `packaging/` | Package and browser-build scripts, platform files, icon generator |
| `.github/workflows/` | Continuous integration and releases |

The screenshots are rendered from the real interface:
`cargo test --release readme_screenshots -- --ignored`

</details>

## Contributing

Contributions are welcome. Please read **[CONTRIBUTING.md](CONTRIBUTING.md)** and **[AGENTS.md](AGENTS.md)** first. Report security problems privately as described in **[SECURITY.md](SECURITY.md)**.

## Acknowledgements

The idea comes from Andreas Weber's [AACircuit](https://github.com/Andy1978/AACircuit) ("Andy's ASCII Circuit"), the original Delphi program from 2001, and its Python version [AACircuit Py](https://github.com/Blokkendoos/AACircuit). ASCII Circuit is an independent rewrite with its own component drawings and a modern interface, built with [egui](https://github.com/emilk/egui).

## Licence

ASCII Circuit is licensed under **GPL-3.0-or-later**. The bundled fonts [Inter](https://github.com/rsms/inter), [Sora](https://github.com/sora-xor/sora-font) and [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) are under the SIL Open Font License 1.1; their licence texts are in [`assets/fonts/`](assets/fonts/) and in the `licenses/` folder of every package.
