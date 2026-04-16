# Pitfalls Research — Land of Neex v1.0

**Domain:** Clean-room reimplementation of a DOS-era CRPG (Might and Magic 4/5 — World of Xeen) in Rust + Bevy
**Researched:** 2026-04-16
**Confidence:** HIGH on format and GPL contamination pitfalls (multiple authoritative sources). MEDIUM on Bevy-specific traps (Bevy pre-1.0, current ecosystem state). MEDIUM on VGA/aspect-ratio math (well-established on VOGONS/Wikipedia). LOW on "known bad files in GOG vs CD" specifics — search surfaced that differences exist, but version-specific file hashes were not recovered.

This research focuses on mistakes that are expensive to undo once committed — especially ones that are invisible at v1.0 "walk around one map" but become load-bearing by v1.1+ (combat, modding, other maps). Each pitfall is phase-tagged against the v1.0 scope so the roadmapper can wire mitigations into the appropriate phase.

The v1.0 phases referenced below (inferred from PROJECT.md's "Active" requirements — roadmapper may renumber):

- **Phase 0** — Project bootstrap, Bevy pinning, repo hygiene, legal firewall setup
- **Phase 1** — WoX install detection + CC archive loading (asset pipeline)
- **Phase 2** — Single-map binary decoding (MAZExxxx.DAT + supporting files)
- **Phase 3** — Pixel-perfect 320×200 VGA renderer
- **Phase 4** — Tile-based keyboard movement + game state
- **Phase 5** — Modding-seam review / architecture audit before milestone close

## Critical Pitfalls

### Pitfall 1: GPL-3 Contamination by Reading ScummVM's xeen Engine Source Too Closely

**What goes wrong:**
ScummVM's xeen engine is GPL-3. Treating it as "just reference material" while reading line-by-line in service of writing equivalent Rust — even without copy-paste — creates a legal and reputational hazard. "I studied the source and then rewrote it in Rust" is textbook derivative work in a court's eyes; the defensive posture requires a more deliberate separation than that. A later contributor joining the project may also inadvertently cross the line without a written policy.

**Why it happens:**
ScummVM is the most accurate and mature reference for WoX behavior. It is tempting to ctrl-F in its repo whenever a format question comes up. The tradition in hobbyist reimplementation is loose — many projects claim "clean-room" while effectively translating. The standard of care becomes load-bearing only if a rightsholder (Ubisoft holds the M&M IP, NWC data files are copyrighted) ever notices, but by then the project cannot unwind.

**How to avoid:**
- Adopt a written two-tier policy committed to the repo at Phase 0:
  - **Spec tier (safe to read & cite):** xeen.fandom.com wiki, OpenXeen Java source (permissive license — verify), community RE writeups, observable game behavior in DOSBox, the XEEN files themselves via a hex editor.
  - **Tainted tier (do not read while implementing):** any ScummVM `.cpp`/`.h` under `engines/mm/xeen/`. If you must check "is our behavior consistent with ScummVM?", do so only after writing a fresh implementation from spec, and document the comparison as a behavioral validation check (not a code review).
- If a contributor has already read ScummVM's xeen source, that's fine — but the project policy should require writing from the spec tier and documenting which spec sources were consulted per module.
- Every Rust source file that decodes a WoX format should carry a header citing the spec sources (wiki URL, OpenXeen file path) it was written from.
- Keep a `PROVENANCE.md` that logs: "feature X was derived from spec Y on date Z; tainted-tier sources were not consulted." This is the counsel-ready paper trail.
- OpenXeen is Java — be skeptical of its license too. Check its LICENSE file at Phase 0 and classify it (BSD/MIT is spec-tier, GPL is tainted-tier).

**Warning signs:**
- PR descriptions that say "ported from ScummVM" or "translated from xeen.cpp."
- Code reviews where reviewers reference ScummVM line numbers.
- Comments in the Rust code like `// matches scummvm behavior`.
- A contributor who cannot name a non-ScummVM spec source for the format they just implemented.

**Phase to address:** **Phase 0** — before a single line of format-decoding code is written. The provenance policy and taint boundary must be established first or the whole project is retroactively contaminated.

---

### Pitfall 2: Hardcoding Uppercase Filenames Against Linux's Case-Sensitive Filesystem

**What goes wrong:**
WoX ships `XEEN.CC`, `DARK.CC`, `INTRO.CC` as uppercase on DOS/Windows. GOG and CD installs preserve this casing. On Linux, a naive `File::open("XEEN.CC")` succeeds on the developer's machine (because they manually placed the file) but fails for users whose install path has mixed case, or whose install extracted under wine/lutris with unexpected casing. Worse, internal references inside the CC (filenames embedded as 16-bit hash IDs) and cross-file references (e.g., map `NNNN.DAT` pointing at `.TIL` tilesets) are also case-inconsistent in the wild. ScummVM learned this painfully; OpenMW debated and eventually shipped a case-insensitive shim for Morrowind.

**Why it happens:**
The developer tests on their own install (probably the GOG install in `WoX/` which is consistently uppercase), sees it works, and ships. Bugs surface only when other users report failures — and they surface as "install detection doesn't work" rather than "case sensitivity issue," making them expensive to diagnose.

**How to avoid:**
- Build a thin `VfsLayer` (virtual filesystem) abstraction in **Phase 1** that is the *only* way the engine touches the WoX install directory.
- At install-detection time, scan the directory once, build a case-insensitive index (`lowercase_name -> actual_case_path`), and route every lookup through it. This mirrors ScummVM's "case-insensitive fopen" and OpenMW's resource resolver.
- For the CC file itself, filename lookup is by 16-bit hash of the *lowercased* filename (per the xeen.fandom wiki spec on the CC TOC) — ensure the hash function lowercases consistently before hashing, or internal references will miss.
- Do not rely on Bevy's `AssetServer` for WoX install discovery — Bevy's asset system has its own case-sensitivity quirks (issue #17064: extensions sometimes handled case-insensitively, filenames case-sensitively), and forcing WoX data through Bevy's asset path conventions will fight the VFS layer.

**Warning signs:**
- Any `File::open`, `fs::read`, or `Path::join` with a hardcoded string literal filename outside the VFS layer.
- Integration tests that only run against the developer's specific install (not against a synthetic lowercase or mixed-case install tree).
- Error messages like "file not found: XEEN.CC" where the user's file is `xeen.cc`.

**Phase to address:** **Phase 1** — the VFS layer is part of install detection. Adding it after Phase 3 means rewriting every call site.

---

### Pitfall 3: CC Archive TOC Decryption + Hash Lookup Implemented Naively

**What goes wrong:**
The CC file format (per xeen.fandom.com/wiki/CC_File_Format) has these subtle requirements that all three must be handled correctly or the archive looks corrupt:
1. The **TOC (table of contents)** is XOR-encrypted with a rolling key (not a fixed-byte XOR — the XOR key changes per byte based on position).
2. The **data payload** of each file in game-data CCs (XEEN.CC, DARK.CC, SWRD.CC) is XOR-encrypted with `0x35` byte-wise. INTRO.CC and save-game CCs have different encryption rules.
3. Filename lookup is by a **16-bit hash** of the filename (not a string match in the TOC). Get the hash algorithm wrong and every lookup silently fails.

On top of that: the CC format has no checksum. A corrupted or truncated CC yields "file not found by hash" or decoded garbage — not a clean parse error. The developer can easily conclude "the format spec is wrong" when it's their hash function.

**Why it happens:**
First-time implementers often unify all three games' CCs under one code path ("it's all the same format"), miss that INTRO.CC has different encryption rules, and conflate the TOC rolling XOR with the payload `0x35` XOR. The 16-bit hash algorithm is small enough that a plausible-looking implementation will match *some* entries and miss others, producing intermittent bugs.

**How to avoid:**
- In **Phase 1**, write golden-file tests first: pick ~5 known files from the developer's own XEEN.CC (e.g., a palette file, a small `.TIL`, the copy-protection file), document their expected 16-bit hash and decrypted first-16-bytes, and assert the decoder reproduces them. This is the conformance-test approach from binary RE literature (see SMPTE VC-2 methodology) adapted for a single-archive case.
- Separate three concerns in code: `CcTocDecryptor`, `CcPayloadDecryptor`, `CcFilenameHasher`. Unit-test each independently against known-good vectors.
- Per-archive metadata (XEEN vs DARK vs INTRO vs SWRD vs save): keep a small table of "encryption rules per archive" rather than branching on filename.
- Emit explicit errors for: TOC entry count implausibly large, filename hash collision in the same archive, decrypted data that doesn't match the magic bytes of its declared subformat.

**Warning signs:**
- "Most files work but X doesn't" — almost always a hash-function-edge-case.
- Unit tests that pass against synthetic data but fail against the real XEEN.CC.
- Decoded files where the first few bytes are right but later bytes are garbage — likely rolling-XOR drift in the TOC.

**Phase to address:** **Phase 1** — the CC decoder is the foundation of every later phase.

---

### Pitfall 4: MAZE Format Variant Confusion Between Clouds, Darkside, and Swords

**What goes wrong:**
`MAZExxxx.DAT` is 16×16 tiles of wall/floor data, but the *surrounding* metadata differs across Clouds of Xeen, Darkside of Xeen, and Swords of Xeen:
- The auxiliary files `MAZE.CHR` and `MAZE.PTY` live at different byte offsets per game (`MAZE.CHR`: 0x96A Clouds, 0xDE2 Darkside, 0x962 Swords; `MAZE.PTY`: 0x3305 / 0x377D / 0x32FD).
- `MAZE.PTY` itself is a different length (812 bytes in Clouds, 1528 bytes in Darkside).
- `MAZExxxx.MOB` (monsters), `MAZExxxx.HED` (header), `MAZExxxx.TXT` (text events), and `MAZExxxx.EVT` (events) surround the `.DAT`, and an implementation that loads only `.DAT` is an incomplete map — the map *is* the bundle.
- When Clouds and Darkside are merged into World of Xeen, save files use the Darkside format and embed Clouds data in it. If the v1 implementation assumes "my map is from Clouds of Xeen" based on a filename prefix, it's reading the wrong offsets.
- Indirect wall lookup: `.DAT` stores wall data as 4-bit nibbles that index into a 16-byte per-map lookup table, which then indirects into the loaded `.TIL` tileset. Three layers of indirection — missing one produces visually-plausible-but-wrong walls (e.g., rendering doors as water, a known artifact in Swords of Xeen because "map graphic values for castle pathways and town water were the same").

Also: the (0,0) origin is **lower-left**, not upper-left, so the map must be Y-flipped for rendering. An off-by-one or missing flip produces a mirrored map that looks structurally fine at first glance.

**Why it happens:**
A developer picks "one easy map" to decode (per PROJECT.md's v1 scope), doesn't realize the surrounding files are part of the format, and produces a walkable-but-empty map that looks done. Variant differences aren't surfaced because the v1 map is from only one game.

**How to avoid:**
- In **Phase 2**, explicitly scope the map loader to `Map = { header, dat, mob, hed, txt, evt, til, pty, chr }`. Even if v1 only *uses* `.dat` + `.til` for rendering, the types and loader should acknowledge the whole bundle so later phases don't refactor.
- Tag every `Map` with a `GameVariant` enum (`Clouds | Darkside | Swords | WorldMerged`). Every offset-sensitive access goes through the variant. A single-variant v1 must still parametrize this, not hardcode.
- Write the Y-flip into the loader, not the renderer. "Origin in lower-left" is a format fact, not a rendering fact.
- For the wall indirect-lookup: preserve all three layers in the data model (`RawWallNibble`, `WallTypeByte`, `ResolvedTile`) instead of collapsing them during load. This preserves modding seams (Pitfall 10) and makes debugging tractable.
- Validation: assert that the parsed map references match at least one known `.TIL` in the loaded archive. An orphaned tile reference is almost always an off-by-one in wall parsing.

**Warning signs:**
- Code that indexes into `.DAT` with `[y * 16 + x]` without a Y-flip.
- A `Map` struct that stores wall data as `u8` — collapsing the nibble / indirect / resolved levels.
- "Works on map 0001 but not map 0012" — often a sign that the format spec has a conditional branch (e.g., indoor vs outdoor environment set) the decoder missed.

**Phase to address:** **Phase 2** — but the variant-enum design must land in Phase 1's type design, not retroactively.

---

### Pitfall 5: Pixel-Perfect 320×200 Broken by Missing the 1.2 PAR Correction

**What goes wrong:**
VGA mode 13h is 320×200 pixels stored, but on an original CRT it was displayed at 4:3. The pixel aspect ratio is **1:1.2** (pixels taller than wide by 20%). A naive integer-scaled 320×200 → 1280×800 renderer produces a display with 16:10 aspect ratio, which makes every circle into an egg, every human sprite into a stretched-tall figure, and every map tile subtly squashed. This is the single most common mistake in DOS-era reimplementations, and it's invisible to developers who haven't seen the original on a CRT.

The math:
- **Logical pixels:** 320 × 200 (what's in memory, what `.TIL` files encode)
- **Displayed aspect:** 4:3 (what a 1993 monitor showed)
- **Pixel aspect ratio:** (4/3) / (320/200) = 4/3 × 200/320 = **5/6**, i.e., each pixel is ⁶⁄₅ = **1.2× taller than wide** when displayed correctly
- **Correctly displayed resolution:** 320×240 effective (the missing 40 scan-line-equivalents are the "tall pixel" correction)
- **Best integer-scaled output on a modern monitor:** 1600×1200 — every pixel scaled to 5×6, preserving both PAR and integer-scaling. 1280×960 is the next-step-down integer-clean option.

On 1080p (1920×1080), there is **no clean integer-scale that preserves PAR**: 5× = 1600×1200 overshoots 1080 vertically; 4× = 1280×960 undershoots. The engine must decide: letterbox-with-integer-scale (sacrifice screen real estate) or allow PAR-correct non-integer scale (sacrifice pixel crispness). Most retro projects pick integer-with-letterbox for pixel perfection — this is the v1 default for Land of Neex per PROJECT.md.

On 1440p (2560×1440) and 1200p (1920×1200), 1600×1200 fits — which makes 1200p a first-class target and 1080p a tier-two target with explicit letterboxing.

**Why it happens:**
The image data in XEEN.CC is already "correct" at 320×200 because the original artists drew on the 1.2 PAR assumption. A developer who scales that image by a plain integer factor sees a result that *looks fine in isolation* but is secretly 20% squashed vertically. Without a side-by-side CRT comparison, the error is undetectable by eye.

Additionally, Bevy specific:
- `ImagePlugin::default_nearest()` is required at app-build time. Leaving the default (linear filtering) blurs pixel art immediately.
- Bevy's HDR + tonemapping defaults will also mangle indexed-palette art unless disabled or explicitly handled. HDR cameras apply tonemapping which shifts VGA palette colors.
- sRGB mismatch: if the palette colors are loaded as linear and rendered to an sRGB surface without conversion (or vice versa), the VGA palette will look subtly washed out or oversaturated.

**How to avoid:**
- In **Phase 3**, treat rendering as a two-step pipeline:
  1. Render 320×200 to an offscreen render target (pixel-exact, nearest-neighbor, no filtering).
  2. Blit that render target to the window with integer scaling + 1.2× vertical stretch (or, if strict integer mode, render to 320×240 offscreen by vertically stretching first then integer-scale).
- Document the aspect-correction mode as an explicit engine setting: `{ AuthenticCrt (5:6 PAR), SquarePixel (1:1 PAR, "retro"), Letterboxed1600x1200 }`. Let the default be `AuthenticCrt`.
- At Bevy setup:
  - `ImagePlugin::default_nearest()` in `App::new().add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))`.
  - Disable HDR on the camera (`Camera { hdr: false, ..default() }`). VGA art doesn't need HDR.
  - Disable tonemapping (`Tonemapping::None`).
  - Palette colors: decide explicitly whether to load as sRGB or linear and document it. The WoX palette is stored as 6-bit-per-channel VGA DAC values (0–63) — multiplying by 4 to get 0–255 is wrong; the correct scaling is `(v << 2) | (v >> 4)` for full 8-bit coverage.
- Test with a reference screenshot from DOSBox at known aspect-correction settings. Pixel-diff the Land of Neex output against it at 320×240 (post-aspect-correction) resolution.

**Warning signs:**
- The rendered screen has 16:10 aspect on a 16:9 monitor when fullscreen.
- Horizontal/vertical lines in the original appear as different widths in the output (stair-stepping on one axis but not the other).
- Characters look "tall and thin" compared to DOSBox reference.
- Sub-pixel jitter when moving the camera — almost always a non-integer scale factor.

**Phase to address:** **Phase 3** — with the `AspectCorrectionMode` enum landed early in the phase so tests can pin a specific mode.

---

### Pitfall 6: Bevy Version Churn Breaking the Project Between Sessions

**What goes wrong:**
Bevy ships a breaking-change release every ~3 months. 0.18 is current (as of early 2026), 0.19 is in development on main. Community plugins (`bevy_pixel_camera`, `bevy_mod_scripting`, `bevy_asset_loader`, `leafwing-input-manager`) lag the latest Bevy by weeks to months. A developer starting on Bevy main will find that 30% of the ecosystem doesn't compile against it; a developer who pins 0.18 and walks away for three months returns to find 0.19 released and tutorials already drifted.

For a multi-year passion project like Land of Neex, this is existential — the engine will churn 8+ major versions before v1.0 Full is shippable.

**Why it happens:**
Bevy's frequent-release philosophy is a feature for the engine (they want to iterate fast pre-1.0) but a tax on downstream projects. The `thisweekinbevy.com` newsletter exists precisely because keeping up is full-time.

**How to avoid:**
- In **Phase 0**, pin **Bevy 0.18** (the current stable as of April 2026) in `Cargo.toml` with a caret version (`bevy = "0.18"` — caret is default, pins to 0.18.x). Do **not** use `bevy = { git = "...", branch = "main" }`. Do not use `0.18.0` exactly (prevents patch updates).
- Keep a `BEVY_VERSION_NOTES.md` that records: what version is pinned, what plugins are pinned alongside it, what migration work is pending. Update on every bump.
- Audit ecosystem plugins at Phase 0:
  - `bevy_pixel_camera` — verify 0.18 compatibility before adopting; if not available, either stay on a version that has it or implement the pixel camera inline (it's ~200 lines).
  - `bevy_mod_scripting` — scripting is deferred past v1, but note its Bevy-version-compat requirements for future planning.
  - `bevy_asset_loader` — convenient but adds a dependency; evaluate whether the built-in `AssetServer` suffices for v1.
- Do not chase every Bevy release. Plan to upgrade once per milestone boundary, not mid-milestone. Migrating mid-phase introduces second-order bugs.
- Write integration tests that exercise the full asset → map → render → input pipeline. These are the canary for Bevy upgrade breakage.

**Warning signs:**
- A plugin needs a `git` dependency on someone's fork to compile against current Bevy.
- Documentation examples on bevy.org produce compile errors against the pinned version (documentation-lags-main is a known Bevy ecosystem issue).
- Cargo resolves two Bevy versions simultaneously in the dependency tree (diamond dependency — one of the plugins hasn't bumped).

**Phase to address:** **Phase 0** — pin at project bootstrap. Revisit at milestone boundaries only.

---

### Pitfall 7: ECS Anti-Patterns — Dumping World State into a Single Resource

**What goes wrong:**
New Bevy users often write their game state as one giant `Resource` (`GameState { current_map: Map, party: Party, inventory: ..., ... }`) because it maps to their mental model of "the game." This works for v1 "walk around one map" but:
- Every system that touches any part of game state contends for `ResMut<GameState>`, serializing otherwise-parallel systems.
- Change detection is coarse-grained — `ResMut<GameState>` marks the entire resource dirty whenever *anything* changes, defeating Bevy's change-tracking optimizations.
- Modding later cannot hook into specific state changes (e.g., "notify a script when the party's HP changes") without walking the whole resource or introducing a separate event bus.
- Serialization (save/load in future phases) becomes "serialize the whole GameState or nothing" — incremental save support becomes painful.

Conversely, putting *everything* into Components (e.g., a `Tile` component per tile entity in a 16×16 = 256 entities per map) creates a different anti-pattern: archetype bloat and query overhead for data that doesn't need ECS iteration.

Additionally: in Bevy, **events should not be stored as components**. This was a real Bevy PR (#17317) that explicitly removed the `Event: Component` bound because users were confused. Don't model one-shot messages as components.

**How to avoid:**
- Apply the ECS decomposition guideline: **"Does this data get queried-and-iterated?"** → Components. **"Is there exactly one of it, read often, written rarely?"** → Resource. **"Is it a one-shot message?"** → Event.
- For Land of Neex v1:
  - `CurrentMap` as a `Resource` (one of them; changes rarely — only when crossing borders).
  - `Party` position and facing as a **single entity with Components** (`Position(Tile)`, `Facing(Dir)`, etc.) — not a resource. Keeps the door open to multi-party or NPC-follower extensions.
  - Tile visual data lives *inside* the `CurrentMap` resource as a 16×16 grid — tiles are not entities (they don't need per-tile systems).
  - Map transitions, input events, score changes, etc. as `Event`s.
- In **Phase 4** (movement + game state), make the component/resource/event split an explicit design decision, documented with a rationale.
- Read the Bevy cheat book's "Resources" and "ECS Intro" pages at Phase 0; they address the most common misuses.

**Warning signs:**
- A single `ResMut<X>` appears in more than ~4 system signatures.
- Change detection (`ResMut` or `Changed<>`) doesn't fire when you expect it to (everything is always "changed").
- A desire to use `Arc<Mutex<...>>` to "share state between systems" — always a sign of resource misuse.

**Phase to address:** **Phase 4** — but decisions locked in Phase 2 (map data model) and Phase 1 (archive data model) constrain what Phase 4 can do. Review data-model shape at end of each phase.

---

### Pitfall 8: Coupling Map Data, Renderer, and Physics/Movement Into a Single Module

**What goes wrong:**
The shortest path from "decoded map" to "walkable map" is to write one module that owns the map, knows how to render it, and knows which tiles block movement. This works for v1 because there's only one map and one character. It breaks in v1.1–v1.3 when:
- Combat needs to ask "which tiles does this AoE spell cover?" without the renderer.
- A map editor (for modding) needs to mutate tiles without going through the rendering pipeline.
- Scripts need to query tile properties (hazards, triggers) without taking a dependency on the renderer.

**Why it happens:**
Separation feels like over-engineering at 1 map × 1 character × 0 scripts. The cost of merging is tiny; the cost of un-merging after other systems depend on the merged shape is high.

**How to avoid:**
- Enforce three layers from **Phase 2** onward:
  1. **`wox_format` crate/module** — pure decoder. No Bevy dependency. Takes bytes, returns typed map data structures. Testable without running Bevy.
  2. **`wox_logic` crate/module** — tile-level queries ("is this tile walkable?", "what events trigger here?"). Pure Rust, no Bevy. Consumes `wox_format` types.
  3. **`wox_render` (Bevy plugin)** — turns `wox_format` + `wox_logic` state into sprites and draw calls. Has Bevy dependency. Exposes Bevy Components/Resources only at its boundary.
- Phase 4's movement system queries `wox_logic` (for "can I walk here?"), not the renderer.
- The modding seam (Phase 5) is enabled precisely because `wox_format` and `wox_logic` are Bevy-free: scripts can bind to them without binding to Bevy's moving API surface.

**Warning signs:**
- `wox_format` ends up with a `use bevy::...` import.
- A renderer function is the only way to ask "is this tile solid?"
- Adding a new map behavior requires touching three files across render/logic/format.

**Phase to address:** **Phase 2** — crate/module split happens at map decoder creation. Hard to introduce retroactively.

---

### Pitfall 9: Testing the Decoder When the Spec Is "Whatever the Original Engine Does"

**What goes wrong:**
RE-based decoders have no formal specification. The wiki documents most of it, but edge cases ("what happens when a nibble indexes into a wall-type byte that's 0xFF?", "how does the original handle a map reference to a non-existent map?") are known only by running DOSBox and observing. A decoder that "looks right" can be subtly wrong in ways that only surface on rare maps or specific gameplay states. Unit tests against hand-written byte buffers catch coding errors but not spec errors.

**Why it happens:**
There is no oracle. ScummVM is the closest thing to one but is tainted-tier (Pitfall 1). The hard cases are the ones the wiki doesn't fully document.

**How to avoid:**
- **Three-tier test strategy** for decoders, established in **Phase 1** and maintained through Phase 2:
  1. **Unit tests** with hand-crafted byte buffers testing spec-documented behavior. Fast, deterministic.
  2. **Golden-file tests** against real files from the developer's WoX install. For each decoded file, record an expected parsed representation (JSON, RON, debug-printed hash). Regressions fail loudly. The files themselves are *not* committed to the repo (copyright); the hashes of expected-parse-outputs *are*.
  3. **Behavioral equivalence tests** against DOSBox as the oracle: run the original in DOSBox, screenshot at known positions, pixel-compare to Land of Neex output. Slow, manual, but the only defense against "my decoder is wrong in a way only visible on-screen."
- Accept that some spec edge cases will be discovered only in later milestones. Budget "spec-refinement" work in the v1.1+ roadmap.
- For the v1 single map, picking a map that is well-documented in the wiki and used in existing RE tools (XeenTools, OpenXeen, woxar) maximizes the chance that the decoder's output can be sanity-checked externally.
- Never ship a decoder that silently swallows "unknown values" — panic or surface a strong warning. Unknown values are almost always spec gaps, not user errors.

**Warning signs:**
- Decoder returns "looks sensible" output but no test proves it's correct.
- Adding a unit test requires reasoning forward from the spec — not backward from a known correct result.
- A bug is reported as "rendering looks slightly off" with no clear repro steps.

**Phase to address:** **Phase 1** (archive decoder: golden-file tests). Extend in **Phase 2** (map decoder) and **Phase 3** (renderer: DOSBox pixel-diff tests).

---

### Pitfall 10: Modding-Seam Anti-Patterns Baked Into v1

**What goes wrong:**
v1 doesn't ship modding, but several decisions made in v1 will foreclose modding later if they're wrong:
1. **Hardcoded asset paths** — `archive.get("PAL.000")` directly in game code. A mod can't redirect `PAL.000` to a mod-provided replacement without monkey-patching.
2. **Ad-hoc serialization** — using bincode/serde-cbor/custom format *ad libitum* across modules. Modders need one consistent format they can produce; save files, mod data, and network (future) all benefit from consistency.
3. **Exposing Bevy types to a future scripting layer** — binding `Entity`, `Commands`, `World` directly to Lua/Rhai means scripts break on every Bevy upgrade. The scripting API should be a stable facade over Bevy internals.
4. **Assuming a single data source** — code that assumes the only XEEN.CC is THE XEEN.CC prevents a mod from overlaying additional archives later. This is how OpenMW handles Morrowind mods: a load-order list of archives with override semantics.

**Why it happens:**
Each shortcut saves 15 minutes today. Fixing them in v1.2 costs 3 weeks each.

**How to avoid:**
- In **Phase 1**, build the CC-archive loader as a **layered resolver**: asset lookup goes through `Vec<ArchiveSource>` with override semantics, not a single `Archive`. v1 only has one source (the user's XEEN.CC), but the plumbing is there. Cost: one extra trait.
- In **Phase 2**, keep `wox_format` types `#[derive(Serialize, Deserialize)]`-ready using a single chosen serde format (RON is a good v1 choice for its readability and Bevy-community familiarity). Save format can use the same types.
- In **Phase 4** (game state), distinguish between "internal Bevy types" (Entity, Commands) and "logical game types" (PartyRef, TileRef, MapRef). Logical types are stable IDs, not Bevy handles. This is what the scripting layer will eventually bind to.
- Do **not** expose Bevy's `World` or any `bevy_*` type in any public trait or API that would plausibly be called from outside the engine.
- In **Phase 5** (architecture audit), walk the code with a checklist: "If a modder wanted to add a new map, replace a sprite, add a tile type, change a behavior — what code must they not touch?" Fix any violations before milestone close.

**Warning signs:**
- A string literal filename (`"XEEN.CC"`, `"0001.DAT"`) appears outside the VFS/archive layer.
- A function takes `World` or `Commands` and is named after game logic (`apply_damage`, `open_door`) — it should take logical types.
- Two modules serialize their data with different formats (bincode in one, JSON in another).

**Phase to address:** Structural decisions in **Phases 1, 2, 4**. Audit and enforcement in **Phase 5**.

---

### Pitfall 11: Building Against Bevy Main / Unreleased Versions

**What goes wrong:**
A contributor (or the developer themselves) points Cargo at Bevy's git main for "the latest features." The project compiles today, the ecosystem plugins don't compile at all, and next week a Bevy commit breaks the build in a way that requires reading Bevy PR discussions to understand.

**Why it happens:**
Bevy's main branch has nice-looking features that aren't in stable yet. The temptation is strong. Tutorials sometimes show main-based code.

**How to avoid:**
- Written policy in **Phase 0**: `Cargo.toml` may depend on Bevy only via crates.io, not via `git = "..."`. Reviewers block PRs that introduce git-based Bevy deps.
- If a pre-release Bevy feature is genuinely needed, document the rationale and pin an exact commit hash (not a branch). But default strongly against it.

**Warning signs:**
- `Cargo.lock` contains a Bevy revision hash instead of a version.
- Builds fail randomly on CI because Bevy main moved.

**Phase to address:** **Phase 0** — policy landed in `CONTRIBUTING.md` or equivalent.

---

### Pitfall 12: Shipping "Walk Around One Map" That Doesn't Actually Round-Trip the Data Pipeline

**What goes wrong:**
The milestone goal is "walk around one map." It's possible to ship something that *looks* like the milestone but cheats the pipeline:
- Hand-decoded map data committed as a static Rust struct (bypasses Phase 2).
- Sprites pre-extracted from XEEN.CC and shipped as PNG (bypasses Phase 1, and also bypasses copyright discipline).
- Movement that moves a character sprite but doesn't actually respect the tile data from Phase 2.

This fails the whole point of v1, which is to prove the end-to-end data pipeline works before adding CRPG systems. If the pipeline cheats, the next milestone discovers at Phase 1 that half of v1 needs redoing.

**Why it happens:**
Each cheat seems locally reasonable — "I'll stub this and come back." Then the stub ships because the milestone deadline (even self-imposed) approaches.

**How to avoid:**
- Define the milestone exit criterion sharply: **"Delete `XEEN.CC` from disk, app refuses to start. Replace `XEEN.CC` with a different user's copy, app loads and renders their copy of the same map, rendered from their bytes."** If that isn't true, v1 isn't done.
- No committed extracted WoX assets anywhere in the repo. Ever. Gitignore the `WoX/` directory (which is already present per `gitStatus`).
- CI (even a simple one) runs the archive → map → render pipeline against a minimal synthetic CC that a developer can construct without shipping copyrighted data.

**Warning signs:**
- A PR that adds a `.png` or `.ron` of map data to the repo.
- A module with "TODO: actually load from archive" that's been there more than a phase.
- Tests that pass without a real XEEN.CC being present.

**Phase to address:** **Phase 5** — exit gate. But the discipline has to be enforced continuously from Phase 1.

---

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Hardcode XEEN.CC path to the dev's install | Skips install detection work | Can't ship to any other user; rewrites Phase 1 later | **Never** — install detection *is* Phase 1 |
| Skip the VFS case-insensitive shim ("works on my machine") | Save ~1 day in Phase 1 | Silent bugs on every non-dev install; diagnosis is hard | Never |
| Merge the decoder + renderer in one file "for now" | Simpler Phase 2/3 transition | Combat/modding requires un-merging later; touches every line | Never — the separation costs ~2 hours |
| Use `bincode` for save format without thinking | Fast to wire up | Versioning pain when map data model evolves; not readable for debugging; no mod-authorship story | In Phase 4/5 only if explicitly documented as "will re-evaluate at v1.1" |
| Point Cargo at Bevy git main | Access to pre-release features | Ecosystem breakage; non-reproducible builds | Never in v1 |
| Skip the aspect-ratio correction ("looks fine") | 2 hours of render setup saved | v1's #1 value prop is broken and it's invisible | Never — authenticity is in PROJECT.md as non-negotiable |
| Put the whole game state in one Resource | Fastest Phase 4 scaffold | Refactor when adding NPCs/combat/save system | Only if explicitly flagged and budgeted for v1.1 refactor |
| Bind Lua/Rhai to Bevy's Entity/Commands directly | Fastest scripting POC | Scripts break on every Bevy upgrade; mod ecosystem fragments | Never — if scripting is added, design the facade first |
| Read ScummVM source "just to check one detail" | Resolves an ambiguity in 5 minutes | GPL contamination, undefendable provenance | Never — use DOSBox behavior observation or the wiki instead |
| Use upper-case filename literals ("XEEN.CC") outside the VFS | Reads naturally | Every Linux user with lowercase install fails to load | Never after Phase 1 |

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| WoX install discovery | Assume GOG install path is fixed | Detect via scanning, support both GOG and CD layouts, let user override via config |
| Bevy `AssetServer` | Route WoX files through it with Bevy's path conventions | Build a dedicated `WoxArchive` layer; use `AssetServer` only for engine-owned assets (fonts, icons for QoL overlays) |
| `bevy_pixel_camera` plugin | Adopt without checking 0.18 compat | Check crates.io for Bevy-0.18 compatible release; if none, inline the camera code |
| VGA palette loading | Multiply 6-bit DAC values by 4 to get 8-bit | Use `(v << 2) \| (v >> 4)` for correct full-range mapping |
| DOSBox as reference oracle | Take screenshots with arbitrary DOSBox aspect-correction settings | Document DOSBox settings explicitly (`aspect=true`, `output=surface`, `scaler=normal2x`) so reference shots are reproducible |
| `bevy_mod_scripting` (deferred past v1) | Assume API will be stable at v1.x timeframe | Treat it as a moving target; budget scripting work around whatever's stable at that milestone |

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Re-decoding the same CC file on every asset lookup | Lag on every map transition | Cache decoded TOC and decrypt payloads on-demand with a small LRU cache | At map transitions — ~10 assets/sec during traversal |
| Creating one entity per tile | Archetype bloat, slow queries | Tiles are data inside `CurrentMap` resource, not entities | 256 tiles × maps in memory × future combat effects |
| Nearest-neighbor filtering disabled by default | Blurry pixel art | Set `ImagePlugin::default_nearest()` at app build | Immediate on first render |
| HDR + tonemapping applied to VGA palette | Washed-out or oversaturated colors | `Camera { hdr: false }` + `Tonemapping::None` | Immediate on first render |
| Loading the entire XEEN.CC into memory at startup | Long startup time (~16MB+) | Lazy-decrypt payloads; keep only TOC in memory at startup | Barely — acceptable at v1 scale but set the lazy pattern now for future DARK.CC + WORLD |

## Security Mistakes

For this project (single-player, user-provided assets, no network), classical OWASP concerns are mostly moot. The relevant issues:

| Mistake | Risk | Prevention |
|---------|------|------------|
| Shipping extracted WoX assets in the repo | Copyright violation, DMCA takedown | Gitignore `WoX/`, never commit game data, CI check for `*.CC` / `MAZE*` / `*.TIL` file patterns |
| ScummVM source contamination | GPL-3 propagation claim; forced open-source or project shutdown | Pitfall 1's provenance policy |
| Mod scripting sandboxing (future, not v1) | Arbitrary code execution via mods | Deferred to scripting phase; flagged now so v1 doesn't paint into a corner (Lua's `os.execute`, Rhai's default permissiveness) |
| Logging the user's install path or save data to an external service | Accidental privacy leak | No telemetry in v1; if added later, document and make opt-in |

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Silent failure when XEEN.CC is missing or corrupt | User sees a black screen, doesn't know why | Explicit startup error: "WoX install not found at <path>. Configure via <steps>." |
| Aspect-ratio incorrect by default, no toggle | User who remembers the original notices it "looks wrong" but can't articulate why | Default to authentic CRT PAR; expose the mode as a config option for users who want square pixels |
| Integer scaling that leaves dead space without acknowledging it | User thinks the window is broken or undersized | Letterbox with a deliberate black border; document that the letterbox is intentional |
| Keyboard bindings that don't match DOS-era expectations | WoX veterans fumble for arrow keys vs HJKL vs WASD | Ship the original DOS bindings as default; allow rebinding (per PROJECT.md's QoL scope) |
| Case-sensitive install discovery that rejects valid installs | Users with slightly-differently-cased installs see "no install found" | VFS layer handles it silently (Pitfall 2) |

## "Looks Done But Isn't" Checklist

- [ ] **Archive loading:** Does it round-trip? Load a CC, extract a file, re-encrypt, verify bytes match original? *Often missing: round-trip test.*
- [ ] **Archive loading:** Does it work with both GOG and CD install layouts? *Often missing: only tested against GOG.*
- [ ] **Map decoding:** Does the Y-flip happen? *Often missing — map renders mirrored but no one notices until a unique landmark flags it.*
- [ ] **Map decoding:** Are the auxiliary files (MOB, HED, TXT, EVT, PTY) acknowledged in the type model, even if v1 doesn't use them? *Often missing — only `.DAT` is loaded, forcing a schema redesign in v1.1.*
- [ ] **Renderer:** Does the output match a DOSBox reference screenshot with both aspect-correction-on and aspect-correction-off modes tested? *Often missing: no reference comparison.*
- [ ] **Renderer:** Is the palette loaded with the correct 6-bit-to-8-bit scaling? *Often missing: `<< 2` is wrong but looks close.*
- [ ] **Renderer:** Integer-scale verified on 1200p, 1440p, and 1080p (with letterbox) *Often missing: only dev's monitor tested.*
- [ ] **Movement:** Does it actually consult the decoded tile data, or is it free-roam? *Often missing: movement is untethered from the map in POC code.*
- [ ] **Movement:** Does hitting a wall produce the correct "bump" behavior (no movement, possibly a sound)? *Often missing: walls silently absorb the keypress.*
- [ ] **Legal discipline:** Is there a `PROVENANCE.md` citing non-tainted sources per module? *Often missing.*
- [ ] **Legal discipline:** Is XEEN.CC or any decoded asset absent from git history? *Often missing — easy to accidentally commit during development.*
- [ ] **Modding seams:** Can a hypothetical mod override a sprite by adding a file to a directory, without patching the engine? *Often missing: paths are hardcoded.*
- [ ] **Bevy pinning:** Does the project build from a fresh clone with no internet hiccups from git-dep resolution? *Often missing: someone introduced a git dep "temporarily."*

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Discovered GPL contamination mid-project | HIGH | Git-log audit to find tainted PRs; revert affected modules; rewrite from spec sources; document the incident; notify any downstream users |
| Hardcoded uppercase paths everywhere | MEDIUM | Introduce VFS layer; grep for `File::open` / `fs::read`; migrate all call sites in one sweep; add CI grep to block future regressions |
| Single-Resource game state | MEDIUM | Decompose by concern (map, party, inventory, etc.); migrate one concern per PR; keep the old resource as a compatibility shim during migration |
| Missing aspect-ratio correction shipped | LOW (if caught in v1.0) / HIGH (if shipped and users are used to it) | Add correction as opt-in first, then flip the default next milestone; document the change prominently |
| Decoder silently wrong | MEDIUM | Add golden-file test against known-good extracted files (bootstrap from XeenTools output); find the diverging byte; fix and cover with regression test |
| Bevy version upgrade broke the project | LOW-MEDIUM | Pin back to last-working version; migrate incrementally using the official migration guide; don't try to skip versions |
| Committed WoX data to git | HIGH | Force-push is required (destructive); alert contributors; rotate git history via BFG or similar; audit for leaked data on public remotes |
| Tile data in a renderer module | MEDIUM | Extract to a pure-Rust logic module; update renderer to consume it; update movement to consume it; tests verify behavior unchanged |

## Pitfall-to-Phase Mapping

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| 1. GPL-3 contamination | **Phase 0** | `PROVENANCE.md` exists and cites per-module spec sources; written policy in `CONTRIBUTING.md`; no contributor has read tainted source in service of the project |
| 2. Linux case-sensitivity | **Phase 1** | VFS layer exists; tests pass against a synthetic lowercase install tree |
| 3. CC archive decoding | **Phase 1** | Golden-file test vectors verify hash function, TOC rolling XOR, and 0x35 payload XOR independently |
| 4. MAZE variant confusion | **Phase 2** | `GameVariant` enum threaded through loader; Y-flip applied at load; map type includes all auxiliary files even if v1 only uses .DAT |
| 5. VGA aspect ratio + pixel-perfect | **Phase 3** | Pixel-diff against DOSBox reference screenshot at documented aspect settings; `ImagePlugin::default_nearest()` + HDR off + tonemapping off verified |
| 6. Bevy version churn | **Phase 0** | `Cargo.toml` pins Bevy to a caret version (`"0.18"`), no git deps; `BEVY_VERSION_NOTES.md` exists |
| 7. ECS resource misuse | **Phase 4** | Game state is decomposed (not one mega-resource); components/resources/events each justified in design notes |
| 8. Decoder/renderer/physics coupling | **Phase 2** | Three-layer split (`wox_format`, `wox_logic`, `wox_render`); `wox_format` has no Bevy import |
| 9. Unspec'd decoder correctness | **Phase 1** (start), **Phase 2** (extend) | Golden-file tests + DOSBox pixel-diff tests documented and runnable |
| 10. Modding-seam anti-patterns | **Phases 1, 2, 4** (structure), **Phase 5** (audit) | Archive sources layered; serde-ready types; no Bevy-type leakage in public APIs; Phase 5 checklist completed |
| 11. Bevy main/git deps | **Phase 0** | `grep -r 'git =' Cargo.toml` returns empty; CI enforcement |
| 12. Milestone cheats bypassing pipeline | **Phase 5** (exit gate) | Deleting XEEN.CC breaks the app; replacing with another user's copy works; no extracted assets in repo |

## Sources

- [CC File Format — Xeen Wiki](https://xeen.fandom.com/wiki/CC_File_Format) — authoritative spec for archive structure, XOR encryption, and 16-bit hash lookup. HIGH confidence.
- [MAZExxxx.DAT File Format — Xeen Wiki](https://xeen.fandom.com/wiki/MAZExxxx.DAT_File_Format) — 16×16 tile layout, nibble packing, wall-type indirect lookup, lower-left origin. HIGH confidence.
- [MAZE.CHR / MAZE.PTY File Format — Xeen Wiki](https://xeen.fandom.com/wiki/MAZE.CHR_File_Format) — variant offsets across Clouds / Darkside / Swords. HIGH confidence.
- [Environment Set — Xeen Wiki](https://xeen.fandom.com/wiki/Environment_Set) — TIL files, indoor map graphics. MEDIUM confidence.
- [OpenXeen — busyDuckman/OpenXeen](https://github.com/busyDuckman/OpenXeen) — Java reference implementation; consult its format readers as spec-tier reference. License requires Phase 0 check.
- [XeenTools — HiPhish/XeenTools](https://github.com/HiPhish/XeenTools) — open-source tooling; another spec-tier reference. License requires Phase 0 check.
- [woxar — FrostyHitoshura/woxar](https://github.com/FrostyHitoshura/woxar) — CC extraction tool; useful for building golden-file test vectors.
- [Mode 13h — Wikipedia](https://en.wikipedia.org/wiki/Mode_13h) — 320×200, 1.2 PAR, 4:3 display aspect. HIGH confidence.
- [True aspect ratio of VGA mode 13h — VOGONS](https://www.vogons.org/viewtopic.php?t=17110) — community discussion confirming 1.2 PAR, best integer-scale resolutions (1600×1200). HIGH confidence.
- [320x200 in the proper aspect ratio on an LCD — VOGONS](https://www.vogons.org/viewtopic.php?t=26176) — practical integer-scaling tradeoffs for modern displays. HIGH confidence.
- [Nerdly Pleasures — 320×200: The Resolution of Choice](http://nerdlypleasures.blogspot.com/2013/10/320x200-resolution-of-choice-for-ibm-pc.html) — historical context. MEDIUM confidence.
- [ScummVM Compatibility — Might and Magic: World of Xeen](https://www.scummvm.org/compatibility/DEV/mm:worldofxeen/) — confirms ScummVM's Xeen engine exists; GPL-3 licensed. HIGH confidence.
- [ScummVM — Wikipedia](https://en.wikipedia.org/wiki/ScummVM) — project history including the LucasArts C&D precedent relevant to clean-room posture. MEDIUM confidence.
- [Clean-room reverse engineering complete writeup — Kyvero-Vexus](https://github.com/Kyvero-Vexus/clean-room-reverse-engineering/blob/master/2026-03-21-clean-room-reverse-engineering-complete-writeup-v1.md) — modern CRRE methodology, two-team partition, provenance documentation. MEDIUM confidence.
- [Software Reverse Engineering and Cleanrooming — Santa Clara High Tech Law Journal](https://digitalcommons.law.scu.edu/cgi/viewcontent.cgi?article=1146&context=chtlj) — legal framing for clean-room defenses. MEDIUM confidence.
- [Bevy — GitHub](https://github.com/bevyengine/bevy) — current engine status (0.18 stable, 0.19 in dev as of April 2026). HIGH confidence.
- [Bevy Migration Guide 0.16 to 0.17](https://bevy.org/learn/migration-guides/0-16-to-0-17/) — example of breaking-change cadence. HIGH confidence.
- [Community Plugin Ecosystem — Unofficial Bevy Cheat Book](https://bevy-cheatbook.github.io/setup/unofficial-plugins.html) — plugin lag behind Bevy. HIGH confidence.
- [Pixel art anti-aliasing — Bevy Discussion #10083](https://github.com/bevyengine/bevy/discussions/10083) — pixel-art filtering pitfalls. HIGH confidence.
- [HDR and Tonemapping — Unofficial Bevy Cheat Book](https://bevy-cheatbook.github.io/graphics/hdr-tonemap.html) — HDR defaults mangle indexed-palette art without explicit handling. HIGH confidence.
- [ECS — Bevy Learn](https://bevy.org/learn/quick-start/getting-started/ecs/) — official Resource/Component/Event distinction. HIGH confidence.
- [Resources — Unofficial Bevy Cheat Book](https://bevy-cheatbook.github.io/programming/res.html) — resource usage patterns. HIGH confidence.
- [Make events no longer components — PR #17317](https://github.com/bevyengine/bevy/pull/17317) — confirms events-as-components anti-pattern. HIGH confidence.
- [Asset file extensions case-insensitivity — Issue #17064](https://github.com/bevyengine/bevy/issues/17064) — Bevy's own case-sensitivity quirks. HIGH confidence.
- [Case Sensitivity — OpenMW Forum](https://forum.openmw.org/viewtopic.php?t=57) — prior-art discussion of Linux case-sensitivity in reimplementations. HIGH confidence.
- [case sensitive game data — ScummVM Forums](https://forums.scummvm.org/viewtopic.php?p=100637) — prior-art on ScummVM's case-insensitive fopen. MEDIUM confidence.
- [Turn Based Patterns in Bevy — Discussion #3370](https://github.com/bevyengine/bevy/discussions/3370) — two-state pattern for turn-based games. MEDIUM confidence.
- [bevy_mod_scripting — makspll/bevy_mod_scripting](https://github.com/makspll/bevy_mod_scripting) — scripting plugin state for future-phase reference. MEDIUM confidence.
- [Rhai — Embedded Scripting for Rust](https://rhai.rs/) — Rhai vs Lua tradeoffs for future scripting phase. MEDIUM confidence.
- [XEENFIX Patch — Internet Archive](https://archive.org/details/XEENFIX_ZIP) — confirms known original-game bugs exist. Needs deeper review for specific file differences. LOW confidence on specifics.
- [Might and Magic 4-5: World of Xeen — GOG DB](https://www.gogdb.org/product/1207661233) — GOG version metadata. MEDIUM confidence.
- [Might and Magic: World of Xeen — PCGamingWiki](https://www.pcgamingwiki.com/wiki/Might_and_Magic:_World_of_Xeen) — known bugs and patch info. MEDIUM confidence.

---
*Pitfalls research for: clean-room Rust + Bevy reimplementation of Might and Magic 4/5 — World of Xeen, v1.0 milestone*
*Researched: 2026-04-16*
