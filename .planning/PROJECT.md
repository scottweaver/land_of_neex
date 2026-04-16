# Land of Neex

## What This Is

A Rust, multi-platform reimplementation of *Might and Magic 4/5: World of Xeen* (1992–1994, originally DOS/VGA). Land of Neex reverse-engineers the original game's data formats and mechanics and rebuilds a clean-room engine on top of them — letting the original game (and eventually community-made adventures) run natively on modern systems without DOSBox. Built for retro-CRPG fans who own the original, and as a foundation for a data + scripting modding platform.

## Core Value

**Play World of Xeen natively on a modern Linux desktop, using the player's own original game assets, with pixel-perfect visual fidelity to the 1993 VGA original.**

Everything else — QoL features, modding, other platforms, MM5/World scope — orbits around this core. If any of those fail, the project still has value. If you can't load a player's WoX install and walk around a map, it's not a World of Xeen reimplementation.

## Current Milestone: v1.0 Walk Around One Map

**Goal:** Load a user-provided WoX install, decode one map's binary format, render it pixel-perfect in VGA, and let the player walk around it with keyboard — on Linux.

**Target features:**
- WoX installation detection (GOG or CD) + runtime asset loading
- XEEN.CC / DARK.CC archive parser exposing sprites, maps, text, sounds
- Binary decoder for one chosen map
- Pixel-perfect 320×200 VGA renderer, integer-scaled
- Tile-based keyboard movement matching the original grid
- Native Linux desktop build target
- Modding-ready architecture seams (asset loading, data representation, game state)

## Requirements

### Validated

<!-- Shipped and confirmed valuable. -->

- [x] **Foundations in place** (Phase 1, 2026-04-16) — Cargo workspace with 11 crates, Bevy 0.18 caret-pinned, Rust 1.89.0 toolchain pinned via `rust-toolchain.toml`, mold linker config, MIT OR Apache-2.0 dual license, `PROVENANCE.md` / `CONTRIBUTING.md` / `BEVY_VERSION_NOTES.md` policy docs, GitHub Actions CI with `cargo check/fmt/clippy/test` + committed-asset-byte guardrail, `DEV_ENVIRONMENT_SETUP.md` for per-distro builds (including Bazzite/atomic-Fedora via distrobox). The `neex-app` binary opens a Bevy 0.18 window on a fresh clone. All 7 FND requirements satisfied (FND-01..FND-07).

### Active

<!-- Current scope. Building toward these. -->

- [ ] Detect and load a user-provided World of Xeen installation (GOG or CD) — the engine reads assets from the user's own install, does not ship game data
- [ ] Parse the XEEN.CC / DARK.CC archive format and expose internal resources (sprites, maps, text, sounds)
- [ ] Decode a single map's binary format (whichever map is easiest to RE — defer choice to research)
- [ ] Render that map in the original pixel-perfect 320×200 VGA aesthetic, integer-scaled to the window
- [ ] Let the player walk around the map with keyboard (tile-based movement, matching the original's grid)
- [ ] Run natively on Linux desktop as a first-class target
- [ ] Design the codebase for future modding (data + embedded scripting) from day one — don't paint the architecture into a non-moddable corner

### Out of Scope

<!-- Explicit boundaries. Includes reasoning to prevent re-adding. -->

- **Line-by-line port of ScummVM's xeen engine** — GPL-3 contamination + loses idiomatic Rust (ECS) design. ScummVM and OpenXeen are *reference material* for data formats, not source to translate.
- **Shipping extracted game assets** — copyrighted. Players provide their own WoX install.
- **Save-game compatibility with original DOS saves** — designing our own serde-native format is cheaper and we're doing the RE work where it actually unlocks gameplay, not where it only unlocks importing a 30-year-old save file.
- **Auto-map / fog-of-war minimap** — original WoX had a Wizard Eye spell that served this role; preserving that mechanic is part of the appeal.
- **Save anywhere** — original required inns for saves; that mechanic is part of the game's design tension and stays.
- **Upscaled / redrawn art** — pixel-perfect original is the v1 target. Modernized art is a long-term maybe, not a v1 feature.
- **Windows / macOS / WASM in v1** — Linux desktop first; other platform plans deferred to research phase. Bevy supports all four, so this is a sequencing question not a feasibility one.
- **Combat, NPCs, quests, save/load in v1** — the first milestone is "walk around one map." Those systems come in later phases once the data pipeline and rendering pipeline work end-to-end.
- **Fresh binary analysis of XEEN.EXE** — file formats are already documented by the RE community. Disassembling the DOS EXE adds weeks and yields almost nothing new for our goals.

## Context

**The original game.** The `WoX/` subdirectory contains a GOG-installed copy of *Might and Magic 4-5: World of Xeen* — XEEN.EXE, XEEN.CC (Clouds of Xeen data archive), DARK.CC (Darkside of Xeen data archive), INTRO.CC, WORLD/ and MUSIC/ subdirectories, DOSBox configs, and the official manual PDF. This is the developer's reference copy and data source during development, not a redistributable asset — shipped game data is explicitly out of scope.

**Prior reverse-engineering work exists.** Two important projects inform this one:
- **ScummVM's `xeen` engine** (C++, GPL-3) — a complete, mature reimplementation. Read for *how the data is laid out and how mechanics work*, not to translate.
- **OpenXeen** (Java) — an incomplete but well-documented RE effort, particularly good on archive and map formats.

The game's file formats are also documented in community wikis and file-format reference sites. Land of Neex treats this factual knowledge as shared domain understanding and writes fresh Rust on top — clean-room, idiomatic, ECS-friendly.

**The long game.** v1 is "walk around one map on Linux." The eventual target is a full end-to-end playable *World of Xeen* (all of Clouds + Darkside + the combined endgame) on multiple platforms, with a data + scripting modding layer enabling custom adventures. That's years of work; the roadmap treats each capability as its own phase and defends the v1 scope hard.

**Developer context.** This is primarily a personal passion project — deep learning of Rust, reverse engineering, and CRPG internals, combined with a preservation impulse (keep WoX playable forever). Quality matters more than timeline. No external deadline, no shipping pressure.

## Constraints

- **Tech stack — Rust + Bevy**: ECS architecture fits CRPG (units, items, status effects, scripted triggers as components/systems), Bevy has strong multi-platform and wasm stories, and the modding goal benefits from ECS's natural extension points. Chosen over macroquad (too thin for long-term RPG systems) and winit+wgpu custom (too much yak-shaving).
- **Tech stack — embedded scripting (TBD: Rhai or Lua)**: The modding ambition is "data + scripting," not just data. Language choice deferred to research phase, but the architecture assumes one will exist.
- **Platform — Linux desktop only for v1**: Developer's primary OS. Other platforms are sequencing, not scope expansion. Bevy makes them achievable later without architectural rework.
- **Rendering — pixel-perfect 320×200 VGA, integer-scaled**: Authenticity is non-negotiable at v1. QoL overlays (journal, controls) are a modernization seam that can be added without breaking this.
- **Assets — user-provided, at runtime**: Legal necessity. The engine reads XEEN.CC / DARK.CC from a path the user configures. No asset redistribution.
- **Legal — clean-room with regard to ScummVM/OpenXeen source**: Study as reference, implement from formats. Avoids GPL-3 propagation and respects the spirit of independent reimplementation.
- **Modding readiness — don't paint into a corner**: v1 doesn't ship modding, but architecture decisions (asset loading, data representation, game state) must leave the door open to Data + Scripting modding later. This is the main tension against "simplest possible v1."

## Key Decisions

<!-- Decisions that constrain future work. Add throughout project lifecycle. -->

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Clean-room Rust — study ScummVM xeen + OpenXeen as reference, don't port | Avoids GPL-3 contamination; keeps idiomatic Rust (ECS) design; still delivers the learning goal | — Pending |
| Bevy as the game engine framework | ECS suits CRPG systems + modding extension points; multi-platform story including wasm; strong community | — Pending |
| Pixel-perfect 320×200 VGA, integer-scaled for v1 | Authenticity is a core value; simpler rendering than upscaling; QoL can be overlaid later | — Pending |
| Require player to supply original WoX install | Copyright; standard practice for this genre (OpenMW, ScummVM); aligns with preservation ethos | — Pending |
| v1 = "walk around one map on Linux desktop" | Forces the full data pipeline (archive → map → render → input) to work end-to-end before adding CRPG systems | — Pending |
| No save-game compatibility with original DOS format | RE cost doesn't unlock gameplay, only import of old saves; serde-native is cheaper | — Pending |
| Preserve original save-at-inns and no-automap mechanics | These are gameplay-design choices, not UX deficiencies; "modernization" ≠ "make it like every other modern CRPG" | — Pending |
| QoL scope for modernization: quest log + modern input (mouse/gamepad/rebinding) only | Tight v1-adjacent modernization scope; avoids scope creep into "just rewrite it as a 2026 RPG" | — Pending |
| Full WoX (Clouds + Darkside + World) as long-term target, not v1 | Honest about ambition; v1 scope stays disciplined | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-04-16 after completing Phase 1 (Foundations)*
