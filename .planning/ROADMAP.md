# Roadmap: Land of Neex

## Overview

Milestone v1.0 "Walk Around One Map" is a nine-phase slice that proves the entire WoX data pipeline end-to-end on Linux: legal/workspace foundations → install detection + CC archive decoding → MAZE/sprite/palette decoders → Bevy asset pipeline → pixel-perfect 320×200 canvas → tile-ECS + debug top-down → first-person sprite-stack renderer (the milestone's highest-risk phase) → tile-grid keyboard movement → exit gate that proves the app boots on the user's own bytes. Every phase produces an independently verifiable capability against the developer's real `XEEN.CC` plus synthetic fixtures; no phase is allowed to substitute hand-crafted Rust data for real decoded bytes. Granularity is **standard** (5–8 phases ideal; this milestone's natural boundaries land on 9, which we keep because collapsing any adjacent pair would either mix legal-foundation work with format code or conflate the highest-risk renderer phase with gameplay — both would weaken the phase boundary).

## Phases

**Phase Numbering:**
- Integer phases (1, 2, ...): Planned milestone work
- Decimal phases (2.1, 2.2, ...): Urgent insertions if needed (marked with INSERTED)

- [ ] **Phase 1: Foundations** — Workspace skeleton, Bevy 0.18 pinning, legal/provenance policy, CI guardrails
- [ ] **Phase 2: Install Detection + CC Archive Decoding** — Locate user's WoX install, parse `.CC` archives end-to-end
- [ ] **Phase 3: Format Decoders (MAZE + Sprite + Palette)** — Pure-Rust decoders for maps, sprites, `.PAL` with full bundle coverage
- [ ] **Phase 4: Bevy Asset Pipeline** — `AssetLoader`s wrap format crates into labeled sub-assets behind an `ArchiveSource` trait
- [ ] **Phase 5: Pixel-Perfect 320×200 Render Canvas** — Two-camera render-to-texture with `AspectCorrectionMode` and DOSBox pixel-diff harness
- [ ] **Phase 6: World + Player + Debug Top-Down View** — `MapRoot` + 256 tile entities, `Player`, dev-toggle top-down overlay
- [ ] **Phase 7: First-Person Sprite-Stack Renderer** — 132-slot outdoor draw list reconstructed clean-room (highest-risk phase)
- [ ] **Phase 8: Input + Tile Movement + Collision** — Keyboard → intent events → passability-checked movement, camera follow
- [ ] **Phase 9: Exit Gate + v1.0 Ship** — Asset-swap test, modding-seam audit, provenance audit, DOSBox pixel-diff, tag v1.0

## Phase Details

### Phase 1: Foundations
**Goal**: A clean workspace with pinned Bevy 0.18, committed legal/version policies, and CI guardrails that prevent the project's top four retrofit-expensive mistakes (ScummVM taint, Bevy drift, committed game bytes, case-sensitivity bugs downstream)
**Depends on**: Nothing (first phase)
**Requirements**: FND-01, FND-02, FND-03, FND-04, FND-05, FND-06, FND-07
**Success Criteria** (what must be TRUE):
  1. Developer can run `cargo run -p neex-app` from a fresh clone and see a blank Bevy 0.18 window open on Linux
  2. Developer can run `cargo check`, `cargo fmt --check`, and `cargo clippy -D warnings` against the full workspace and all three pass
  3. Developer can push a commit that accidentally adds a `.CC`, `MAZE*`, `.TIL`, or `.PAL` file and watch CI fail the build with a clear "WoX asset bytes detected" error
  4. Developer can open `PROVENANCE.md`, `CONTRIBUTING.md`, and `BEVY_VERSION_NOTES.md` and see the spec-vs-tainted tier policy, the "no ScummVM `.cpp` reading + no Bevy `git=` deps" rules, and the pinned caret `"0.18"` version with milestone-boundary upgrade cadence
  5. `cargo metadata` reports exactly the expected 11 crates (`wox-install`, `wox-archive`, `wox-map`, `wox-sprite`, `wox-text`, `neex-assets`, `neex-world`, `neex-render`, `neex-input`, `neex-engine`, `neex-app`) with format crates having zero `bevy` dependency
**Plans**: 3 plans
- [ ] 01-01-PLAN.md — Workspace skeleton: Cargo workspace, 11 crate stubs, rust-toolchain 1.89.0, .cargo/config.toml (mold), .gitignore safety set, MIT+Apache dual license, neex-app Bevy 0.18 empty-window binary with dev-fast feature [FND-01, FND-02, FND-07]
- [ ] 01-02-PLAN.md — Legal & provenance docs: PROVENANCE.md (two-tier policy + 11-row per-crate citation table), CONTRIBUTING.md (three hard rules + dev setup), BEVY_VERSION_NOTES.md (0.18 pin + milestone-boundary cadence), README.md (intro, build/run, BYO-WoX, mold, policy links) [FND-03, FND-04, FND-07]
- [ ] 01-03-PLAN.md — CI pipeline: `.github/workflows/ci.yml` with Swatinem/rust-cache → cargo check → fmt → clippy → test → asset-byte grep guardrail; triggers on push + PR→master; ubuntu-latest; Rust 1.89.0 [FND-05, FND-06]

### Phase 2: Install Detection + CC Archive Decoding
**Goal**: The app can locate a user's WoX install across all supported paths and correctly read any sub-file out of `XEEN.CC` / `DARK.CC` by name, with case-insensitive filesystem access gated through a VFS shim
**Depends on**: Phase 1
**Requirements**: INST-01, INST-02, INST-03, INST-04, INST-05, ARCH-01, ARCH-02, ARCH-03, ARCH-04, ARCH-05
**Success Criteria** (what must be TRUE):
  1. Developer can launch the app against the local `./WoX/` fallback and see the install auto-detected and validated (both `XEEN.CC` and `DARK.CC` found); deleting `DARK.CC` causes a clear error message pointing the user to configure their install path
  2. Developer can override the install path via `--wox-path`, `WOX_PATH`, or `config.toml` and verify CLI > env > config > auto-scan precedence by inspecting the resolved path at startup
  3. Developer can rename the real `XEEN.CC` to `xeen.cc` on disk and the app still loads it through the `VfsLayer` shim; `cargo test -p wox-archive` passes against that lowercase fixture
  4. Developer can run `cargo test -p wox-archive` and see unit tests against in-tree synthetic fixtures plus golden-file tests reading specific known-hash entries out of the developer's real `XEEN.CC` with byte-for-byte expected output (TOC rolling-XOR, 0x35 payload XOR, and filename hash each covered independently)
  5. Any attempt to `std::fs::File::open` a WoX asset outside the `VfsLayer` is rejected by a CI grep rule and the build fails
**Plans**: 4 plans
- [x] 02-01-PLAN.md — wox-archive crate: hash + toc + payload decoders + CcArchive public type + synthetic-fixture tests + golden-test scaffold [ARCH-01, ARCH-02, ARCH-03, ARCH-04, ARCH-05]
- [x] 02-02-PLAN.md — wox-install VFS shim: case-insensitive flat-root lookup, collision detection, path-traversal rejection + tempfile integration tests [INST-01]
- [x] 02-03-PLAN.md — wox-install Wave 2: auto-scan + CLI/env/config precedence resolver + validate_install + neex-app main() wiring [INST-01, INST-02, INST-03, INST-05]
- [ ] 02-04-PLAN.md — CI Step 7: VFS-bypass guardrail rejecting raw fs::* in crates/wox-*/src/ except vfs.rs + resolve.rs [INST-04, INST-05]
**Research flag**: RESOLVED — 02-RESEARCH.md cross-checked CC TOC rolling-XOR schedule + rotate-and-add hash against woxar README (MIT licensed) + Xeen Wiki spec; hash case convention empirically validated via a 5-min spike in Plan 02-01 Task 1.

### Phase 3: Format Decoders (MAZE + Sprite + Palette)
**Goal**: Pure-Rust Bevy-free decoders turn raw CC bytes into typed `WoxMap`, `WoxSprite`, and palette structures with round-trip fidelity on events and full auxiliary-file coverage, freezing the modding-visible schema for the whole milestone
**Depends on**: Phase 2
**Requirements**: DECO-01, DECO-02, DECO-03, DECO-04, DECO-05, DECO-06, DECO-07
**Success Criteria** (what must be TRUE):
  1. Developer can run `cargo test -p wox-sprite` and see sprite decoding (opcode-length RLE + transparency) and palette resolution (correct 6-bit → 8-bit scaling via `(v << 2) | (v >> 4)`) pass against synthetic fixtures and real `XEEN.CC` golden files, producing byte-identical RGBA8 output
  2. Developer can run `cargo test -p wox-map` and see `MAZExxxx.DAT` decode to a 16×16 `Map` with Y-flip applied at load, all four nibble walls per tile, `IS_OUTDOOR` flag, `wallTypes`/`surfaceTypes` lookup tables, and N/E/S/W neighbor IDs — all threaded through a `GameVariant` enum parameter
  3. Developer can run the `.EVT` round-trip test and see decode-then-re-encode produce byte-identical output for every event on the chosen starting map (IR is complete enough to represent the real event table, even though v1 does not execute)
  4. Developer can inspect the typed `.MOB` and `.HED` structures for the chosen map and see object placements and map metadata fully populated, even though the renderer ignores them in v1
  5. None of the decoder crates (`wox-sprite`, `wox-map`) import anything from `bevy`; `cargo tree -p wox-map --format '{p}'` and the equivalent for `wox-sprite` return zero `bevy*` matches
**Plans**: TBD
**Research flag**: recommended — exact MAZExxxx.DAT byte-offset table per `GameVariant`, full `.EVT` opcode set for round-trip, and sprite transparency variants across sprite families all need spec-tier research before plan-phase

### Phase 4: Bevy Asset Pipeline
**Goal**: Format-crate decoders are bridged into Bevy's asset system as the one-and-only boundary, with `.CC` archives reified as labeled sub-assets (matching GLTF's pattern) behind an `ArchiveSource` trait that keeps mod-pack layering possible
**Depends on**: Phase 3
**Requirements**: ASST-01, ASST-02, ASST-03, ASST-04
**Success Criteria** (what must be TRUE):
  1. Developer can call `asset_server.load::<WoxMap>("wox://xeen/MAZE0001.DAT")` (or the project's resolved label syntax) and receive a populated `Handle<WoxMap>` whose underlying data matches `wox-map`'s decoder output byte-for-byte
  2. Developer can call `asset_server.load::<Image>("wox://xeen/<sprite-name>")` and receive a `Handle<Image>` whose RGBA8 pixels match `wox-sprite`'s decoded output
  3. App boots into `AppState::LoadingArchives` and only transitions to `AppState::InMap` once `XEEN.CC` has loaded successfully; forcing a CC load failure leaves the app in `LoadingArchives` with a diagnostic error
  4. Archive resolution goes through `trait ArchiveSource` with a layered resolver that can, in principle, accept a second source ahead of the base install; v1 ships only the base-install source but a unit test verifies a stub second source correctly shadows a labeled sub-asset
**Plans**: TBD

### Phase 5: Pixel-Perfect 320×200 Render Canvas
**Goal**: A two-camera render-to-texture pipeline produces a 320×200 indexed-VGA-equivalent canvas integer-scaled to the window with correct 1.2 pixel aspect ratio, verified by pixel-diff against a DOSBox baseline — eliminating the single most common retro-reimplementation failure
**Depends on**: Phase 4
**Requirements**: RNDR-01, RNDR-02, RNDR-03, RNDR-04, RNDR-05
**Success Criteria** (what must be TRUE):
  1. Developer can run the app and see a 320×200 render target integer-scaled to the window; resizing the window triggers a `WindowResized` event and the scale factor recomputes without subpixel shift or non-integer scaling artifacts
  2. Developer can toggle `AspectCorrectionMode` in `config.toml` between `AuthenticCrt` (5:6 PAR default), `SquarePixel`, and `Letterboxed1600x1200` and observe three visibly different but each geometrically-correct outputs
  3. Developer can run the pixel-diff test harness (`cargo test -p neex-render --test pixel_diff`) and see the app's rendered reference scene compared against a DOSBox-captured baseline PNG with bounded per-pixel delta passing
  4. Developer can inspect the app's camera configuration and confirm `ImagePlugin::default_nearest()` is set, HDR is disabled on all cameras, and `Tonemapping::None` is applied — no linear filtering, no color grading
  5. Output renders correctly on 1080p, 1200p, 1440p, and windowed modes; `AuthenticCrt` mode letterboxes at 1080p when strict integer scaling isn't achievable, rather than silently accepting a non-integer scale
**Plans**: TBD

### Phase 6: World + Player + Debug Top-Down View
**Goal**: A loaded `WoxMap` asset spawns a `MapRoot` entity with 256 scriptable tile children, a `Player` entity, and a dev-only top-down debug overlay that verifies the map decoder before the harder first-person renderer is layered on
**Depends on**: Phase 5
**Requirements**: WRLD-01, WRLD-02, WRLD-03, WRLD-04, WRLD-05
**Success Criteria** (what must be TRUE):
  1. Developer can inspect the ECS at runtime (e.g., via a debug system dumping entity counts) and see exactly one `MapRoot` with 256 `Tile` children, each carrying `TileCoord { x, y }` and `Tile { walls, surface, seen, stepped }`
  2. Developer can observe a `Player` entity at `TileCoord` matching either the map-defined start tile or the `config.toml` override, facing the configured `Facing` direction (N/E/S/W), with a camera child
  3. Developer can inspect the `MapRoot` entity and see `EventTable`, `Neighbors`, and `HeadHints` attached as components (not loose resources), providing a scriptable entity handle for future opcode execution
  4. Developer can press F1 (or the configured debug keybind) and see a top-down overlay appear rendering the 16×16 grid as colored tiles plus wall-marker lines driven by `Tile.walls` and `Tile.surface`; pressing again hides it; it is NOT visible in the default view
  5. Developer can change the starting MAZE ID in a `config.toml` override (or adjust the compile-time constant), restart the app, and see a different map load — confirming the single-map hard-select is parameterized, not baked
**Plans**: TBD
**UI hint**: yes

### Phase 7: First-Person Sprite-Stack Renderer
**Goal**: The authentic outdoor first-person view — the visual moment the project becomes recognizably World of Xeen — rendered via a 132-slot ordered draw list reconstructed clean-room from spec-tier sources, with indoor rendering left parametric but not implemented
**Depends on**: Phase 6
**Requirements**: FP-01, FP-02, FP-03, FP-04, FP-05
**Success Criteria** (what must be TRUE):
  1. Developer can launch the app on the chosen outdoor Clouds cell and see the full outdoor first-person view rendered (GND + SKY + FWL/wall-fronts + SWL/wall-sides + SRF/surface sprites composited) at the current `TileCoord` and `Facing`
  2. Developer can rotate the `Player`'s `Facing` (via a debug toggle or eventual input) and see the view immediately redraw the 90°-rotated cone — front walls become side walls, visible tiles update
  3. Developer can step the `Player`'s `TileCoord` forward and see the rendered viewpoint shift to the new tile, with the correct environment set resolved from the target tile's `wallType`/`surfaceType` indices
  4. Developer can open `PROVENANCE.md` and see every decision behind the 132-slot ordering cited against spec-tier sources only — slot names from ScummVM `interface_scene.h` (header, not `.cpp`), wiki depth-tier documentation, and DOSBox observations — with no reference to tainted `.cpp` ordering
  5. Developer can grep the renderer code for an `IndoorDrawList` or 170-slot constant and see the `DrawList` type is parametric but the indoor variant is explicitly unimplemented (stub or `todo!()` gated behind the unused indoor code path)
**Plans**: TBD
**UI hint**: yes
**Research flag**: REQUIRED (highest-risk phase) — the 132-slot outdoor draw list ordering is not fully documented outside ScummVM's `interface_scene.cpp` (tainted). Plan-phase MUST run `/gsd-research-phase 7` to establish whether clean-room reconstruction from (wiki + slot-name patterns + DOSBox observation + hex-editor + ScummVM `.h` header) is tractable. If infeasible, the scope decision flips: ship Phase 6 top-down as v1 view and move Phase 7 to v1.1.

### Phase 8: Input + Tile Movement + Collision
**Goal**: Discrete keyboard input drives tile-grid movement with correct WoX turn-and-step semantics, passability checks against wall bytes, and camera follow — completing the milestone's "walk around one map" promise
**Depends on**: Phase 7
**Requirements**: CTRL-01, CTRL-02, CTRL-03, CTRL-04, CTRL-05
**Success Criteria** (what must be TRUE):
  1. Developer can press Arrow Up/Down to step forward/back one tile, Arrow Left/Right to turn 90° counterclockwise/clockwise in place, Ctrl+Left/Ctrl+Right to strafe sideways without turning, and Esc to quit — each pressed-once producing exactly one discrete action (no key-repeat auto-walk)
  2. Developer can hold an arrow key and observe it does NOT auto-repeat the step/turn (matches WoX discrete-tap semantics via `.just_pressed()`)
  3. Developer can attempt to step into a blocking wall or off the 16×16 edge and see the movement silently rejected — no position change, no crash, no `Moved`/`EnteredTile` event fired
  4. Developer can step forward onto a valid adjacent tile and observe, in the same frame, the camera follows the player to the new viewpoint and the first-person view redraws from there; `Moved` and `EnteredTile` events fire exactly once
  5. Developer can subscribe a test system to `MoveIntent` / `TurnIntent` events and verify the input plugin emits intents without directly mutating `TileCoord` or `Facing` — movement-system is the sole authority on state mutation
**Plans**: TBD

### Phase 9: Exit Gate + v1.0 Ship
**Goal**: Milestone-level verification that every v1.0 promise holds end-to-end against the user's own bytes — the gate that prevents a "looks done but cheats the pipeline" shipment
**Depends on**: Phase 8
**Requirements**: GATE-01, GATE-02, GATE-03, GATE-04, GATE-05
**Success Criteria** (what must be TRUE):
  1. Developer can delete `XEEN.CC` from the resolved install path and see the app refuse to start with a clear error; restoring it (or substituting another user's `XEEN.CC`) causes the app to boot and render that copy's bytes — proving no hardcoded stubs and no committed WoX assets
  2. Developer can walk the modding-seam checklist and confirm format crates have zero Bevy dependency, `.CC` archive boundaries are reified as labeled sub-assets, per-tile entities expose a scriptable surface, and no Bevy types leak out of `neex-*` into `wox-*`
  3. Developer can open `PROVENANCE.md` and see one entry per module citing spec-tier sources only; `git log --all --grep` for "ScummVM .cpp" / "ported from" returns zero commits or PR descriptions
  4. Developer can run the DOSBox pixel-diff harness across all three `AspectCorrectionMode` variants and see the output within bounded per-pixel delta of a captured DOSBox reference screenshot of the chosen map at the chosen facing
  5. Developer can `git tag v1.0` (after criteria 1–4 pass) and see the milestone closed; `BEVY_VERSION_NOTES.md` is updated with the v1.0 pin record
**Plans**: TBD

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5 → 6 → 7 → 8 → 9

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Foundations | 0/TBD | Not started | - |
| 2. Install Detection + CC Archive Decoding | 0/TBD | Not started | - |
| 3. Format Decoders (MAZE + Sprite + Palette) | 0/TBD | Not started | - |
| 4. Bevy Asset Pipeline | 0/TBD | Not started | - |
| 5. Pixel-Perfect 320×200 Render Canvas | 0/TBD | Not started | - |
| 6. World + Player + Debug Top-Down View | 0/TBD | Not started | - |
| 7. First-Person Sprite-Stack Renderer | 0/TBD | Not started | - |
| 8. Input + Tile Movement + Collision | 0/TBD | Not started | - |
| 9. Exit Gate + v1.0 Ship | 0/TBD | Not started | - |

---
*Roadmap created: 2026-04-16*
*Milestone: v1.0 "Walk Around One Map"*
