# Plan: Add a unit test suite to Mapos

Date: 2026-10-15
Status: proposed (not yet implemented)

## Context

Mapos is a single-binary Rust crate (iced 0.14) that loads a Thermo Scientific
Maps project, stitches a tile map, and overlays lamella sites. The codebase
currently contains **no tests** (`cargo test` is already wired into CI but runs
zero tests). This plan adds a focused unit-test suite for the pure/domain logic
that is most error-prone.

## Decisions (agreed with user)

- **Structure:** inline `#[cfg(test)] mod tests` blocks only. No `src/lib.rs`
  refactor; `tests/` integration binaries are not used.
- **Scope:** lamella coordinate math, canvas viewport / ±5° quirk, XML parsing,
  folder/tileset discovery, map state. NOT covered: `angle_palette` color
  mapping, `stitch_map` image compositing, GUI rendering.
- **Fixtures:** small hand-written fixtures committed under `tests/fixtures/`.
  (`test_data/` is gitignored and unavailable in CI, so it cannot be used.)
- **Dependencies:** no dev-dependencies added (std only).
- **Angle unit:** lock in current behavior — angle is stored as
  `floor(lamella.angle * 100)` where `lamella.angle` is parsed from Cryo.data
  (radians). No production change.
- **Production code:** ideally unchanged. Inline tests in the same module can
  reach private items, so no visibility changes are expected.

## Key technical findings (verified)

1. **quick-xml matches by local name** (`quick-xml-0.41.0/src/de/key.rs`:
   `name.local_name()`), then prepends `@` for attributes. So prefixed tags in
   fixtures (`i:type="TileLayer"`, `<b:_value>`, `<b:x>`, `<b:_x003C_Radians_x003E_k__BackingField>`)
   resolve to `type`, `_value`, `x`, `_x003C_Radians_x003E_k__BackingField`.
   A hand-written fixture mirroring the real Maps shape parses correctly.
2. **Cryo.data angle shape:** the value lives at
   `lamellaMechanicalPosition -> AT -> _x003C_Radians_x003E_k__BackingField`,
   and the sibling `R` element carries the *same* inner tag name. This is a good
   edge case to lock down (must pick `AT`, not `R`).
3. **`get_tileset_folder` returns the first `read_dir` match**, so a grid
   containing both `Tile Set` and `Tile Set (2)` is nondeterministic. Tests must
   use deterministic fixtures (one candidate + the `(stitched)` folder).
4. `LamellaStatus` has no `PartialEq` derive; status assertions must use
   `matches!`. `LamellaSite`/`Position` are `pub(crate)` with public fields and
   are constructible from in-module tests.

## Test inventory

### 1. `src/project/tileset.rs`

`create_lamella_sites`:
- No rotation, `pixel_size = 1`, scale 1 → `position == (-x, y)` (verifies the
  documented x-negation and meters→pixels conversion).
- Rotation 90° → `(1, 0)` maps to `(0, -1)` (assert both axes; transform is
  applied via `sin_cos` to both lamella and grid positions).
- Pixel-size conversion: `pixel_size = 0.5` doubles the relative offset.
- Stitched↔real scaling: `real = (2000, 1000)`, `map = (1000, 500)` halves
  positions.
- `pixel_size <= 0` with ≥1 lamella → `Err`. Note: an empty lamella list returns
  `Ok(vec![])` because the guard is inside the loop.
- Angle/tag: `angle = 0.1465` → stored `floor(0.1465 * 100) = 14.0` (locked in);
  status propagates.

`get_tileset_folder`:
- Deterministic fixture: dir with `Tile Set` + `Tile Set (stitched)` → returns
  `Tile Set` (skips stitched).
- Dir with only `Tile Set (2)` → returns it.
- Dir with no tile-set folder → `None`.

### 2. `src/program/canvas.rs`

- `Viewport::fit`: `bounds 100×100`, img `1000×500`, margin `20` →
  `scale = 0.08`, size `80×40`, origin `(10, 30)`; `center() == (50, 50)`.
- `image_to_screen` at `(0, 0)` → center.
- `image_to_screen` on a +x point rotates by **+5°** when `flipped == false` and
  **−5°** when `flipped == true`.
- Invariant: flipping equals rotating the non-flipped result by **+10°** about
  the center (guards the sign of the 5° quirk).
- `rotate_vector`: identity at 0°, 90° rotation, and a known diagonal case.

### 3. `src/project/xml.rs`

Pure helpers:
- `StagePosition::get_coord`: `r: None → 0.0`; `r: Some(v) → v`.
- `ScanResolution::get_resolution`.
- `Layer::get_overlap`: both present → values; either missing → `(0, 0)`.

`get_tileset_path`:
- Finds the `(stitched)` folder under `LayersData/<grid>`.
- Ignores non-stitched `Tile Set` folders.
- Returns `Ok(None)` when the grid dir has no stitched folder.

`parse_project` (fixture-driven):
- `project_name`, grid name(s), `pixel_size`, `grid_position`/`rotation`,
  `overlap`, `scan_resolution`.
- Only `acquired` tiles are kept, and each keeps its `filename`, `column`,
  `row`.
- Lamella name, position, angle, status (`Success` and `Failed` cases).
- `full_size` populated from `pyramid.xml`.

### 4. `src/project/maps.rs`

- `MapsData::new()` → empty `maps`.
- `add_grid` inserts under the given key (and overwrites on duplicate key).
- `delete_grid` returns `Some` and removes; returns `None` for an absent key.
- `GridData::new` stores `map_size` and `lamellae`.
- Use a 1×1 `ImageBuffer` for the `RgbaImage`.

### 5. Float comparison helper

No `approx` crate. Add a tiny local epsilon helper (e.g.
`fn approx(a: f32, b: f32, eps: f32) -> bool`) per test module or in a single
`#[cfg(test)]` support module, to avoid duplicating it.

## Fixtures to commit (`tests/fixtures/`)

```
tests/fixtures/project/MapsProject.xml
tests/fixtures/project/MetaData/<guid>/Cryo.data
tests/fixtures/project/LayersData/grid1/Tile Set (stitched)/T000-Z000-CH0/data/pyramid.xml
tests/fixtures/discovery/LayersData/grid1/Tile Set/.gitkeep
tests/fixtures/discovery/LayersData/grid1/Tile Set (stitched)/.gitkeep
tests/fixtures/discovery/LayersData/grid2/Tile Set (2)/.gitkeep
```

Notes:
- `MapsProject.xml` must mirror the real shape with **local-name** tags:
  `PerseusProject` root → `displayName`, `LayerGroups/LayerGroup` (each with
  `displayName` + `Layers/anyType`), plus `StagePosition` (`r`,`x`,`y`),
  `pixelSize` (`@Value`), `overlapHorizontal`/`overlapVertical` (`_value`),
  `scanResolution` (`width`/`height`), `tilesForSerialization/TileData`
  (`acquired`, `column`, `row`, `tileImageRecordsList/TileImageRecord/filename`).
- Every `anyType` layer needs a `<Guid>` element (`LamellaXML::lamella_metadata`
  is a required `String`), even the `TileLayer`.
- `.gitkeep` placeholders are required because git does not track empty dirs.
- Fixture paths resolved via `concat!(env!("CARGO_MANIFEST_DIR"), "/tests/...")`.
- Having a `tests/fixtures/` subdirectory is safe: Cargo only compiles top-level
  `.rs` files directly under `tests/`.

## Verification

Run in order (CI fails on any of these; clippy covers test code via
`--all-targets`):

```
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --locked
cargo test --locked
```

## Risks / notes

- `get_tileset_folder` nondeterminism (see finding 3) — tests avoid ambiguous
  fixtures; the behavior itself is not changed here.
- `Layer::get_overlap` silently returns `(0, 0)` when either overlap field is
  missing; the test documents this fallback rather than fixing it.
- The radians×100 angle handling is locked in as-is (user decision); if it is
  later confirmed as a bug, the affected assertions must be updated.
