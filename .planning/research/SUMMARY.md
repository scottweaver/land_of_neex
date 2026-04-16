# Project Research Summary

**Project:** Land of Neex
**Milestone:** v1.0 "Walk Around One Map"
**Domain:** Clean-room Rust + Bevy reimplementation of a 1993 DOS/VGA first-person CRPG (Might & Magic 4–5: World of Xeen), Linux desktop, pixel-perfect 320×200 VGA, with modding-ready architectural seams baked in from day one.
**Researched:** 2026-04-16
**Confidence:** HIGH on stack/features/pitfalls; MEDIUM-HIGH on architecture (one material scope disagreement — see "Scope Decision Pending" below).

## Executive Summary

Land of Neex v1.0 is a single-milestone slice of a multi-year clean-room Rust reimplementation of *World of Xeen*: detect the user's GOG/CD install, parse the `.CC` archives, decode one map, render it pixel-perfect at 320×200, and walk around it with the keyboard on Linux. Research converges strongly on the technical foundation — pin **Bevy 0.18**, parse binary formats with **binrw**, split the workspace into Bevy-free format crates (`wox-archive`, `wox-map`, `wox-sprite`, `wox-text`) and Bevy plugin crates (`neex-assets`, `neex-world`, `neex-render`, `neex-input`, `neex-engine`, `neex-app`), and reify `.CC` archives as Bevy assets with labeled sub-assets (same pattern Bevy's built-in GLTF loader uses). The workspace split is the single most consequential v1 decision for long-term moddability: format crates with zero Bevy dependency become the stable contract third-party tooling and mods eventually target.

The research also converges on major risks and their structural mitigations. GPL-3 contamination from ScummVM's `engines/mm/xeen` is avoidable by a written two-tier provenance policy (wiki/OpenXeen/hex-editor = spec tier; ScummVM C++ = tainted tier) committed in Phase 0. Linux case-sensitivity must be solved by a VFS shim at install-detection time, before any file I/O call sites exist. The CC archive has three distinct concerns (rolling-XOR TOC decryption, 0x35 payload XOR, 16-bit filename hash) that must be unit-tested independently against real-file golden vectors. And the pixel-perfect renderer has a non-obvious trap: VGA mode 13h's 1.2 pixel aspect ratio means plain integer scaling produces a subtly-squashed image — correct output requires either 5×6 sub-pixel scaling (clean at 1600×1200 / 1920×1200) or letterboxed-integer modes.

**One material scope disagreement between researchers needs a user decision before roadmapping: FEATURES.md says v1 must ship first-person sprite-stack rendering (it IS World of Xeen); ARCHITECTURE.md proposes top-down tile rendering for v1 with first-person deferred to Phase 2. See "Scope Decision Pending" below. My recommendation sides with FEATURES — top-down would fail PROJECT.md's "pixel-perfect visual fidelity to the 1993 VGA original" smell test — but this is a user call.**

---

## Scope Decision Pending: First-Person vs Top-Down for v1

The two researchers reached different conclusions; both arguments are coherent; they cannot both be right about v1 scope.

### The FEATURES.md position: first-person sprite-stack IS v1

- WoX is **not a raycaster** and **not 3D** — it's a pre-rendered sprite-stack compositor. ScummVM's `interface_scene.{h,cpp}` hard-codes an `OutdoorDrawList` with exactly **132 entries** (and an `IndoorDrawList` with 170); each slot is a named sprite position like `_swl_0F1R` / `_fwl_4F4R` at a fixed depth/angle. The draw pipeline is an ordered blit loop with depth keys, not geometry.
- The sprite-stack renderer is "not hard" — it's a fixed set of ~132 draw positions, each sourced from a named sprite at a known scale. No raycast math, no shaders, no geometry.
- Top-down **throws away the one part of the pipeline that is most documented** (the draw-slot list is literally in ScummVM's header file and cross-referenced on the Xeen wiki). The hard parts — CC parsing, MAZE decoding, palette, sprite decoding — are the same either way.
- Shipping top-down creates a second-renderer debt: either throw it away or maintain two render paths. Either choice harms v1.
- Recommended starting cell: **the Clouds-of-Xeen outdoor cell containing Vertigo** (outdoor = 132-slot list, not 170; self-contained single 16×16 MAZE; maximally documented).

### The ARCHITECTURE.md position: top-down is v1, first-person is Phase 2

- The 3D view is explicitly deferred ("v1 ships top-down tile rendering only; the 3D view is Phase 2").
- The data schema is designed so deferral is cheap: `Tile.walls: [WallId; 4]` preserves the per-side wall byte, which is the exact 3D input. Phase 2's first-person renderer reads the same ECS without schema changes.
- The v1 top-down view is "a stepping stone; Phase 2's 3D view is a full rewrite of `neex-render`, and that's fine — by design the render crate is the one that is allowed to be rewritten."

### Recommendation: ship first-person for v1

**Side with FEATURES.** Reasons:

1. **PROJECT.md is unusually firm on visual authenticity.** "Play World of Xeen natively on a modern Linux desktop … with pixel-perfect visual fidelity to the 1993 VGA original." A top-down slice is not visually World of Xeen.
2. **Milestone-cheat risk (Pitfall 12).** Top-down v1 risks satisfying the letter of "walk around one map" while missing its spirit.
3. **The renderer rewrite ARCHITECTURE.md hand-waves past is not small.** Environment-set loading, palette handling, sprite decoder integration are all load-bearing work regardless; doing top-down first means doing most of that work *twice* or *not at all* in v1.
4. **The complexity gap is smaller than it looks.** Draw-list ordering is mechanical; sprite blitting is ordinary 2D Bevy; no shaders, depth buffers, or perspective math.

**Keep the debug top-down overlay** — both researchers agree it's cheap and valuable for verifying the map decoder *before* the sprite pipeline works. Ship it as a toggle-able debug tool (not user-facing UI).

**Honest uncertainty (CRITICAL):** the full 132-slot ordering is not fully documented outside ScummVM's `interface_scene.cpp`, which is GPL-3 tainted-tier per Phase 0 policy. The *header* slot names are spec-tier safe; the `.cpp` ordering is not. **Research flag: Phase 6 must establish whether clean-room reconstruction from (wiki + slot-name patterns + DOSBox observation + hex-editor) is tractable. If infeasible, Scope Decision flips to top-down-v1 and first-person moves to v1.1.**

**Action:** confirm first-person-v1 (recommendation) or top-down-v1 before roadmap. The phase breakdown below assumes first-person-v1.

---

## Minor Disagreements (Reconcile, Don't Block)

### `bevy_pixcam` (STACK) vs custom ~80-LOC render-to-texture (ARCHITECTURE)

Both are valid; neither researcher identified the other's choice.

- **STACK's case for `bevy_pixcam`:** community-incumbent, tracks Bevy 0.17/0.18 via branches, ~200 LOC we don't maintain.
- **ARCHITECTURE's case for rolling our own:** ~80 LOC render-to-texture + integer-scale on `WindowResized`; the two-camera pattern composes cleanly with future palette-cycling / CRT-overlay passes that `bevy_pixcam` isn't designed for.

**Recommendation:** start with `bevy_pixcam` in v1; plan to absorb its source if Phase 2+ requires custom post-processing. STACK.md explicitly documents this absorb-and-modify path. Lower-risk v1 choice; custom render-target is the right Phase 2 choice once palette effects are in scope.

### Crate naming

STACK: `lon_core` + `lon_app` (coarse 2-crate split). ARCHITECTURE: `wox-*` + `neex-*` (finer-grained, one format crate per format). **Go with ARCHITECTURE's naming** — finer split is better for modding.

---

## Key Findings

### Recommended Stack (`.planning/research/STACK.md`)

**Core:**
- **Rust 1.89+ edition 2021** (MSRV gated by Bevy 0.18.1's published `rust-version`; workspace stays on edition 2021)
- **Bevy 0.18** (pinned caret, not git; upgrade only at milestone boundaries)
- **binrw 0.15** (seekable binary parser — beats `nom`/`deku`/`zerocopy` for the CC TOC+payload layout)
- **bevy_pixcam 0.18** (pixel-perfect 320×200 integer camera)
- **thiserror + anyhow**, **serde + toml**, **directories + walkdir**, **tracing + tracing-subscriber**

**Deferred (explicitly not v1):** `bevy_ecs_tilemap` (wrong abstraction), `bevy_mod_scripting` (no scripting v1), Rhai/mlua (deferred, data formats kept script-friendly), `leafwing-input-manager` (hard-coded bindings v1), `lib_game_detector` (30 lines of XDG scan is cheaper).

**Dev tooling:** cargo workspaces, `mold` linker, Bevy `dynamic_linking` dev-feature, `cargo-nextest`, `xxd`/`hexyl`.

### Expected Features (`.planning/research/FEATURES.md`)

**Must have (table stakes):**
- WoX install detection (GOG + CD + user override)
- CC archive parser (uint16 count, XOR 0x35, rolling-XOR TOC, filename hash)
- Palette decoder (6-bit RGB × 256; scale with `(v << 2) | (v >> 4)`, not `<< 2`)
- Sprite file decoder (opcode-length RLE, transparency)
- MAZExxxx.DAT decoder (16×16 tiles, 4-nibble walls, wallTypes/surfaceTypes indirection, N/E/S/W neighbors, IS_OUTDOOR flag, lower-left origin)
- Environment-set loader (GND/SKY/FWL/SWL/SRF)
- First-person sprite-stack renderer (132-slot outdoor draw list) — assumes first-person-v1
- Tile-grid movement + facing + passability
- Keyboard input (arrows + Ctrl+arrows strafe + Esc)
- 320×200 integer-scaled framebuffer, nearest-neighbor + PAR correction
- Debug top-down overlay (dev toggle)
- Asset-source abstraction seam (trait shape, no mod loader yet)

**Should have (preserves seams without v1 cost):** modding-ready asset loading, clean data model distinct from binary layout, multi-platform readiness, UI overlay seam.

**Defer (v1.1+):** second map, map-to-map transitions, indoor 170-slot draw list, monster/object decor, text/dialog decoder, input rebinding UI.

**Anti-features (explicit not-v1):** combat, NPCs/conversations, save/load, automap UI (Wizard Eye is the intended mechanic), multi-map seamless transitions, party/inventory, music/sound, XEEN.EXE disassembly, ScummVM port, upscaled art, mouse input.

**Recommended starting map:** Clouds-of-Xeen outdoor cell containing Vertigo (~B3 outside-world grid). LOW confidence on exact numeric MAZE ID — confirm by extracting archive.

### Architecture Approach (`.planning/research/ARCHITECTURE.md`)

```
Format crates (no Bevy dep — stable modding contract):
  wox-install  detect GOG/CD, validate files
  wox-archive  .CC parser, hash, TOC, entry extraction
  wox-map      MAZE.DAT + .MOB + .EVT + .HED → Map (events as IR, not executed)
  wox-sprite   sprite/FWL/SWL/GND/SKY/OBJ/MON → indexed-color + palette resolve
  wox-text     text table decoder

Bevy plugin crates:
  neex-assets  AssetLoaders, labeled sub-assets, one-and-only bridge
  neex-world   MapRoot entity, 256 Tile children, Player, Facing, movement
  neex-render  320×200 canvas render-to-texture, output camera, first-person draw
  neex-input   keyboard → MoveIntent/TurnIntent events
  neex-engine  PluginGroup aggregator
  neex-app     thin binary (main, CLI, platform glue)
```

**Schema preservation promise:** `TileCoord`, `Tile`, `Facing`, `MapRoot`, `MoveIntent`, `Moved` must not change shape v1→v2+. Combat adds `Party`/`Character` *alongside* `Player`; NPCs add `Npc` marker; scripts hook `EnteredTile`.

### Critical Pitfalls (`.planning/research/PITFALLS.md` — top 6 of 12)

1. **GPL-3 contamination from ScummVM** (Phase 0) — written two-tier policy: wiki/OpenXeen/hex-editor = spec tier; ScummVM C++ = tainted. `PROVENANCE.md` cites spec sources per module. Block PRs mentioning "ported from ScummVM."
2. **Linux case-sensitivity** (Phase 1) — `VfsLayer` shim at install-detection, lowercase→actual-case index, every `File::open` outside VFS is a bug; 16-bit CC filename hash must lowercase before hashing.
3. **CC archive decoding correctness** (Phase 1) — three independent concerns (rolling-XOR TOC, 0x35 payload, filename hash) as separate modules with independent unit tests + golden-file tests against ~5 known files.
4. **VGA 1.2 pixel aspect ratio** (Phase 3) — `AspectCorrectionMode { AuthenticCrt (5:6 PAR default) / SquarePixel / Letterboxed1600x1200 }`; `ImagePlugin::default_nearest()`; HDR off; tonemapping off; palette scaling `(v << 2) | (v >> 4)`; pixel-diff vs DOSBox reference.
5. **Bevy version churn** (Phase 0) — pin caret `"0.18"`, never git; upgrade only at milestone boundaries; audit each plugin for 0.18 compat.
6. **Milestone cheats bypassing pipeline** (Phase 5 exit gate) — exit criterion: *delete XEEN.CC → app refuses to start; replace with another user's copy → it loads and renders their bytes*. No committed WoX data (CI-greps for `*.CC`/`MAZE*`/`*.TIL`).

**Also critical (rolled into phase descriptions):** MAZE format variant confusion (`GameVariant` enum from day 1), decoder/renderer/physics coupling (three-layer split enforced Phase 2), ECS resource misuse (no single mega-`GameState`), modding-seam anti-patterns (layered asset sources, serde-ready types, no Bevy-type leakage), decoder correctness without formal spec (unit + golden-file + DOSBox pixel-diff), Bevy main/git deps (policy ban).

---

## Implications for Roadmap

**Eight v1 phases.** Ordering is tight — the DAG is the critical path and every phase past the first has a hard dependency.

### Phase 0: Project Bootstrap & Legal/Version Discipline
**Rationale:** Before a single line of format-decoding code, establish non-negotiable foundations. Pitfalls 1, 6, 11 all anchor here; retrofitting is expensive-to-impossible.
**Delivers:** Empty Bevy 0.18 window; workspace with 10 crate skeletons; `PROVENANCE.md`; `CONTRIBUTING.md` with "no ScummVM source reading" + "no Bevy git deps" rules; CI (cargo-check/fmt/clippy + grep-guards for WoX data and git deps); `BEVY_VERSION_NOTES.md`.
**Avoids:** Pitfalls 1, 6, 11.

### Phase 1: Install Detection + CC Archive Decoding
**Rationale:** Longest pole on the critical path. Three independent concerns (TOC decryption, payload decryption, filename hashing) shipped together with install detection (shares the VFS layer).
**Delivers:** `wox-install`, `wox-archive`, `VfsLayer`; golden-file tests against dev's `XEEN.CC`; CLI `--wox-path`; config.toml.
**Avoids:** Pitfalls 2 (case), 3 (CC decoding), 9 (decoder correctness).
**Research flag:** rotate-and-add hash cross-check vs `woxar`; TOC rolling-XOR schedule from wiki + observable XEEN.CC (spec-tier only).

### Phase 2: MAZE + Sprite Format Decoders
**Rationale:** Siblings in DAG; both fixture-testable without Bevy. `GameVariant` enum lands here even for single-variant v1 (retrofitting is expensive). Events decode to IR; v1 doesn't execute, must round-trip-decode.
**Delivers:** `wox-sprite` (RLE, transparency, palette application with correct 6→8 bit scaling); `wox-map` (MAZE.DAT + .MOB + .HED + .EVT IR; `GameVariant` threaded through; Y-flip at load not render); `.PAL` decoder.
**Avoids:** Pitfalls 4 (MAZE variants), 8 (decoder/renderer coupling), 10 (modding seams).
**Research flag:** MAZExxxx.DAT byte-exact offset table per `GameVariant`; `.EVT` full opcode table (decode, not execute); sprite transparency variants across families.

### Phase 3: Bevy Asset Pipeline
**Rationale:** The one-and-only bridge between format-layer plain Rust and Bevy ECS. Labeled sub-assets same as Bevy's GLTF loader.
**Delivers:** `neex-assets` plugin — `AssetLoader<CcArchive>` with labeled sub-asset explosion, `AssetLoader<WoxMap>`, sprite→`Image` conversion, `AppState::LoadingArchives` boot flow, archive-source trait (layered resolver ready for mod-pack overrides).
**Avoids:** Pitfalls 7 (stashing bytes in Resource), 10 (modding seams).

### Phase 4: Pixel-Perfect 320×200 Render Canvas
**Rationale:** Independent of world-spawn (parallel with Phase 5). Locks in `AspectCorrectionMode`, two-camera render-to-texture pattern.
**Delivers:** `neex-render` canvas — 320×200 `Image` render target, world camera + output camera, `fit_canvas_to_window`, `AspectCorrectionMode { AuthenticCrt, SquarePixel, Letterboxed1600x1200 }`, `default_nearest()`, HDR off, tonemapping off, DOSBox pixel-diff harness.
**Avoids:** Pitfall 5 (PAR correction — single most common retro-project failure).
**Research flag:** verify Bevy 0.18 `ScalingMode::WindowSize(f32)` semantics unchanged from 0.17.

### Phase 5: World Spawn + Top-Down Debug View
**Rationale:** Sibling of Phase 4. De-risks map decoder before sprite complexity is layered. Ships as **dev-only debug overlay** in final product (assuming first-person-v1).
**Delivers:** `neex-world` plugin — `MapRoot` + 256 `Tile` children, `TileCoord`/`Facing`/`Player` components, `EventTable`/`Neighbors`/`HeadHints` on `MapRoot`, debug top-down renderer (colored squares per `SurfaceKind`, wall markers per `Tile.walls`), `TILE_SIZE` + helpers, "load one map" boot flow hard-selecting chosen MAZE ID.
**Avoids:** Pitfalls 7, 8.

### Phase 6: First-Person Sprite-Stack Renderer (assumes first-person-v1)
**Rationale:** The scope-decision phase. Where the project becomes *visually* World of Xeen.
**Delivers:** Outdoor renderer — environment-set loading per map's wallType/surfaceType indices, 132-slot draw list reconstructed clean-room from wiki + slot-name patterns + DOSBox observation, depth-tiered wall lookup (distance 0-3), ordered blit with z-keys, indoor renderer stub (parametric `DrawList` type, 170-slot not implemented).
**Avoids:** Pitfall 1 by reconstructing slot list from spec-tier only.
**Research flag (HIGH importance):** 132-slot ordering not fully documented outside ScummVM `.cpp` (tainted). **If clean-room reconstruction proves infeasible, fall back: ship Phase 5 top-down as v1 view; move Phase 6 to v1.1.** Single phase most likely to trigger Scope Decision reversal.

### Phase 7: Input + Tile Movement + Collision
**Rationale:** Final gameplay phase. After this: v1.0 SHIPS.
**Delivers:** `neex-input` (keyboard → `MoveIntent`/`TurnIntent`); movement system (intent → passability check → state mutation → result events); `camera_follow_system`; border-reject behavior; `EnteredTile` emitted (Phase 2+ consumes).
**Avoids:** Pitfall 7 (intent/result pair preserves scripting hook point).

### Phase 8 (Exit Gate): Milestone Audit + Ship Criteria
**Rationale:** Pitfall 12 exit criterion is non-trivial. Modding-seam audit walks code: "what must a modder not touch?"
**Delivers:** End-to-end CI against synthetic minimal CC; modding-seam checklist signed; `PROVENANCE.md` complete per module; no committed WoX data; aspect-ratio modes verified vs DOSBox; Bevy version notes updated; v1.0 tag.

### Phase Ordering Rationale

- **P0 first** (preventive, retrofitting is expensive).
- **P1 longest pole** (everything downstream depends on CC parsing).
- **P2 and P4 are siblings of critical path** (format crates vs Bevy canvas have no mutual dependency).
- **P3 cannot start until P2 exposes `WoxMap`** (but can stub sprites while P2 sprite decoder stabilizes).
- **P5 gates P6** (top-down is debug tool that proves decoder before sprite-compositing).
- **P6 and P7 can proceed in parallel once P5 is live** (P7 only needs tile data + facing + passability).
- **P8 is a gate, not work.**

### Research Flags

**Likely needing `/gsd-research-phase`:**
- **Phase 1:** CC TOC rolling-XOR schedule semantics; `woxar` hash cross-check.
- **Phase 2:** MAZExxxx.DAT byte-exact offsets per `GameVariant`; `.EVT` opcode table; sprite transparency variants.
- **Phase 6 (highest risk):** 132-slot outdoor draw list ordering — clean-room reconstruction tractability. If infeasible, Scope Decision flips to top-down-v1.

**Standard patterns (skip research):**
- **Phase 0:** Workspace/Cargo/Bevy bootstrap — execute.
- **Phase 3:** `AssetLoader` with labeled sub-assets — documented on bevy.org — execute.
- **Phase 4:** Render-to-texture + integer-scale — either `bevy_pixcam` or ~80 LOC — execute.
- **Phase 5:** Per-tile entities + top-down grid draw — ordinary Bevy — execute.
- **Phase 7:** `ButtonInput::just_pressed` + intent/result events — stock Bevy — execute.

---

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | Bevy 0.18 + binrw backed by official docs + community consensus. Rhai vs mlua is MEDIUM but deferred. |
| Features | HIGH | Xeen formats well-documented (wiki + XeenTools + OpenXeen + ScummVM header-level). Local XEEN.CC hex inspection corroborates. LOW-confidence items (exact Vertigo MAZE ID, sprite transparency variants) flagged inline. |
| Architecture | MEDIUM-HIGH | Bevy API choices + crate layout + asset pipeline HIGH. Xeen format structure MEDIUM (not byte-verified). First-person-vs-top-down is a genuine scope-decision gap, not a confidence gap. |
| Pitfalls | HIGH | GPL, case-sensitivity, VGA PAR, Bevy churn HIGH-confidence with multiple authoritative sources. MEDIUM on GOG-vs-CD hash differences and opcode IR completeness — both flagged for later phases. |

**Overall:** HIGH for proceeding to roadmap, conditional on user resolving Scope Decision.

### Gaps to Address

- **Scope Decision (CRITICAL, block before roadmap):** first-person-v1 (recommended) vs top-down-v1. Default assumption in phase breakdown is first-person-v1.
- **Exact MAZE ID for starting map:** in Clouds outdoor grid (~B3) but numeric ID needs archive extraction. Address in Phase 1.
- **132-slot outdoor draw list ordering:** single highest-risk unknown. Needs clean-room reconstruction plan in Phase 6 research; fallback is top-down-v1 + first-person-v1.1.
- **`.EVT` opcode completeness:** all opcodes on chosen map must round-trip-decode even though v1 doesn't execute; incomplete opcodes force modding-seam redesign. Address in Phase 2 with round-trip assertion tests.
- **GOG vs CD file differences:** XEENFIX patch notes reference but specific hashes not recovered. Address when install detection expands beyond dev's copy.
- **OpenXeen license verification:** classified spec-tier on assumption; confirm LICENSE at Phase 0, downgrade to tainted-tier if GPL.

---

## Sources

### Primary (HIGH confidence)
- Bevy 0.18 release notes (2026-01-13) — https://bevy.org/news/bevy-0-18/
- Bevy `AssetLoader` + `LoadContext` labeled assets — https://docs.rs/bevy/latest/bevy/asset/trait.AssetLoader.html
- Unofficial Bevy Cheat Book — https://bevy-cheatbook.github.io/
- binrw 0.15 — https://docs.rs/binrw
- bevy_pixcam (atomicptr) — https://github.com/atomicptr/bevy_pixcam
- CC File Format — Xeen Wiki — https://xeen.fandom.com/wiki/CC_File_Format
- MAZExxxx.DAT File Format — Xeen Wiki — https://xeen.fandom.com/wiki/MAZExxxx.DAT_File_Format
- Sprite File Format — Xeen Wiki — https://xeen.fandom.com/wiki/Sprite_File_Format
- Environment Set — Xeen Wiki — https://xeen.fandom.com/wiki/Environment_Set
- Mode 13h — Wikipedia — https://en.wikipedia.org/wiki/Mode_13h
- VOGONS — True aspect ratio of VGA mode 13h — https://www.vogons.org/viewtopic.php?t=17110
- Local evidence: /var/home/scott/Projects/land_of_neex/WoX/XEEN.CC hex-inspected — first 2 bytes `d7 03` LE = 983 files

### Secondary (MEDIUM confidence)
- ScummVM `engines/mm/xeen` header files (spec-tier structural reference only; `.cpp` tainted) — https://github.com/scummvm/scummvm/tree/master/engines/mm/xeen
- OpenXeen (Java) — license verification pending Phase 0 — https://github.com/busyDuckman/OpenXeen
- XeenTools (C) — https://github.com/HiPhish/XeenTools
- woxar (Rust CC tool) — https://github.com/FrostyHitoshura/woxar
- GameFAQs Clouds outside-world map — https://gamefaqs.gamespot.com/pc/564552-might-and-magic-iv-clouds-of-xeen/map/2984-outside-world-map
- Bevy Migration Guide 0.16→0.17 — https://bevy.org/learn/migration-guides/0-16-to-0-17/
- OpenMW Forum — Case Sensitivity discussion — https://forum.openmw.org/viewtopic.php?t=57

### Tertiary (LOW confidence — validation during implementation)
- Exact numeric MAZE ID for Vertigo outdoor cell (resolve Phase 1 post-extraction)
- Full 132-slot outdoor draw list ordering (resolve Phase 6 research; may trigger Scope Decision reversal)
- GOG vs CD install file hash differences (resolve when install detection expands)
- XEENFIX patch — https://archive.org/details/XEENFIX_ZIP — confirms version-specific bugs; specifics not recovered
