# Requirements: Land of Neex

**Defined:** 2026-04-16
**Core Value:** Play World of Xeen natively on a modern Linux desktop, using the player's own original game assets, with pixel-perfect visual fidelity to the 1993 VGA original.

## v1.0 Requirements

Requirements for milestone v1.0 "Walk Around One Map." Each maps to exactly one roadmap phase.

### Foundations

*Project bootstrap, legal/version discipline, workspace layout, CI guardrails.*

- [x] **FND-01**: Developer can build an empty Bevy 0.18 app that opens a window on Linux desktop from a single `cargo run` _(validated Phase 1)_
- [x] **FND-02**: Codebase is a cargo workspace split into Bevy-free format crates (`wox-install`, `wox-archive`, `wox-map`, `wox-sprite`, `wox-text`) and Bevy plugin crates (`neex-assets`, `neex-world`, `neex-render`, `neex-input`, `neex-engine`, `neex-app`) _(validated Phase 1)_
- [x] **FND-03**: Developer has a written, committed provenance policy (`PROVENANCE.md`) distinguishing spec-tier sources (wiki, OpenXeen, hex-editor, DOSBox observation) from tainted-tier sources (ScummVM `.cpp`), with per-module citation requirement _(validated Phase 1)_
- [x] **FND-04**: Developer has a committed `CONTRIBUTING.md` forbidding ScummVM `.cpp` source reading and Bevy `git=` dependencies _(validated Phase 1)_
- [x] **FND-05**: CI (GitHub Actions or equivalent) runs `cargo check`, `cargo fmt --check`, and `cargo clippy -D warnings` on every push _(validated Phase 1)_
- [x] **FND-06**: CI greps the working tree for committed WoX asset bytes (`*.CC`, `MAZE*`, `*.TIL`, `*.PAL`) and fails the build if any are present _(validated Phase 1)_
- [x] **FND-07**: Bevy version is pinned to caret `"0.18"` in every crate's `Cargo.toml`; upgrade cadence is documented in `BEVY_VERSION_NOTES.md` as "milestone boundaries only" _(validated Phase 1)_

### Install Detection

*Locating the user's WoX install and presenting a clean VFS on top of Linux's case-sensitive filesystem.*

- [ ] **INST-01**: User can launch the app and have it auto-locate a WoX install from typical GOG Linux paths (`~/GOG Games/...`, `~/.wine/...`, `~/.var/app/com.usebottles.bottles/...`, `~/.local/share/Steam/steamapps/common/...`) and a `./WoX/` convenience fallback
- [ ] **INST-02**: User can override install path via `--wox-path <PATH>` CLI flag, `WOX_PATH` env var, or a `[wox] path = "..."` entry in `config.toml` (precedence: CLI > env > config > auto-scan)
- [ ] **INST-03**: Install is considered valid only when the target directory contains both `XEEN.CC` and `DARK.CC` (case-insensitive match)
- [ ] **INST-04**: All WoX-file access goes through a `VfsLayer` shim that builds a lowercase→actual-case filename index at detection time; raw `std::fs::File::open` on WoX assets outside the VFS is forbidden by a CI grep rule
- [ ] **INST-05**: If no install is found, app exits with a clear error message telling the user how to point it at their install (no silent fallback, no bundled assets)

### Archive Decoding

*Reading raw bytes out of `XEEN.CC` / `DARK.CC` and exposing individual sub-files.*

- [ ] **ARCH-01**: `wox-archive` crate parses a `.CC` file's unencrypted `uint16` entry count and exposes a typed `CcArchive` with every entry's filename-hash, offset, and length
- [ ] **ARCH-02**: `wox-archive` correctly applies the rolling-XOR scheme to decrypt the TOC and the `0x35` XOR to decrypt each file payload
- [ ] **ARCH-03**: `wox-archive` implements the WoX 16-bit filename hash (rotate-and-add over lowercased bytes) and can look up any known entry by name
- [ ] **ARCH-04**: Each of ARCH-01/02/03 has independent unit tests against in-tree synthetic fixtures, plus golden-file tests that read specific known entries from the developer's real `XEEN.CC` by hash and compare against byte-for-byte expected output
- [ ] **ARCH-05**: Archive reading works correctly when the backing file is named `xeen.cc` or `Xeen.CC` on a case-sensitive filesystem (uses the VFS from INST-04)

### Format Decoders

*Parsing WoX binary asset formats into idiomatic Rust types, no Bevy dependency.*

- [ ] **DECO-01**: `wox-sprite` decodes the WoX sprite file format (opcode-length RLE with transparency) into an indexed-color bitmap plus per-pixel transparency mask
- [ ] **DECO-02**: `wox-sprite` resolves indexed-color bitmaps against a 256-entry `.PAL` palette into RGBA8 output, scaling each 6-bit VGA channel with `(v << 2) | (v >> 4)` (not `<< 2`)
- [ ] **DECO-03**: `wox-map` decodes `MAZExxxx.DAT` into a 16×16 `Map` with per-tile 4-nibble wall indices (N/E/S/W), per-tile surface-type index, `IS_OUTDOOR` flag, `wallTypes`/`surfaceTypes` lookup tables, and N/E/S/W extension-map neighbor IDs; Y-axis is flipped at load time (WoX origin is lower-left)
- [ ] **DECO-04**: `wox-map` threads a `GameVariant` enum (Clouds / Darkside / Swords) through all MAZE decoding, even though v1 only targets one variant, so later variants don't force a rewrite
- [ ] **DECO-05**: `wox-map` decodes `MAZExxxx.EVT` event tables into an opcode IR (`EventIR`) that round-trips (decode-then-re-encode produces identical bytes for every event on the chosen map); v1 does NOT execute events
- [ ] **DECO-06**: `wox-map` decodes the map's companion `.MOB` and `.HED` files into typed structures (object placements, map metadata) even though v1 doesn't render objects; decoding them now locks the modding-seam schema
- [ ] **DECO-07**: Every decoder in this category has unit tests against synthetic fixtures plus at least one golden-file test against a real extracted entry from the developer's `XEEN.CC`

### Asset Pipeline

*Bridging format-crate output into Bevy's asset system as the one-and-only boundary.*

- [ ] **ASST-01**: `neex-assets` plugin implements `AssetLoader<CcArchive>` that loads `*.CC` files and registers every sub-entry as a labeled sub-asset (e.g. `"wox://xeen/MAZE0001.DAT"` → `Handle<WoxMap>`), matching the pattern Bevy's built-in GLTF loader uses
- [ ] **ASST-02**: `neex-assets` plugin implements `AssetLoader<WoxMap>` and `AssetLoader<WoxSprite>` wrapping the format-crate decoders, and converts `WoxSprite` into Bevy `Image` assets
- [ ] **ASST-03**: App boots through an `AppState::LoadingArchives` state and only transitions to gameplay once `XEEN.CC` (or the chosen archive for the starting map) has loaded successfully
- [ ] **ASST-04**: Archive resolution goes through a `trait ArchiveSource` with a layered resolver (base install → future mod packs). v1 ships only the base-install source but the trait shape is in place

### Rendering Canvas

*Pixel-perfect 320×200 VGA framebuffer with correct 1.2 pixel aspect ratio.*

- [ ] **RNDR-01**: `neex-render` sets up a render-to-texture pipeline: a world camera renders into a 320×200 `Image` asset, and an output camera integer-scales that image to the window, recomputing scale on `WindowResized` events
- [ ] **RNDR-02**: App exposes an `AspectCorrectionMode` enum (`AuthenticCrt` applying 5:6 pixel aspect ratio to match DOS CRT output, `SquarePixel` for untouched 320×200, `Letterboxed1600x1200`) selectable via `config.toml`; default is `AuthenticCrt`
- [ ] **RNDR-03**: App uses `ImagePlugin::default_nearest()`, disables HDR on all cameras, and sets `Tonemapping::None` — no linear filtering, no color-grading on VGA indexed-palette output
- [ ] **RNDR-04**: Rendering correctness is verified by a pixel-diff test harness: app renders a reference scene; output is compared against a DOSBox-captured baseline PNG with bounded per-pixel delta
- [ ] **RNDR-05**: Output survives resize across 1080p, 1200p, 1440p, and windowed modes without subpixel shift or non-integer scaling artifacts (`AuthenticCrt` mode letterboxes when strict integer isn't achievable)

### World + Player

*Bevy ECS representation of the loaded map, player, and debug visualization.*

- [ ] **WRLD-01**: Loading a map spawns a `MapRoot` entity parent with exactly 256 `Tile` child entities, each carrying `TileCoord { x, y }` and `Tile { walls: [WallId; 4], surface, seen, stepped }`; the per-side wall byte schema is frozen (v1→v2+ must not break it)
- [ ] **WRLD-02**: A `Player` entity exists with `TileCoord`, `Facing` (N/E/S/W), and a camera child; player spawns at a map-defined or `config.toml`-overridable start tile
- [ ] **WRLD-03**: `EventTable`, `Neighbors`, and `HeadHints` data live on `MapRoot` as components (not loose resources) so a future scripting layer has a stable entity to hook
- [ ] **WRLD-04**: A dev-toggleable debug top-down overlay renders the loaded map as colored tiles + wall-marker lines (driven by `Tile.walls` and `Tile.surface`); toggled with a keybind (e.g. F1) and NOT shown in default gameplay view
- [ ] **WRLD-05**: Boot flow hard-selects a single MAZE ID (chosen starting map — an outdoor cell of Clouds of Xeen; specific ID resolved during Phase 1 after archive extraction) via a constant or `config.toml` override

### First-Person Renderer

*Sprite-stack composition reproducing WoX's authentic outdoor view.*

- [ ] **FP-01**: App loads the active environment set (GND, SKY, FWL/wall fronts, SWL/wall sides, SRF/surface) for the current tile's wallType/surfaceType indices
- [ ] **FP-02**: App composes the outdoor first-person view by executing a 132-slot ordered draw list: for each slot, look up the correct sprite by (slot-depth, slot-angle, wallType/surfaceType at target tile) and blit at the slot's fixed position and scale
- [ ] **FP-03**: The 132-slot ordering is reconstructed **clean-room** from spec-tier sources only: slot names from ScummVM `interface_scene.h`, wiki depth-tier documentation, and direct DOSBox observation of the running game; `PROVENANCE.md` lists every decision and cited source
- [ ] **FP-04**: Indoor rendering is parametric on a `DrawList` type but NOT implemented in v1 — v1 loads only outdoor maps; the 170-slot indoor list is a v1.1+ concern
- [ ] **FP-05**: Rendering reacts to `Facing` changes immediately (turn-in-place redraws the cone) and to `TileCoord` changes after a tile step (move forward redraws from the new viewpoint)

### Input + Movement

*Keyboard-driven tile-grid movement and collision.*

- [ ] **CTRL-01**: `neex-input` plugin reads `ButtonInput<KeyCode>` via `.just_pressed()` (discrete press semantics, matching WoX's turn-grid movement) and emits `MoveIntent` / `TurnIntent` events
- [ ] **CTRL-02**: Arrow Up/Down = step forward/back one tile in `Facing` direction; Arrow Left/Right = turn-in-place 90° counterclockwise/clockwise; `Ctrl+Left`/`Ctrl+Right` = strafe (step 90° sideways without turning); `Esc` = quit
- [ ] **CTRL-03**: Movement system consumes intents, checks passability against the target tile's wall bytes, mutates `TileCoord` / `Facing`, and emits corresponding `Moved` / `Turned` / `EnteredTile` result events
- [ ] **CTRL-04**: Attempting to move into a blocking wall or off the 16×16 edge silently rejects (no movement, no crash); `EnteredTile` fires only when the player actually lands on a new tile
- [ ] **CTRL-05**: The camera follows the player: `camera_follow_system` updates the output frame to the current tile + facing within the same frame the intent is consumed

### Exit Gate

*Milestone-level verification that v1.0 actually delivers what it claims.*

- [ ] **GATE-01**: **Asset-swap test:** deleting `XEEN.CC` from the resolved install path causes the app to refuse to start with a clear error; replacing it with another user's `XEEN.CC` causes the app to boot and render that user's bytes (no hardcoded stubs, no committed assets)
- [ ] **GATE-02**: **Modding-seam audit:** a written checklist confirms format crates have zero Bevy dependency, `.CC` archive boundaries are reified as labeled sub-assets, per-tile entities expose a scriptable surface, and no Bevy types leak out of `neex-*` into `wox-*`
- [ ] **GATE-03**: **Provenance audit:** `PROVENANCE.md` has one entry per module citing spec-tier sources only; no PR description or commit message references ScummVM `.cpp`
- [ ] **GATE-04**: **DOSBox pixel-diff:** aspect-ratio modes produce output within bounded per-pixel delta of a captured DOSBox reference screenshot of the same map at the same facing
- [ ] **GATE-05**: v1.0 is tagged `v1.0` in git after GATE-01 through GATE-04 pass

## v2+ Requirements

*Acknowledged but deferred. Not in v1.0 roadmap.*

### Rendering

- **FP-V2-01**: Indoor 170-slot draw list implementation (for dungeons)
- **FP-V2-02**: Monster / object sprite decoration within the sprite-stack scene
- **FP-V2-03**: Palette cycling, day/night transitions, CRT overlay

### Gameplay Systems

- **GAME-V2-01**: Second map + map-to-map transitions (`Neighbors` already decoded in v1)
- **GAME-V2-02**: `.EVT` opcode execution (v1 decodes to IR but does not run)
- **GAME-V2-03**: Text / dialog decoder surfacing WoX's string tables
- **GAME-V2-04**: Party / character state, inventory, stats
- **GAME-V2-05**: Combat, NPCs, conversations, quests
- **GAME-V2-06**: Save / load (serde-native format, not DOS-save-compatible)
- **GAME-V2-07**: Music / sound playback (`.MUS`, `.OGG`, `.VOC`)

### Modernization (v1-adjacent)

- **MODN-V2-01**: Quest log overlay
- **MODN-V2-02**: Input rebinding UI, mouse input, gamepad support

### Modding (long-term)

- **MOD-V3-01**: Embedded scripting runtime (Rhai or Lua — decision deferred)
- **MOD-V3-02**: Mod-pack archive source layering on top of base install
- **MOD-V3-03**: Data-driven event authoring tooling

### Platform Expansion

- **PLAT-V2-01**: macOS desktop target
- **PLAT-V2-02**: Windows desktop target
- **PLAT-V2-03**: WASM target

## Out of Scope

*Explicitly excluded for v1.0. Documented to prevent scope creep.*

| Feature | Reason |
|---------|--------|
| Line-by-line port of ScummVM's xeen engine | GPL-3 contamination risk + loses idiomatic Rust/ECS. ScummVM is reference, not source. |
| Shipping extracted WoX game assets | Copyrighted. Users provide their own install. |
| Save-game compatibility with original DOS save format | RE cost doesn't unlock gameplay, only import of old saves; serde-native is cheaper and sufficient. |
| Auto-map / fog-of-war minimap UI | Original used Wizard Eye spell for that role; preserving the mechanic is part of the appeal. |
| Save-anywhere | Original required inns for saves; the design tension stays. |
| Upscaled / redrawn art | Pixel-perfect VGA is the v1 target. Modernized art is a long-term maybe. |
| Windows / macOS / WASM builds in v1 | Linux-first; other platforms are sequencing, not scope expansion. |
| Combat, NPCs, quests, save/load | v1 is the data-and-render pipeline end-to-end; gameplay systems are later phases. |
| Fresh binary analysis of XEEN.EXE | File formats already documented by the RE community; disassembly adds weeks and yields almost nothing. |
| ScummVM `.cpp` source reading | GPL-3 tainted tier per PROVENANCE.md. Use wiki, OpenXeen, XeenTools, woxar, and DOSBox observation instead. |
| Bevy `git=` dependencies or tracking `main` | Pre-1.0 API churn is too costly. Pin caret, upgrade at milestone boundaries. |
| Indoor (dungeon) first-person renderer in v1 | 170-slot draw list doubles the clean-room reconstruction effort; v1 targets outdoor-only. |
| Top-down as the shipping v1 view | Fails PROJECT.md's "pixel-perfect visual fidelity to the 1993 VGA original" test. Top-down is a debug overlay only. |
| `bevy_ecs_tilemap` | WoX is sprite-stack first-person, not a 2D tilemap. |
| `bevy_mod_scripting` / Rhai / Lua runtime in v1 | Scripting is a future milestone. Format-crate architecture keeps the option open without committing. |
| `leafwing-input-manager` in v1 | Hard-coded bindings are sufficient; rebinding is v2 QoL. |

## Traceability

*Which phases cover which requirements. Populated during roadmap creation.*

| Requirement | Phase | Status |
|-------------|-------|--------|
| FND-01 | Phase 1 | Validated (2026-04-16) |
| FND-02 | Phase 1 | Validated (2026-04-16) |
| FND-03 | Phase 1 | Validated (2026-04-16) |
| FND-04 | Phase 1 | Validated (2026-04-16) |
| FND-05 | Phase 1 | Validated (2026-04-16) |
| FND-06 | Phase 1 | Validated (2026-04-16) |
| FND-07 | Phase 1 | Validated (2026-04-16) |
| INST-01 | Phase 2 | Pending |
| INST-02 | Phase 2 | Pending |
| INST-03 | Phase 2 | Pending |
| INST-04 | Phase 2 | Pending |
| INST-05 | Phase 2 | Pending |
| ARCH-01 | Phase 2 | Pending |
| ARCH-02 | Phase 2 | Pending |
| ARCH-03 | Phase 2 | Pending |
| ARCH-04 | Phase 2 | Pending |
| ARCH-05 | Phase 2 | Pending |
| DECO-01 | Phase 3 | Pending |
| DECO-02 | Phase 3 | Pending |
| DECO-03 | Phase 3 | Pending |
| DECO-04 | Phase 3 | Pending |
| DECO-05 | Phase 3 | Pending |
| DECO-06 | Phase 3 | Pending |
| DECO-07 | Phase 3 | Pending |
| ASST-01 | Phase 4 | Pending |
| ASST-02 | Phase 4 | Pending |
| ASST-03 | Phase 4 | Pending |
| ASST-04 | Phase 4 | Pending |
| RNDR-01 | Phase 5 | Pending |
| RNDR-02 | Phase 5 | Pending |
| RNDR-03 | Phase 5 | Pending |
| RNDR-04 | Phase 5 | Pending |
| RNDR-05 | Phase 5 | Pending |
| WRLD-01 | Phase 6 | Pending |
| WRLD-02 | Phase 6 | Pending |
| WRLD-03 | Phase 6 | Pending |
| WRLD-04 | Phase 6 | Pending |
| WRLD-05 | Phase 6 | Pending |
| FP-01 | Phase 7 | Pending |
| FP-02 | Phase 7 | Pending |
| FP-03 | Phase 7 | Pending |
| FP-04 | Phase 7 | Pending |
| FP-05 | Phase 7 | Pending |
| CTRL-01 | Phase 8 | Pending |
| CTRL-02 | Phase 8 | Pending |
| CTRL-03 | Phase 8 | Pending |
| CTRL-04 | Phase 8 | Pending |
| CTRL-05 | Phase 8 | Pending |
| GATE-01 | Phase 9 | Pending |
| GATE-02 | Phase 9 | Pending |
| GATE-03 | Phase 9 | Pending |
| GATE-04 | Phase 9 | Pending |
| GATE-05 | Phase 9 | Pending |

**Coverage:**
- v1.0 requirements: 53 total (prior count of 48 in this document was incorrect; actual per-category sum is 7+5+5+7+4+5+5+5+5+5 = 53)
- Mapped to phases: 53
- Unmapped: 0 ✓

---
*Requirements defined: 2026-04-16*
*Last updated: 2026-04-16 after roadmap creation (9 phases, 100% coverage)*
