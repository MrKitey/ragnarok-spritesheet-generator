# Sprite Editor — Ragnarok ACT/SPR

Desktop editor to compose and export Ragnarok Online spritesheets.

Stack: Rust, eframe/egui, `.spr` / `.act` / `.pal` parsers.

## Screenshots
[![1](images/1-th.png)](images/1.png) [![2](images/2-th.png)](images/2.png) [![3](images/3-th.png)](images/3.png)

## Requirements

- Recent Rust toolchain (edition 2024)
- A `data/` folder extracted from a RO client GRF

## Run

```bash
cargo run --release
```

Binary name: `ragnarok-spritesheet-generator`.

## Usage

1. Open a `data` folder or a `.spr` / `.act` pair.
2. Pick Body, Head, Weapons, Headgears, and palettes.
3. Preview actions and frames.
4. Export: pick the actions, then one PNG, a zip of PNGs, or a folder of PNGs (one per action).

**Random** picks a random body + head combo.

**Reset** clears every selected sprite and palette. Clicking a selected Body, Head, Weapon, or Headgear again deselects it.

Layout: header toolbar, category rail, list browser, preview with playback bar, Outfit panel, status bar.

- Rail: Folder, Body, Head, Weapon, Headgear, Body pal, Head pal.
- Browser: search box, plus an All / Male / Female filter for Body, Head and Headgear. Arrow keys step through the filtered list.
- Outfit: shows the six slots. Click a slot to open its list, click X to remove it.
- Sprite details: SPR/ACT facts, anchors and per-action anchor offset.
- Actions: list of actions. Click an index to select it, edit the name to rename it. Names are used in exported file names.
- Status bar: palette indexing and export progress.

## Expected data layout

The scanner looks for Korean and ANSI paths, for example:

- Body: `data/sprite/인간족/몸통`
- Head: `data/sprite/인간족/머리통`
- Headgears: `data/sprite/악세사리`
- Body palettes: `data/palette/몸`
- Head palettes: `data/palette/머리`

See [folders.md](folders.md) for full trees, classes, and mounts.

## `src/` layout

| Module | Role |
|--------|------|
| `main.rs` | eframe / wgpu entry |
| `app.rs` | UI state and async jobs |
| `ui/` | egui panels, `ui/theme.rs` holds colors, fonts and icons |
| `strings.rs` | User-facing English strings |
| `spr.rs` / `act.rs` / `pal.rs` | Binary parsers |
| `scan.rs` | RO folder walk |
| `names.rs` / `jobs.rs` | Class names, UI jobs |
| `palette.rs` | `.pal` index and filters |
| `compose.rs` | Body + attach composition |
| `render.rs` | Frame and spritesheet render |
| `lib.rs` | Library crate |

## Windows notes

On Windows, wgpu prefers DX12, then Vulkan.

This avoids Vulkan crashes on Intel UHD.

## Assets

`assets/icons/` holds the SVG icons. `assets/fonts/` embeds Inter 4.1 and JetBrains Mono 2.304, both under the SIL Open Font License (license files alongside).

## Repo notes

- `data/`, `*.grf`, and `target/` are gitignored.
- Do not commit GRF files.

## License

Distributed under [MIT](LICENSE).
