# AGENTS.md

Mapos is a desktop GUI (Rust + iced 0.14) that views Thermo Scientific **Maps** stitched grids and
overlays **lamella sites**, so users can rotate/flip a map to line it up with a Krios map. Single
binary crate, not a workspace.

# Critical rules - Must follow

## Responses

- Keep responses concise and to the point - unless the user asks otherwise

## Skills

- Always load the `rust-best-practices` skill at the start of every task in this repository

## Planning mode

- Always ask clarifying questions
- Never assume design, tech stack or features
- Use deep-dive sub-agents to assist with research
- Use deep-dive sub-agents to review the different aspects of your plan before presenting to the user

## Change / Edit mode

- Never implement features yourself when possible - use sub-agents!
- Identify changes from the plan that can be implemented in parallel, and use sub-agents to implement the features efficiently
- When using sub-agents to implement features, act as a coordinator only
- After completing feature (large or small), always run commands like cargo fmt, cargo clippy and next build to check code quality

## Commands

- Build: `cargo build --release` (binary: `target/release/mapos`)
- Run locally: `cargo run` (GUI; needs Vulkan/Metal/DX12 via wgpu, plus libdbus + a desktop portal
  backend for `rfd` on Linux)
- MSRV: `edition = "2024"` → Rust >= 1.85 (see README)

CI (`.github/workflows/action.yml`) runs these and fails on any; run them in this order before
finishing:

```
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings   # warnings are errors
cargo build --locked
cargo test --locked
```

## Testing

- Use any testing tools, libraries available to the project for testing your changes
- Never assume your changes simply work, always test!
- `test_data/` is a real Maps project fixture (gitignored and untracked, but present locally). Use it
  to exercise loading manually: `cargo run`, then "Load" and pick the `test_data` folder (it holds
  `MapsProject.xml`). GUI behavior can only be verified by running the app.

## Architecture (iced Elm pattern)

- `src/main.rs` — `MaposApp` state struct + `iced::application(...).run()`.
- `src/messages.rs` — `Message` enum. `src/update.rs` — `update()` dispatch → handler methods.
  `src/view.rs` — widget tree. To add UI behavior: add a `Message` variant, handle it in `update.rs`,
  emit it from `view.rs`.
- `src/program/canvas.rs` — two canvases stacked with `stack!`: `ImageCanvas` (stitched map) and
  `OverlayCanvas` (lamella markers + angle legend).
- `src/project/` — `xml.rs` parses `MapsProject.xml` and per-lamella `MetaData/<guid>/Cryo.data`;
  `tileset.rs` stitches tiles and computes lamella pixel positions; `maps.rs` holds
  `MapsData.maps: HashMap<"{project} - {grid}", GridData>`.
- `src/styles/containers.rs` — container styles.

## Domain quirks (easy to get wrong)

- **5° rotation offset**: Maps stores grid rotation as 5°, but the stitched map is built at 0°, so
  lamella placement applies a ±5° correction depending on flip (`canvas.rs::Viewport::image_to_screen`).
- **Lamella x is negated** (`-lamella.position.x`) to convert Maps coords to image coords
  (`canvas.rs::OverlayCanvas::draw`).
- **Stitched map is downscaled** so its long side is ~2048 px; larger sizes cause render glitches when
  rotating (`tileset.rs::stitch_map`). Tile overlap is a percentage of tile size.
- **Tileset folders** are named `Tile Set` or `Tile Set (<n>)`; both are matched, and `(stitched)`
  folders are skipped (`tileset.rs::get_tileset_folder`, `xml.rs::get_tileset_path`).
- **Lamella color by milling angle**: a premade 6-color palette if ≤6 distinct angles, else random
  (`tileset.rs::angle_palette`); legend is sorted by angle.
- Errors are `Box<dyn std::error::Error>` and mostly `println!`-logged rather than shown in the UI;
  `project/xml.rs` carries a TODO to collect warnings instead of silencing them.

## Workflow

- Develop on `dev`; PRs merge into `main`. CI triggers on `main` push/PR.
- Releases: pushing a `v*` tag cross-builds Linux x86_64, Windows x86_64, and macOS (x86_64 + arm64).
- `Cargo.toml` version (0.1.0) lags `Changes.md` (v0.1.1) — keep them in sync when releasing.
