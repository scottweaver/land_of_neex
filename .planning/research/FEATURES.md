# Feature Research — Land of Neex v1.0 "Walk Around One Map"

**Domain:** Clean-room reimplementation of a 1992–1994 DOS/VGA first-person CRPG (Might & Magic 4–5: World of Xeen) in Rust + Bevy
**Researched:** 2026-04-16
**Confidence:** HIGH (Xeen file formats and rendering approach are well-documented by the Xeen Fandom wiki, ScummVM's `engines/mm/xeen` source, the XeenTools C library, the OpenXeen Java project, and the woxar archive tool. Hex inspection of the local `WoX/XEEN.CC` corroborates the documented CC header. LOW-confidence items are flagged in-line.)

---

## The Scope-Defining Decision: How Does "Walking Around One Map" Actually Render?

**This is the single biggest v1 lever and it comes before any feature discussion, because the answer reshapes the whole feature list.**

### What the original game does

World of Xeen uses a **first-person pseudo-3D view** — not raycasting (Wolfenstein-style), not real 3D, but a **sprite-stack technique**: the main viewport shows a fixed set of pre-drawn wall/floor/sky/object sprites composited into discrete, pre-computed "slots" relative to the player's forward-facing tile.

Evidence: ScummVM's `engines/mm/xeen/interface_scene.{h,cpp}` defines two draw lists — `OutdoorDrawList` with **132 entries** and `IndoorDrawList` with **170 entries** — and the slot names encode their depth/angle position: `_swl_0F1R` (side wall, 0 forward / 1 right), `_fwl_4F4R` (front wall, 4 forward / 4 right), etc. Wall sprite files themselves come in depth-tiered variants (`.FWL` = close front walls, `.SWL` = side walls, with subsequent distance levels in additional files). This is a sprite-compositing pipeline with hand-picked draw-order slots, not a raycaster.

There is **also** a small top-down minimap in the UI (`interface_minimap.{h,cpp}`) that appears when the Cartography skill is present or the Wizard Eye spell is active — but that is secondary UI, not the primary view.

### v1 rendering recommendation: **first-person view, NOT top-down**

It is tempting to "start simple" with a top-down renderer. **Do not do this.** Reasons:

1. **Core value is pixel-perfect authenticity.** PROJECT.md says: "Play World of Xeen natively on a modern Linux desktop, using the player's own original game assets, with pixel-perfect visual fidelity to the 1993 VGA original." A top-down slice is not visually World of Xeen. Shipping it as v1 would validate nothing about the actual art pipeline.
2. **Top-down does not de-risk the hard parts.** The asset pipeline (CC → sprites → palette → VGA framebuffer), the map data model, the movement grid, and the coordinate system are the same either way. Top-down skips only the draw-slot compositing — the one part that's most *documented* (the slot list is literally spelled out in ScummVM's header).
3. **The sprite-stack renderer is not hard.** It's a fixed set of ~130 draw positions, each sourced from a named sprite at a known scale. No raycast math, no shaders, no clever geometry. It's an ordered blit loop with depth keys.
4. **Top-down creates a second-renderer debt.** Building top-down first means either throwing it away or maintaining two rendering paths forever. Neither serves v1.

**However**, a minimal **debug top-down overlay** (the minimap style — render the 16×16 tile grid as colored squares) is cheap and worth doing *in addition to* the first-person view. It's useful for verifying the map decoder before the sprite pipeline works, and it mirrors the original's in-UI minimap. Treat it as a debug tool that graduates into the real UI overlay later.

### What this means for v1 feature scope

The "walk around one map" slice must include:

- Full CC archive decoder (to pull sprites)
- Sprite file decoder + palette pipeline (to get VGA-accurate pixel data)
- MAZE file decoder (tile grid + wall-type/surface-type indirection tables)
- Environment-set asset loading (GND, SKY, FWL, SWL, SRF — the sprite files the renderer composites)
- First-person sprite-stack renderer with the correct ~130 draw slots
- Turn+step movement with facing direction feeding the renderer
- A 320×200 framebuffer integer-scaled to the window

Everything else (combat, NPCs, spells, party, save/load, automap UI, music) is out of v1 scope per PROJECT.md and confirmed by this research.

---

## Feature Landscape

### Table Stakes (v1 MUST have these to match "walk around one map")

Features without which the v1 slice either doesn't work or isn't recognizably World of Xeen.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| **WoX install detection + path config** | PROJECT.md requires user-provided install (legal constraint) | LOW | Detect GOG (via `goggame-1207661233.info`) and CD layouts; fall back to user-configurable path. Verify `XEEN.CC` and `DARK.CC` exist and read their 2-byte file counts. |
| **CC archive parser (XEEN.CC / DARK.CC)** | All sprites, maps, and text are inside these archives | MEDIUM | uint16 LE file count (unencrypted) → 8-byte TOC entries (encrypted, XOR 0x35 after rotate-and-add) → file payload (encrypted). Hex of `XEEN.CC` confirms: starts `d7 03` = 983 files. Per-file size cap 64KB, offsets 24-bit. See Sources. |
| **Filename → hash lookup** | CC archives key by 16-bit hash, not filename | LOW | "Rotate and add" algorithm is documented. Ship a known-filename dictionary (from woxar's `data/*.fl`, or recompute from a name list) for dev convenience. Hash collisions are rare enough in practice to ignore for v1. |
| **Sprite file decoder** | Walls, ground, sky, objects are all sprite files | MEDIUM | Custom RLE-like opcode/length format (3-bit opcode in top of a byte, 5-bit length in bottom). Each sprite file is a header (frame count + cell offsets) + per-cell pixel runs keyed against a palette. Cell sizes: 320×200 or 216×132 for VGA frames. |
| **Palette loading (.PAL)** | Sprites are 8-bit indexed color | LOW | 6-bit-per-channel VGA palette (0–63 range per RGB). Map to 8-bit in shader / CPU blit by shifting. Game swaps palette per environment. |
| **MAZExxxx.DAT decoder (single map)** | Describes the tile grid to render | MEDIUM | 16×16 tiles. Per tile: uint16 WallData (4 nibbles = N/E/S/W wall indices into `wallTypes[16]` lookup), byte CellFlag (surface index into `surfaceTypes[16]` + flags: inside, has object, darkened). Also maze number, 4 N/E/S/W extension-map IDs, flags (IS_OUTDOOR is the key one for picking the indoor vs outdoor draw list), difficulty, trap damage, run-from-position, visibility bitmap. Origin is **bottom-left**, must flip vertically to draw. |
| **Environment-set loading (GND, SKY, FWL, SWL, SRF)** | These are the actual pixels the renderer composites | MEDIUM | `xxxx.GND` (ground tile), `xxxx.SKY` (sky backdrop), `.FWL` (close front walls), `.SWL` (side walls at depth), `.SRF` (outdoor surface decorations, 25 frames per sprite). Environment set name comes from the map's wallType / surfaceType tables. |
| **First-person sprite-stack renderer (outdoor draw list)** | This IS the view | HIGH | Fixed ordered list of ~132 DrawStruct slots for outdoors. For each slot: look up a sprite (by wall/surface type + distance + angle), blit to viewport at slot's xy position. Viewport is 216×132 centered in 320×200. |
| **Pixel-perfect 320×200 framebuffer, integer-scaled** | PROJECT.md constraint | LOW | Bevy: render to a 320×200 texture, display with `FilterMode::Nearest` scaled by `floor(min(window_w/320, window_h/200))`. Letterbox the remainder. |
| **Tile-based grid movement** | The game moves in discrete tile steps | LOW | State = `(tile_x, tile_y, facing ∈ {N,E,S,W})`. Move forward = step one tile in facing direction if destination tile is passable. Turn = rotate facing in place, 90° increments. |
| **Passability check from wall nibbles** | Can't step through walls | LOW | For move-forward: look up wall nibble on the current tile's "facing" side; if wallTypes[nibble] is a blocking wall, reject move. Outdoor maps also use `CellFlag.FLAG_INSIDE` and surface type to block (e.g., water, trees). |
| **Keyboard input: arrow keys + Ctrl modifiers** | Matches the original | LOW | Up = step forward. Left/Right = turn. Ctrl+Left / Ctrl+Right = strafe (step sideways without turning). Down = step back (180° turn + step in original, or just step back without turning — both are defensible; original's behavior is single-tile back-step). Numpad mappings as alt bindings. |
| **Bevy window + game loop on Linux** | Target platform | LOW | Bevy on Linux (Wayland + X11 both well-supported). Nothing unusual. |

### Differentiators (v1 preserves these as architectural seams; shipped value comes later)

Features that are **not** implemented for v1 but where v1 must not close the door.

| Feature | Value Proposition | Complexity (when built) | Notes for v1 |
|---------|-------------------|------------------------|--------------|
| **Modding-ready asset loading** | Long-term: data + scripting modding platform | MEDIUM | Architect asset loading as a trait/resource indirection. A mod can inject a virtual CC archive or override specific assets by hash/name without recompiling. v1 just needs the `AssetSource` abstraction to exist; no actual mod-layer code. |
| **Clean-room data model distinct from original binary layout** | Idiomatic Rust types + ECS + future save format | MEDIUM | Parse MAZExxxx.DAT into an `Rust` struct like `struct Maze { tiles: [[Tile; 16]; 16], wall_types: [WallType; 16], ... }`, not raw bytes. Tile → Bevy entities (or one entity per map with tile grid as a component) is a next-phase decision; for v1, data layer and render layer should be cleanly separable. |
| **Multi-platform readiness** | Win/mac/WASM later | LOW | Bevy gives this nearly free. Avoid Linux-specific crates (`inotify`, etc.) for core systems. Keep file I/O `std::fs` or `bevy_asset`. |
| **Quest-log / modern-input QoL overlay seam** | PROJECT.md names these as v1-adjacent | LOW | v1 doesn't ship either, but the Bevy UI layer should be separate from the 320×200 pixel viewport (render viewport into a texture, UI in a separate overlay pass at native resolution). This is free if done right from day one; expensive to retrofit. |

### Anti-Features (things that sound like "walk around one map" but are NOT v1)

Features that look like they belong in v1 but are actually phase 2+. Each is called out because skipping them is the v1 scope discipline.

| Feature | Why It Seems Like v1 | Why It's Actually Not | v1 Alternative |
|---------|---------------------|----------------------|----------------|
| **Combat system** | Monsters are placed on maps (via MAZExxxx.MOB); walking past them "should" trigger combat | Combat needs party, stats, turn engine, hit resolution, spells, AI, item effects — a multi-phase system | v1: parse `.MOB` files optionally (sprite sources for monster idle frames), render idle monster sprites on their tiles, but **no** encounter trigger. Monsters are decor. |
| **NPC / conversation system** | Towns are full of NPCs and the starting town (Vertigo) has shop / tavern interactions at specific tiles | Conversations need text-box UI, dialog scripting, game-state tracking | v1: ignore NPCs. Render them if they have sprite presence on the tile; stepping on their tile does nothing (or the player is blocked). |
| **Save/load** | "Can't play long without saving" | Designing our own serde save format is a deliberate deferred decision (PROJECT.md out-of-scope); original save-at-inns mechanic is explicitly preserved, and v1 has no long-term state to save | v1: no save/load. Session-only play. The game starts on the chosen map at a fixed tile/facing. |
| **Automap / fog-of-war minimap** | Every modern CRPG has it; Xeen's `CellFlag` even has a "tile seen" bit | PROJECT.md explicitly preserves no-automap as a design choice (Wizard Eye spell is the intended mechanic) | v1: NO automap UI. A **debug** top-down grid overlay (dev-only, toggle with a hidden key) is fine and valuable for verifying the map decoder. Do not make it user-facing. |
| **Multi-map seamless transitions** | MAZExxxx.DAT has N/E/S/W extension map IDs; walking off the north edge "should" load the next map | Each MAZE is already a full 16×16 slice; demonstrating a single map is the milestone | v1: at the 16×16 boundary, either block movement or wrap (trivial) or print a debug log "would load map N". Single-map is the scope. |
| **Multi-character party** | WoX is a party-based CRPG | Party = UI panels for 6 portraits, HP/SP, stats screens, inventory — all out of scope | v1: one invisible first-person camera. No party UI. No character sheet. No inventory. |
| **Music / ambient sound** | The `MUSIC/xeen02..xeen60.ogg` files are right there in the GOG install | Audio adds a subsystem, a streaming pipeline, and sound-event hooks | v1: silent. MUSIC/ directory is not touched. Sound integration is a deliberate phase-2+ add. |
| **Full XEEN.EXE binary analysis** | "To really understand the engine…" | PROJECT.md out-of-scope: formats are documented by the community; EXE RE adds weeks for marginal gain | v1: do not touch XEEN.EXE except to note its existence in install detection. |
| **Full ScummVM port / Java OpenXeen port** | Working reference code exists | PROJECT.md: GPL-3 contamination risk + loses idiomatic ECS Rust. Read, don't copy. | v1: study `map.h`, `interface_scene.h`, and the Xeen wiki. Write fresh Rust types; cite the wiki in code comments, not ScummVM source. |
| **Upscaled / smoothed / "modernized" art** | "Make it look nicer on 4K displays" | PROJECT.md: pixel-perfect VGA is non-negotiable at v1 | v1: integer scaling only, `FilterMode::Nearest`. No CRT shader, no xBRZ, no anything else. |
| **Input rebinding UI** | Modern expectation | PROJECT.md: QoL rebinding is v1-adjacent, not v1 proper | v1: hard-coded bindings (arrows + Ctrl+arrows, Esc to quit). Rebinding lands in a later phase. |
| **Mouse input for movement** | Original supported mouse | Adds a second input path; keyboard is the simpler MVP | v1: keyboard only. Mouse rebinding is phase 2+. |

---

## Feature Dependencies

The v1 pipeline is strictly linear. Nothing downstream works until the upstream decoder is solid.

```
WoX install detection
    └── requires ──> CC archive parser (uint16 count + encrypted TOC + XOR 0x35)
                       └── requires ──> Palette (.PAL) decoder
                       │                   └── required by ──> Sprite renderer
                       │                                         └── required by ──> Any on-screen pixels
                       └── requires ──> Filename→hash lookup (rotate-and-add)
                       │                   └── required by ──> Named asset fetch
                       └── requires ──> Sprite file decoder (RLE opcode/length)
                       │                   └── required by ──> GND/SKY/FWL/SWL/SRF decoders
                       │                                         └── required by ──> First-person renderer
                       └── requires ──> MAZExxxx.DAT decoder
                                          └── required by ──> Tile grid data model
                                                                └── required by ──> Passability check
                                                                │                     └── required by ──> Movement system
                                                                │                                           └── required by ──> Input system
                                                                └── required by ──> Renderer (chooses sprites per tile)

Debug top-down overlay ──enhances──> MAZExxxx.DAT decoder (verifies decode before renderer works)

Modding-ready asset loading abstraction ──enhances──> CC archive parser (wrap, don't replace)
```

### Dependency notes

- **CC parser is THE gate.** Nothing is on screen until the CC parser is correct. Worst thing to get wrong: mis-handling the `rotate and add` cipher on the TOC will make all offsets wrong and produce unreadable file data, looking like "everything is broken." Write round-trip tests against `woxar`'s extracted output early.
- **Palette before sprites, always.** A sprite without its palette is a garbage image; debugging looks identical to a sprite-format bug. Load a known palette (e.g., default VGA) first and validate against a known sprite.
- **MAZE decoder can ship before renderer.** The debug top-down overlay only needs the MAZE decoder + wall/surface types. Shipping that first (before environment-set sprites are understood) de-risks the map-format work independently.
- **Renderer needs decoder, decoder does not need renderer.** Implementing the decoder first with a debug visualizer lets you verify each map's data before committing to the much-harder sprite-compositing work.
- **Movement depends on map decoder, not renderer.** You can have working movement + collision against a debug top-down view long before the first-person view is pretty. That's a useful development order.

---

## MVP Definition

### Launch With (v1.0)

Minimum viable "walk around one map" — what validates the full data pipeline.

- [ ] **Install detection** (GOG layout, `WoX/` dir with `XEEN.CC`, `DARK.CC`)
- [ ] **CC archive parser** (uint16 count, XOR 0x35 decrypt, TOC parse, file extract by hash)
- [ ] **Filename→hash utility** (rotate-and-add) + known-names dictionary
- [ ] **Palette decoder** (6-bit RGB × 256)
- [ ] **Sprite file decoder** (opcode-length RLE, frame table, transparent pixels)
- [ ] **MAZExxxx.DAT decoder** (WallData, CellFlag, wallTypes, surfaceTypes, maze flags incl. IS_OUTDOOR, N/E/S/W extensions)
- [ ] **One environment set loaded** (GND, SKY, FWL, SWL, SRF for the chosen map)
- [ ] **First-person renderer** (outdoor draw list — ~132 slots; indoor can defer if starting map is outdoor)
- [ ] **Tile-grid movement + facing + passability** (uses MAZE wall nibbles + surface type)
- [ ] **Keyboard input** (arrows = forward + turn, Ctrl+arrow = strafe, Esc = quit)
- [ ] **320×200 framebuffer, integer scaled**
- [ ] **Linux desktop native binary**
- [ ] **Debug top-down overlay** (toggle key; renders tile grid as colored squares — decor only, not user UI)
- [ ] **Asset-source abstraction seam** (trait around CC loading; no actual mod loader, just the shape)

### Recommended Starting Map: **Clouds of Xeen outdoor area containing Vertigo (grid cell B3 of the outside-world map)**

Rationale:

1. **Outdoor maps use the 132-slot draw list, not the 170-slot indoor one.** Fewer sprites to wire up, and the outdoor world has conceptually simpler walls (no interior geometry, no ceilings). This is the shorter path to "first pixel on screen."
2. **Vertigo's outdoor tile is the game's canonical starting position.** The pre-rolled party begins here, so it is maximally documented by walkthroughs, LP playthroughs (see Sources: LP Archive "Bonus Update 1.5: Vertigo", and the vgmaps in-game maps), and community wikis.
3. **A single 16×16 outdoor MAZE file is self-contained.** Each outside-world grid cell (A1–F6) is one MAZE file; v1 only needs one. No stitching required. (By contrast, the town of Vertigo itself is 32×32 = 4 stitched MAZEs, and each is indoor — worse scope for v1's "one map" constraint.)
4. **Outdoor rendering has the SKY + GND backdrop + SRF surface features** — a richer "hello world" than a blank dungeon corridor, but still simpler than a town interior.
5. **Next-phase glide path.** Once outdoor-B3 renders, moving to another outdoor cell is trivial (same draw list, different sprites). Moving to the indoor Vertigo town adds the 170-slot indoor draw list as a discrete next increment — a natural phase-2 step.

**Specific file targets in XEEN.CC** (exact filenames to be confirmed once CC extraction is working; names follow the wiki's `MAZE00xx.DAT` / `MAZE00xx.MOB` convention for map IDs 1–99 and `MAZEX1xx.DAT` for IDs 100+):

- `MAZE00xx.DAT` — the chosen outdoor cell (the specific ID xx comes from inspecting extracted filenames; the outdoor grid covering Vertigo is one of IDs 1–36 for Clouds). **LOW confidence on the exact numeric ID.** Confirm by extracting the archive and matching to vgmaps images.
- `MAZE00xx.MOB` — monster/object placements for the same cell (v1: read but don't spawn combat; optional for first milestone, useful for placing decorative sprites)
- Environment set files the chosen cell's wallType/surfaceType indices resolve to: one `xxxx.GND`, one `xxxx.SKY`, one `xxxx.SRF`, one `xxxx.FWL`, one `xxxx.SWL` (exact stems depend on the map's data; typical Clouds outdoor uses `OUTDOORS.TIL`, `WATER.OUT` per ScummVM's `map.cpp`)
- `MM4.PAL` or equivalent palette file
- Minimum ancillary: the wall sprite files at all 4 distance tiers for the chosen environment

### Add After Validation (v1.1 / next milestone)

Features to add once the v1 pipeline has been end-to-end validated on one map.

- [ ] **Second map** — proves the map-loading path is parameterized, not hard-coded
- [ ] **Indoor rendering (170-slot draw list)** — unlocks Vertigo town interior
- [ ] **Map-to-map transitions** — walk off the edge → load extension map N/E/S/W
- [ ] **Monster idle sprites** (rendering only, no combat) — `.MOB` file read + monster frame sprites (`.MON`)
- [ ] **Object sprites on tiles** (OBJ file, wall-item rendering) — chests, banners, lever sprites as decor
- [ ] **Real minimap UI** (promoted from debug overlay, gated behind Cartography flag)
- [ ] **Keyboard remapping** — the QoL seam PROJECT.md names as v1-adjacent
- [ ] **Text/dialog decoder** (Text File Format on the wiki) — enables showing sign/pedestal/event text

### Future Consideration (v2+)

- [ ] Combat engine, party system, character sheets, inventory
- [ ] NPC conversations, shops, quests, quest log
- [ ] Save/load (serde-native format, save-at-inns preserved)
- [ ] Full Clouds + Darkside + combined-endgame content
- [ ] Music + sound effects + VOC decoder
- [ ] Mouse input + mouse-driven UI
- [ ] Modding layer (data + embedded scripting — Rhai vs Lua TBD)
- [ ] Additional platform builds (Windows, macOS, WASM)

---

## Feature Prioritization Matrix (v1 scope only)

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| CC archive parser | HIGH (unlocks everything) | MEDIUM | **P1** |
| MAZExxxx.DAT decoder | HIGH | MEDIUM | **P1** |
| Palette + sprite decoder | HIGH | MEDIUM | **P1** |
| Debug top-down overlay | MEDIUM (dev tool, ships as minor feature) | LOW | **P1** (cheap + de-risks) |
| Tile-grid movement + passability | HIGH | LOW | **P1** |
| First-person outdoor renderer | HIGH | HIGH | **P1** |
| Keyboard input (arrows + Ctrl strafe) | HIGH | LOW | **P1** |
| 320×200 integer-scaled framebuffer | HIGH | LOW | **P1** |
| Install detection (GOG) | MEDIUM | LOW | **P1** |
| Asset-source abstraction seam | LOW for v1 / HIGH for phase 2 | LOW | **P1** (architectural; free if done at start) |
| Filename-hash dictionary | MEDIUM (dev convenience) | LOW | **P2** (can hard-code the handful of names v1 needs) |
| `.MOB` file read (no spawn) | LOW for v1 | LOW | **P2** (nice-to-have decor) |
| Indoor renderer (170-slot) | — (out of v1) | HIGH | **P3** |
| Map-to-map transitions | — (out of v1) | MEDIUM | **P3** |

**Priority key:** P1 = ship v1 without it and v1 doesn't exist. P2 = ship v1 without it, but there's meaningful lost value. P3 = explicitly v2+.

---

## Reference-Project Feature Coverage Analysis

| Feature | ScummVM `engines/mm/xeen` | OpenXeen (Java) | XeenTools (C) | Land of Neex v1 |
|---------|---------------------------|-----------------|----------------|-----------------|
| CC archive parse | Yes (production) | Yes (core done) | Yes | Yes (P1) |
| MAZE.DAT decode | Yes (production) | Partial (readme: "some map info") | Yes | Yes (P1) |
| Sprite decoder | Yes | Yes (core) | Yes | Yes (P1) |
| Palette | Yes | Yes | Yes | Yes (P1) |
| First-person renderer | Yes (outdoor + indoor, all combat-aware) | Partial ("most of the outdoor environment") | N/A (library only) | Yes, outdoor only (P1) |
| Top-down minimap | Yes | ? | N/A | Debug overlay only (P1) |
| Movement | Yes | Partial | N/A | Yes (P1) |
| Combat | Yes | In progress | N/A | NO (anti-feature for v1) |
| NPCs / dialog | Yes | ? | N/A | NO |
| Party / inventory | Yes | ? | N/A | NO |
| Save/load | Yes (compatible with original format) | ? | Partial (.PTY/.CHR) | NO |
| Music / SFX | Yes | ? | N/A | NO |

**Takeaway:** Land of Neex v1 is scoped to roughly the same surface area that OpenXeen reached before it stalled — the outdoor world + navigation — but targets it intentionally as the first milestone rather than as an interim state. ScummVM is the reference for *how* each format works, not a scope comparison.

---

## Risks and What v1 Must Get Right to Not Paint Itself Into a Corner

Named up front because PROJECT.md's constraints explicitly warn against architecture choices that close off phase 2+.

1. **Asset loading abstraction, not a bare CC reader.** Define a `trait AssetSource { fn load(&self, name: &str) -> Option<Bytes>; }` (or Bevy-equivalent) from day one. `CcArchiveSource` is one implementation; a future `LayeredAssetSource` (mod overlays, user-supplied overrides, remapped hashes) is a natural extension. The CC parser should be usable outside Bevy for RE tooling.

2. **Coordinate system and facing convention — pick once, document forever.** MAZExxxx.DAT has origin at (0,0) in the **lower-left**, Bevy's world space is typically Y-up, screen space is Y-down. Choose a canonical "game-world" coordinate (recommend: X-east, Y-north, origin bottom-left, matching MAZE native order, flip only at render time). Store facing as `enum Facing { North, East, South, West }`, not as a vector or angle — this matches the original's discrete 4-direction turning. Document in a module header comment.

3. **Separate the tile data model from the sprite render data.** The MAZE decoder emits `struct Maze { ... }` (pure data, no Bevy types). The renderer consumes that + environment-set sprites and emits draw calls. This makes the data layer reusable for a future save format, level editor, or modding tooling without touching the renderer.

4. **Keep the 320×200 viewport as a render target, overlay UI at native res.** Render the pixel-art viewport to a texture, display that texture integer-scaled in the window; UI (eventually: party panels, quest log, text boxes) renders in a separate pass at window resolution. This is free to set up correctly at v1 and expensive to retrofit.

5. **Don't bake the outdoor renderer's 132-slot list into the input system or movement code.** The draw list is a renderer implementation detail. Movement, collision, and input have no business knowing about it. If movement code ever imports anything from the renderer module, it's a red flag.

6. **Hash lookup must tolerate unknown names.** v1's dictionary will be incomplete. When a name doesn't resolve, don't panic — return None and let calling code try alternates (e.g., for localized text, try language suffixes). Modding will inject new names.

7. **Encryption must be abstracted, not inlined.** XOR 0x35 + rotate-and-add is a two-stage cipher. Implement as a `Cipher` trait with two implementations (`XorByte(u8)` and `RotateAdd`). Future formats may use variants.

---

## Sources

### Primary (format specifications — HIGH confidence)
- [CC File Format — Xeen Wiki (Fandom)](https://xeen.fandom.com/wiki/CC_File_Format) — authoritative CC header layout, XOR 0x35, rotate-and-add filename hash, file-count uint16, encryption applied to TOC + file data sections
- [MAZExxxx.DAT File Format — Xeen Wiki](https://xeen.fandom.com/wiki/MAZExxxx.DAT_File_Format) — 16×16 tile grid, 4-nibble wall data per tile, wallTypes/surfaceTypes indirection, N/E/S/W extension-map IDs, origin at lower-left
- [MAZExxxx.MOB File Format — Xeen Wiki](https://xeen.fandom.com/wiki/MAZExxxx.MOB_File_Format) — monster/object placement file (v1: read-optional)
- [Sprite File Format — Xeen Wiki](https://xeen.fandom.com/wiki/Sprite_File_Format) — opcode-length RLE-ish compression, 3-bit opcode / 5-bit length, 320×200 and 216×132 frame sizes
- [Palette File Format — Xeen Wiki](https://xeen.fandom.com/wiki/Palette_File_Format) — 6-bit-per-channel RGB, 256 entries
- [VGA File Format — Xeen Wiki](https://xeen.fandom.com/wiki/VGA_File_Format) — sprite-based animation container, frame size specifics
- [Environment Set — Xeen Wiki](https://xeen.fandom.com/wiki/Environment_Set) — GND / SKY / FWL / SWL / SRF relationship; depth-tiered wall sprites for 3D view
- [SRF File Format — Xeen Wiki](https://xeen.fandom.com/wiki/SRF_File_Format) — outdoor surface features, 25 frames per sprite

### Reference implementations (MEDIUM-HIGH confidence — study, do not port)
- [ScummVM `engines/mm/xeen/map.cpp`](https://github.com/scummvm/scummvm/blob/master/engines/mm/xeen/map.cpp) — MAZE parsing, indoor/outdoor branching, sprite loading pipeline
- [ScummVM `engines/mm/xeen/map.h`](https://github.com/scummvm/scummvm/blob/master/engines/mm/xeen/map.h) — MazeData, MazeCell, SurroundingMazes, MonsterObjectData structure
- [ScummVM `engines/mm/xeen/interface_scene.h`](https://github.com/scummvm/scummvm/blob/master/engines/mm/xeen/interface_scene.h) — `OutdoorDrawList` (132 entries), `IndoorDrawList` (170 entries), confirms sprite-stack (not raycaster) rendering
- [ScummVM Xeen engine API docs (Doxygen)](https://doxygen.scummvm.org/d5/d0b/class_xeen_1_1_xeen_engine.html) — top-level subsystem list
- [XeenTools (C) — HiPhish](https://github.com/HiPhish/XeenTools) — covered file formats: CC, MAZE.DAT/MOB, sprite, palette, FAC, FNT, OBJ, etc.
- [OpenXeen (Java) — busyDuckman](https://github.com/busyDuckman/OpenXeen) — prior RE effort; outdoor environment prioritized; codebase ratio ~1/3 CC parsing, 1/6 rendering, 1/6 mechanics
- [OpenXeen project page — busyducks.com](http://busyducks.com/openxeen/) — author's architecture notes
- [woxar (Rust CC tool) — FrostyHitoshura](https://github.com/FrostyHitoshura/woxar) — confirms rotate-and-add cipher, 16-bit filename hash, 24-bit offsets, 64KB per-file cap

### Gameplay + map content (MEDIUM confidence — community docs)
- [Might and Magic IV: Clouds of Xeen — Guide and Walkthrough (ASchultz, GameFAQs)](https://gamefaqs.gamespot.com/pc/564552-might-and-magic-iv-clouds-of-xeen/faqs/44157) — overall game structure, Vertigo as starting town
- [Might and Magic IV: Clouds of Xeen Outside World Map (GameFAQs)](https://gamefaqs.gamespot.com/pc/564552-might-and-magic-iv-clouds-of-xeen/map/2984-outside-world-map) — outdoor grid (A1–F6), 24 outdoor cells
- [Clouds of Xeen PC Maps (vgmaps.de)](https://vgmaps.de/maps/pc/might-and-magic-clouds-of-xeen.php) — visual map inventory, including Vertigo in-game and guide overlays
- [Might & Magic: World of Xeen Part #3 — Vertigo (LP Archive)](https://lparchive.org/Might-Magic-World-of-Xeen/Update%2003/) — canonical starting-party + Vertigo coverage
- [MM4 Map Details — DungeonCrawl-Classics](https://dungeoncrawl-classics.com/might-and-magic/mm4/mm4-map-details/) — per-map sizes (Vertigo 32×32, Destroy Xeen 16×16)
- [Vertigo — Might and Magic Wiki](https://mightandmagic.fandom.com/wiki/Vertigo) — starting town lore
- [GOG forum: World of Xeen customize keyboard](https://www.gog.com/forum/might_and_magic_series/world_of_xeen_customize_keyboard) — confirms arrow-key movement, Ctrl+arrow strafe in the original
- [ScummVM :: Compatibility — World of Xeen](https://www.scummvm.org/compatibility/DEV/mm:worldofxeen/) — confirms Xeen support status

### Supplementary (context only)
- [Might and Magic: World of Xeen — PCGamingWiki](https://www.pcgamingwiki.com/wiki/Might_and_Magic:_World_of_Xeen) — first-person RPG classification
- [Engine:Xeen — PCGamingWiki](https://www.pcgamingwiki.com/wiki/Engine:Xeen) — engine entry
- [World of Xeen — RPGWatch](https://rpgwatch.com/forum/threads/world-of-xeen-supported-by-scummvm.39665/) — ScummVM support context
- [Ray casting — Wikipedia](https://en.wikipedia.org/wiki/Ray_casting) — ruled OUT as Xeen's technique
- [lodev.org raycasting tutorial](https://lodev.org/cgtutor/raycasting.html) — what Xeen is NOT doing; referenced to distinguish

### Local evidence (HIGH confidence — directly inspected)
- `/var/home/scott/Projects/land_of_neex/WoX/XEEN.CC` — hex-inspected; first 2 bytes `d7 03` (LE) = 983 files, matches wiki-documented unencrypted uint16 count
- `/var/home/scott/Projects/land_of_neex/WoX/DARK.CC` — present (11.2 MB)
- `/var/home/scott/Projects/land_of_neex/WoX/INTRO.CC` — present (8.6 MB)
- GOG layout confirmed: `goggame-1207661233.info`, `GAME1.GOG`, `GAME2.GOG` present
- `MUSIC/xeen02.ogg`..`xeen60.ogg` — already extracted as OGG by GOG (not used in v1 per anti-feature list)

### Uncertainty / LOW confidence flags
- **Exact numeric MAZE ID for the outdoor area containing Vertigo** — confirmed to be in Clouds of Xeen's outdoor grid; specific index must be determined by extracting `XEEN.CC` and correlating filenames to vgmaps images. Working assumption: somewhere in the IDs corresponding to the 24-cell outdoor grid (A1–F6), likely in the B3 region.
- **Exact byte offsets for each field in MAZExxxx.DAT** — the wiki documents field presence and sizes but the authoritative byte-by-byte offset table will come from reading the wiki page in full (WebFetch blocked by Fandom) or from ScummVM's `map.cpp` parsing code. Flag as a REQ for phase-5 deep-dive in the roadmap.
- **Filename hash function exact details** — "rotate and add" is documented but the wiki page hosts the assembly listing; confirm against woxar's Rust implementation before writing Land of Neex's version.
- **Indoor vs outdoor draw-list ordering** — the slot-name pattern (`_swl_0F1R`, `_fwl_4F4R`) is clear, but the full ordered list of ~132 outdoor entries is in ScummVM's `interface_scene.cpp` source — needs direct code inspection during implementation.

---

*Feature research for: Land of Neex v1.0 "Walk Around One Map"*
*Researched: 2026-04-16*
