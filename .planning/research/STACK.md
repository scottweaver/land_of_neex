# Stack Research — Land of Neex v1.0

**Domain:** Clean-room Rust + Bevy reimplementation of a 1993 DOS/VGA CRPG (Might & Magic 4-5: World of Xeen). User-provided game assets, pixel-perfect 320×200 rendering, tile-based movement, architectural seams for a future data+scripting modding layer.
**Researched:** 2026-04-16
**Confidence:** HIGH on Bevy/pixel-camera/binrw picks and CC-format specifics; MEDIUM on scripting-language final choice (Rhai recommended but deferrable); MEDIUM on GOG Linux detection path patterns.

> Scope reminder: everything below is what v1.0 adds on top of the already-decided Rust + Bevy + Linux-desktop foundation. I do not re-debate Bevy vs. alternatives; I pin the version and the ecosystem around it.

---

## Recommended Stack

### Core Technologies

| Technology | Version | Purpose | Why Recommended |
|------------|---------|---------|-----------------|
| **Rust** | 1.89+ (stable, workspace stays on edition 2021) | Host language | Bevy 0.18.1 advertises `rust-version = "1.89"` — that's the hard floor for Cargo, driven by Bevy itself (1.89) and its transitive deps `wgpu` 27 and `image` 0.25.10 (both 1.88). Bevy internally uses `edition = "2024"` (1.85 edition floor), but the published MSRV is higher. Pin via `rust-toolchain.toml` (see Phase 1 D-11) so local and CI match. Our own crates stay on edition 2021 in v1; `rhai` MSRV 1.66 is well below floor. |
| **Bevy** | **0.18.x** (released 2026-01-13) | Game engine, ECS, rendering, windowing, input, asset loading | Current stable. 0.18 added first-party `FreeCamera`/`PanCamera` controllers and cargo feature collections (`2d`, `3d`, `ui`) — letting us disable 3D/PBR entirely for leaner builds. 0.17 (Sep 2025) introduced `TilemapChunk`, Bevy's first built-in tilemap primitive; 0.18 continues that trajectory. Pin exactly `0.18` and update deliberately — Bevy breaks its minor API every ~3 months. |
| **wgpu** (transitively via Bevy) | whatever Bevy 0.18 pins | Graphics backend | Don't depend on directly. Bevy re-exports what we need; pulling in a second `wgpu` version is a well-known foot-gun. Let Bevy own it. |
| **winit** (transitively via Bevy) | whatever Bevy 0.18 pins | Windowing | Same as wgpu — never depend on directly. |

### Supporting Libraries (v1.0 scope)

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| **bevy_pixcam** | 0.18.x branch (tracks Bevy) | Pixel-perfect 320×200 integer-scaled camera | Spawn `Camera2d` + `PixelZoom::FitSize { width: 320, height: 200 }` + `PixelViewport`. It uses Bevy's `ScalingMode::WindowSize` and recomputes the largest integer zoom factor each resize. Actively maintained; has dedicated `0.17` and `0.18` branches. This is the incumbent community answer — writing our own would reproduce the same ~200 lines. |
| **binrw** | **0.15.0** | Declarative binary parser for CC archive, sprites, maps | Chosen over `nom` because CC/MAZ/DAT are *structural* formats (magic numbers, little-endian u16/u24 fields, offset tables, length-prefixed blobs), not grammars. `binrw`'s `#[br(...)]` attribute-driven struct derives read like a format spec, map cleanly to Rust types, support seekable streams (essential — CC files have a TOC up front and payloads later), and round-trip read/write (needed if we ever build a CC re-packer for dev tooling). `nom` is better for streaming/grammar/ambiguous parsing; neither applies here. |
| **thiserror** | 2.x | Typed error enums in parsers / asset loaders | Every CC/MAZ parse is a fallible I/O+format operation; typed errors make `AssetLoader` implementations clean. `anyhow` is fine at `main()` but not in library code. |
| **anyhow** | 1.x | Top-level/`main` error collection | Pair with `thiserror`. Use in bin crate, never in lib crate. |
| **bytes** | 1.x | Cheap slice ownership for archive file entries | CC files are ≤16MB with many small sub-files. `Bytes` lets us extract a sub-file view (refcounted slice) without copying, backing Bevy asset loads. |
| **tracing** + **tracing-subscriber** | 0.1 / 0.3 | Structured logs | Bevy already uses `tracing` internally. Adding the subscriber gives us `RUST_LOG=land_of_neex=debug`. Don't use `log` or `env_logger` — Bevy's ecosystem standardizes on `tracing`. |
| **serde** | 1.x | Config file + future save-game serialization | Needed day 1 for user config (asset-path, keybinds). `serde_json` or `toml` for the config file itself; prefer `toml` for human-editable config. |
| **toml** | 0.8 | Config file format | Human-editable `~/.config/land_of_neex/config.toml` for WoX path override. Widely-used; Bevy community defaults here. |
| **directories** | 5.x | XDG paths (`~/.config/...`, `~/.local/share/...`) | Wrapper for XDG Base Directory spec. Use for locating our own config/save dir — *not* for finding the WoX install (that's a scan of known paths). |
| **walkdir** | 2.x | Filesystem scanning during WoX detection | Small, zero-fuss recursive directory walker for case-insensitive CC-file lookup under candidate GOG paths. |

### Explicitly-deferred libraries (NOT in v1.0)

These are right for later phases. Adding them now creates abstraction debt before we understand our real needs.

| Deferred | Why Not v1 | When It Earns Its Place |
|----------|------------|-------------------------|
| `bevy_ecs_tilemap` (0.18.1) | WoX maps are 16×16 grids of *dungeon cells* with rich per-cell data (walls, floor type, triggers, encounters) — not a sprite-tile grid. A community tilemap renderer is the wrong abstraction for the grid-walker+raycast/first-person view WoX uses. If we build a top-down editor or a 2D overview mode later, re-evaluate then. |
| Bevy 0.17+ `TilemapChunk` | Same reason. It's a 2D sprite-tile renderer. WoX is first-person 3D-on-a-grid in the original — v1 might render a top-down debug view, but that does not justify this dependency yet. |
| `bevy_mod_scripting` (0.19, Bevy 0.18 support) | v1 explicitly ships no scripting. This crate is a *heavy* transitive dep (reflection bridge, script asset pipeline). Integrate when the data pipeline is proven and we know what we want to expose. |
| `rhai` / `mlua` | Same — no scripting in v1. **But** — pick a *tentative* winner now so data formats don't lock us out. See "Scripting language decision" below. |
| `lib_game_detector` / `steamlocate` / `game-detector` | Overkill. WoX isn't on Steam and GOG-on-Linux has no registry. A ~30-line hand-rolled XDG/path-scan is cheaper and more transparent. Add a crate only if we need Heroic/Lutris/Steam detection later. |
| `bevy_asset_loader` | Nice loading-state abstraction, but Bevy 0.18's own asset system + a small state machine is enough for v1's single-archive load. Re-evaluate when we have loading screens and many asset kinds. |
| `leafwing-input-manager` | Great input-mapping crate, but v1 is hard-coded arrow-keys + WASD. Introduce once the "modern input & rebinding" QoL target lands (post-v1). |
| `deku`, `nom`, `winnow`, `zerocopy`, `bincode` | See "Alternatives considered" below. |

### Development Tools

| Tool | Purpose | Notes |
|------|---------|-------|
| `cargo` workspaces | Split engine lib from binary | Even in v1: one workspace, `lon_core` (archive + map parsing — no Bevy dep), `lon_app` (Bevy binary). Keeps parsers pure and testable and prevents Bevy creeping into places where it doesn't belong. This is the single most important architectural decision in v1 for long-term moddability. |
| `cargo-watch` | Rebuild on save | Optional, dev-only. |
| `cargo-nextest` | Faster test runner | Optional but recommended — Bevy pulls in a lot, and `nextest`'s parallelism cuts watch-loop latency. |
| `mold` (Linux linker) | Faster incremental builds | Configure via `~/.cargo/config.toml`. Bevy link times are painful without it. |
| **Bevy dynamic linking** | `bevy = { version = "0.18", features = ["dynamic_linking"] }` behind a `dev` profile feature | Dev-only. Cuts rebuild times ~3-5× on Bevy edits. Never ship dynamic-linked. |
| `cargo expand` | Inspect `#[binrw]` macro expansion | Invaluable when a CC parse blows up at runtime — see exactly what the derive generated. |
| `xxd` / `hexyl` | Manual byte-level inspection of CC files | Universal when your parser is wrong and you need ground truth. |

---

## Key Decisions (with rationale)

### 1. Binary parsing: `binrw` over `nom`/`deku`/`winnow`/`zerocopy`

**Picked:** `binrw` 0.15.

**Why it wins for THIS project:**
- The CC format is a classic "header → TOC → payloads" layout. Per `xeen.fandom.com/wiki/CC_File_Format`: u16 file count; TOC of fixed-size records (16-bit name hash, 24-bit offset, 16-bit length, 1 byte padding) XOR'd with 0x35; then payloads. Every field is little-endian and positionally fixed. That's `binrw`'s sweet spot.
- `binrw` handles **seekable streams** natively (`Seek` bound) — we need to seek to TOC-declared offsets. `nom` assumes linear/streaming input; `deku` is sequential-only.
- `#[br(...)]` directives express XOR transforms, magic numbers, length-prefixed arrays, and byte-order succinctly. The parser for a CC TOC entry ends up ~5 lines of struct + attributes.
- Generated code is readable (`cargo expand`), the derive macro surface is stable, and the crate is actively maintained.
- Write support (`#[bw(...)]`) gives us a CC repacker for dev tooling / modded asset testing "for free."

**Why not the alternatives:**
- **`nom`** — combinator-heavy; great for grammars and byte streams; overkill for a seekable structural format. Closure-heavy error types hurt DX when debugging mis-parses.
- **`deku`** — similar spirit to `binrw` but sequential-only; can't cleanly handle "read TOC, then seek to each payload."
- **`winnow`** — `nom` successor with cleaner ergonomics; still the wrong paradigm here.
- **`zerocopy`** — outstanding for `#[repr(C)]` packed structs that already live in memory, but CC files have XOR-masked regions and 24-bit (!) integers — not plain `#[repr(C)]` material.
- **`bincode`** — serde-driven, not for foreign binary formats; wrong tool.

### 2. Pixel-perfect 320×200 integer-scaled rendering in Bevy 0.18

**Picked:** `bevy_pixcam` (current idiomatic 2025/2026 approach).

**Setup:**
```rust
app.add_plugins(PixelCameraPlugin);
commands.spawn((
    Camera2d,
    PixelZoom::FitSize { width: 320, height: 200 },
    PixelViewport,
));
```

**Why this is the current idiomatic path:**
- Bevy's `OrthographicProjection::scaling_mode` gives you `WindowSize`/`Fixed`/`AutoMin`/`AutoMax`, none of which *directly* produce integer-only scaling with letterboxing. You'd end up with fractional scale (e.g. 3.6×) → bilinear-filter shimmer, which breaks pixel-perfect authenticity.
- `bevy_pixcam` wraps the exact combo that works: `ScalingMode::WindowSize` + per-resize integer-zoom recompute + optional letterbox viewport. This is a ~200-line solution that every pixel-perfect Bevy project re-invents; the community has settled on this crate family.
- Alternative — roll our own: straightforward but adds yak-shaving during v1. Do this only if `bevy_pixcam` lags Bevy 0.18 maintenance.
- **Important**: ensure `ImagePlugin::default_nearest()` is set (via `DefaultPlugins.set(...)`) so sprites sample with `FilterMode::Nearest`. This is orthogonal to the camera but just as critical to the pixel-perfect look.

**Alternatives considered:**
- `bevy_pixel_camera` (drakmaniso) — older, less actively tracking Bevy releases. `bevy_pixcam` is the atomicptr fork that kept up.
- `bevy_retro` / `bevy_retrograde` — mostly abandoned or superseded.
- Bevy 0.17/0.18 `TilemapChunk` — unrelated (a tilemap renderer, not a pixel-scaling camera).

### 3. Keyboard tile-based movement in Bevy

**Picked:** Stock `Res<ButtonInput<KeyCode>>` + `.just_pressed()`, no plugin.

**Pattern:**
```rust
fn tile_movement(
    input: Res<ButtonInput<KeyCode>>,
    mut party: Query<&mut GridPos, With<PartyMarker>>,
    facing: Query<&Facing>,
) {
    // Each just_pressed produces exactly one grid step / turn.
    if input.just_pressed(KeyCode::ArrowUp) { /* step forward */ }
    if input.just_pressed(KeyCode::ArrowLeft) { /* turn left */ }
    // ...
}
```

**Why:**
- `ButtonInput::just_pressed` fires exactly once per press → one grid cell / 90° turn per key, matching WoX's discrete semantics. Holding a direction does *not* auto-repeat, which is correct for turn-grid CRPGs (unlike action-RPGs).
- No need for `leafwing-input-manager` in v1 — that earns its keep when we add rebinding + gamepad as QoL in a later phase.
- For "smooth tween between grid cells" animation (if we add it), drive a transform interpolation from a `MovingFromTo` component on `Changed<GridPos>` — orthogonal to input.

**Watch for:** key-repeat feel if a player wants to hold-to-walk. Handle this with an optional `just_pressed OR (pressed && repeat_timer.finished())` gate behind a config toggle; don't bake it into v1's input path — WoX purists will prefer discrete taps.

### 4. Scripting language decision: **tentatively Rhai** (for the eventual modding layer)

**Recommendation:** Plan for Rhai as the future scripting language, but **defer committing** in v1.

**Why Rhai over Lua (mlua):**
- **Zero-glue Rust interop.** Rhai exposes any `Fn(T1, T2) -> R` directly as a script function via `Engine::register_fn` — no boilerplate, no unsafe, no "userdata" pattern. mlua is safe but every binding goes through `UserData` impls and `Lua` lifetime tricks. For a clean-room Rust project whose point is to be idiomatic Rust, Rhai is the less-friction match.
- **Single crate, pure Rust.** Rhai has no C dependency. mlua with `lua54`/`luau` features needs either vendored C sources or a system Lua; adds build complexity and hurts cross-compile stories (Windows/macOS later).
- **Sandboxing baked in.** Rhai engines are sandboxed by default: no file I/O, no process spawn, configurable operation/memory/stack limits. This matters for user-created adventures, which is the modding endgame. mlua can do this but requires opting out of the standard library piece by piece.
- **Bevy ecosystem parity.** `bevy_mod_scripting` supports both Lua and Rhai at roughly equal maturity. Neither is "the Bevy answer." Since we're not locked in by ecosystem, pick by ergonomics.
- **Syntax familiarity for modders.** Rhai is Rust-ish/JS-ish; modders coming from JS, TypeScript, or Python pick it up fast. Lua's terseness is lovely but its `1`-based indexing, `nil` pitfalls, and metatable mechanics are a different cognitive load.

**Where Lua beats Rhai (for context):**
- **Raw perf.** LuaJIT is ~10× Rhai on compute-heavy scripts. WoX's scripts in original were trigger-scale (open chest, award gold, set flag) — not a bottleneck Rhai can't handle.
- **Ecosystem / examples.** Far more existing game-modding Lua out there. Rhai's community is smaller but growing.
- **Modder familiarity** for people coming from Love2D, Defold, WoW addons, Factorio mods. Non-trivial.

**The "deferrable" part — critical for v1:**
What v1 *does* have to commit to, so the eventual scripting layer works cleanly:

1. **Keep game logic data-driven.** Map triggers, encounter tables, item effects, NPC dialogue branches — encode as `serde`-friendly structs, not hard-coded Rust. A later script host reads/emits these same structures.
2. **Make Components and Resources Bevy-`Reflect`-able.** Derive `Reflect` on game-state types now. Both `bevy_mod_scripting`'s Lua and Rhai bridges key off Bevy's reflection system. Doing this in v1 costs almost nothing and keeps both doors open.
3. **Do NOT pick a scripting-expression dialect and bake it into data files.** Do not write `{"on_enter": "if player.gold > 50 { ... }"}` in v1. Write `{"on_enter": {"trigger": "award_gold", "amount": 50}}` — structural data only. The script engine comes later and runs *between* these data triggers; it does not author them.

If we follow those three, the Rhai-vs-Lua decision is genuinely reversible up until the day we enable modding. That's the architectural payoff.

### 5. WoX install detection on Linux

**Picked:** Hand-rolled XDG + path-scan with a user-override config fallback. No external detection crate.

**Search order:**
1. **User override (highest priority)** — `config.toml` under `$XDG_CONFIG_HOME/land_of_neex/` (`~/.config/land_of_neex/config.toml`) with a `wox_path = "/...""` key. This is how ScummVM and OpenMW handle it — user says where it is, we trust them.
2. **CLI flag** — `--wox-path=...` overrides config for testing.
3. **Environment variable** — `LAND_OF_NEEX_WOX_PATH`.
4. **Known GOG locations on Linux** (scan order):
   - `~/GOG Games/Might and Magic 4-5 - World of Xeen/` (GOG Linux installer default)
   - `~/GOG Games/World of Xeen/`
   - `~/.wine/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/` (Wine/Proton)
   - `~/.var/app/com.usebottles.bottles/data/bottles/bottles/*/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/` (Bottles)
   - `~/.local/share/Steam/steamapps/common/Might and Magic 4-5 - World of Xeen/` (if ever Steam-released)
5. **Current working directory** — `./WoX/` (matches the developer's local checkout — nice DX).

**Detection criteria (mirrors ScummVM's Xeen engine):**
A directory is "a WoX install" iff (case-insensitively) it contains **both** `XEEN.CC` and `DARK.CC`. Optionally also require `INTRO.CC`. If only `XEEN.CC` is present → Clouds-only; if only `DARK.CC` → Darkside-only. v1 targets the combined World-of-Xeen case, so require both.

**Why not `lib_game_detector` / `steamlocate` / `game-detector`:**
- None of them know about manual GOG installs on Linux (no registry exists there).
- `steamlocate` is Steam-specific; WoX is GOG-only AFAIK.
- `lib_game_detector` supports Heroic Games Launcher — worth adding **later** as an optional feature. Not needed for v1.
- The above paths resolve 95% of real installs in ~50 lines of Rust. Crate is YAGNI for v1.

### 6. CC archive parser — factual basis

Documented format (per `xeen.fandom.com/wiki/CC_File_Format`, confirmed by OpenXeen and `FrostyHitoshura/woxar`):
- Header: `u16 file_count` (little-endian).
- TOC: `file_count` × 8-byte entry:
  - `u16` filename hash
  - `u24` (3 bytes) offset into file
  - `u16` length (max sub-file size 65,535 bytes — that's the 16-bit cap)
  - `u8` padding (typically 0)
- TOC region is XORed with `0x35` for all resource archives (`XEEN.CC`, `DARK.CC`, `SWRD.CC`, `INTRO.CC`).
- Payloads at TOC-declared offsets. Individual sub-file formats (sprites, maps, raw text, sound) are separate concerns.

"Toroid" in the original prompt appears to reference the hash algorithm — community sources call it "the Xeen hash" or "Might & Magic hash" (a small custom rotation-and-add hash on filename bytes). OpenXeen and `woxar` implement it; we mirror it in `lon_core` — ~15 lines of code. Not Huffman/LZ compression — the archive is not compressed, only obfuscated (XOR) and hashed.

**Implication for v1:** no compression dep needed. `binrw` + a tiny hash function + XOR-mask loop is the whole parser. Nice.

---

## Installation

```toml
# Cargo.toml — workspace root
[workspace]
members = ["crates/lon_core", "crates/lon_app"]
resolver = "2"

[workspace.dependencies]
# Pinned major.minor; patch updates OK
bevy = { version = "0.18", default-features = false, features = [
    "bevy_asset",
    "bevy_core_pipeline",
    "bevy_render",
    "bevy_sprite",
    "bevy_text",
    "bevy_ui",
    "bevy_winit",
    "bevy_window",
    "png",            # v1 doesn't need this long-term, but useful during dev
    "x11",            # Linux windowing
    "wayland",        # Linux windowing
    "multi_threaded",
    "tonemapping_luts",
] }
bevy_pixcam = "0.18"  # tracks Bevy minor

binrw = "0.15"
bytes = "1"
thiserror = "2"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
serde = { version = "1", features = ["derive"] }
toml = "0.8"
directories = "5"
walkdir = "2"

# crates/lon_core/Cargo.toml — pure Rust, NO Bevy dep
[dependencies]
binrw.workspace = true
bytes.workspace = true
thiserror.workspace = true
serde.workspace = true
tracing.workspace = true

# crates/lon_app/Cargo.toml
[dependencies]
lon_core = { path = "../lon_core" }
bevy.workspace = true
bevy_pixcam.workspace = true
anyhow.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true
serde.workspace = true
toml.workspace = true
directories.workspace = true
walkdir.workspace = true

[features]
# Dev-only: drastically faster rebuilds
dev = ["bevy/dynamic_linking"]
```

`~/.cargo/config.toml` (developer machine only, not committed):
```toml
[target.x86_64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=/usr/bin/mold"]
```

---

## Alternatives Considered

| Recommended | Alternative | When to Use Alternative |
|-------------|-------------|-------------------------|
| `binrw` | `nom` | If you need streaming input, grammar-style ambiguous parsing, or you hit a CC sub-format (sprite, map script) that's actually a tagged-union grammar rather than a flat struct. |
| `binrw` | `deku` | If your format is strictly sequential and you want a simpler derive story. CC's TOC-seek pattern disqualifies it here. |
| `binrw` | `zerocopy` | If a sub-format is `#[repr(C)]` packed-struct clean (no XOR, no 24-bit ints, no length-prefixed arrays). Might apply to raw VGA palette files. Fine to mix. |
| `bevy_pixcam` | Hand-rolled camera system | If `bevy_pixcam` lags Bevy updates or we hit a specific limitation (e.g., custom letterbox shader). Cost is ~200 LOC, not prohibitive. |
| `ButtonInput` stock | `leafwing-input-manager` | When we ship the "modern input & rebinding" QoL feature post-v1 and need gamepad + runtime rebinding + chorded inputs. |
| No tilemap crate | `bevy_ecs_tilemap` | If we build a top-down or 2D debug view of the map grid. WoX's actual first-person grid view doesn't benefit. |
| Hand-rolled detect | `lib_game_detector` | When we want Heroic / Lutris / Bottles auto-detection as a polish feature. |
| Rhai | `mlua` (Lua 5.4) | If (1) modder community is Lua-native and explicitly asks, (2) perf becomes a bottleneck (unlikely for WoX-scale triggers), (3) we want existing Lua libraries. |
| Rhai | `rune` | Syntactically nicer than Rhai for some; ecosystem smaller; `bevy_mod_scripting` support currently paused. Revisit in 2027. |
| Rhai | `steel` (Scheme) | Only if we want a homoiconic data+code format for adventures. Niche. |

---

## What NOT to Use

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| `bevy` with default features | Pulls in audio, 3D PBR, gltf, examples assets — bloat + compile time for a 2D CRPG | `default-features = false` + explicit feature list (above) |
| `log` + `env_logger` | Bevy-adjacent ecosystem uses `tracing`; mixing two log backends is a known annoyance | `tracing` + `tracing-subscriber` |
| Direct `wgpu` or `winit` dependency | Version-mismatch with Bevy's transitive copy is a classic "why does it compile but panic at runtime" failure | Let Bevy re-export what you need |
| `bevy_ecs_tilemap` in v1 | Wrong abstraction (sprite-grid) for WoX's first-person-on-grid rendering; adds dependency you'll outgrow | Model grid cells as plain entities with a `GridPos` component; render fleet with stock `Sprite` or custom mesh |
| `bevy_mod_scripting` in v1 | Heavy transitive cost, and we're not shipping scripting in v1 | Design data formats to be script-friendly; add the crate when the language is picked |
| Forking / translating ScummVM C++ | GPL-3 contamination; stated out-of-scope in PROJECT.md | Read ScummVM/OpenXeen as *reference*; cite wiki format docs; write fresh Rust |
| Raw `std::fs::read_dir` for case-insensitive lookup | Case issues on CD-ROM extracts (XEEN.CC vs xeen.cc vs Xeen.cc) will bite | `walkdir` with an explicit `eq_ignore_ascii_case` comparator |
| `bincode` or `postcard` for CC format | These are Rust-native serialization formats, not for foreign binaries | `binrw` |
| Edition 2024 | Bevy 0.18 examples still use edition 2021; don't bet v1 on the latest edition churn | Edition 2021 until Bevy's own examples move |
| `tokio` | Bevy has its own async/task pool; pulling in tokio is the wrong reflex | `bevy_tasks` (already in Bevy) for any async work in v1 (there shouldn't be much) |

---

## Stack Patterns by Variant

**If we decide scripting goes live earlier than expected:**
- Add `bevy_mod_scripting` 0.19 with the `rhai` feature.
- Derive `Reflect` on all game-state Components/Resources (do this in v1 regardless — it's cheap).
- Expose a sandboxed `Engine` with `Engine::set_max_operations` + `set_max_call_levels` (Rhai defaults are sane).

**If a user-experience report says Bevy's link-time is painful on their machine:**
- Enable the `dev` feature (Bevy dynamic linking) — docs in README.
- Install `mold` linker.
- Consider `cargo-nextest` for test runs.

**If we outgrow `bevy_pixcam` (custom shaders, CRT effect overlay, etc.):**
- Copy its source in-tree (~200 LOC, MIT-licensed) and modify. No need to replace; just absorb.

**If we ever add Windows/macOS support (explicitly post-v1):**
- Bevy handles it. Add Windows/macOS GOG install paths to the detection list.
- The pure-Rust bias (no C in `mlua`, no `wgpu` direct dep) means cross-compile is clean.

---

## Version Compatibility

| Package A | Compatible With | Notes |
|-----------|-----------------|-------|
| `bevy 0.18` | `bevy_pixcam 0.18.x` | Tracks Bevy minor via dedicated branch; verify the exact semver match at install time |
| `bevy 0.18` | `bevy_mod_scripting 0.19+` | (When we adopt.) `0.18.x` bevy_mod_scripting doesn't exist — the crate numbers its own majors, not Bevy's |
| `bevy 0.18` | `bevy_ecs_tilemap 0.18.1` | (If adopted.) Version numbers here DO match Bevy minor — StarArawn's convention |
| `rhai 1.24` | Rust 1.66+ MSRV | Well below our Bevy floor; no conflict |
| `binrw 0.15` | `bytes 1.x` | Interop via `std::io::Cursor<Bytes>`; no direct coupling |
| `serde 1.x` + `toml 0.8` | Stable combo | No known issues |

**General rule:** pin exact `major.minor` for `bevy` and anything that tracks it (`bevy_pixcam`). Everything else, use `^` (the Cargo default).

---

## v1 architectural commitments that KEEP options open

These are the low-cost v1 picks that prevent painting into a corner on modding:

1. **Workspace split `lon_core` (no Bevy) + `lon_app` (Bevy)**. Parsers and format logic live in a pure-Rust crate — they can be reused by a CLI archive inspector, a modding SDK, a WASM editor, or Bevy itself.
2. **Derive `Reflect` + `Serialize` + `Deserialize` on game-state components.** Opens the door to both scripting (any of Rhai/Lua/Rune) and to a save-game format.
3. **Assets loaded via Bevy's `AssetServer` + a custom `AssetLoader` for each CC sub-format.** Keeps the asset pipeline native. Future mod packs just drop more assets in; the loader doesn't care where bytes come from.
4. **Data-driven triggers and logic from v1, even when there's only one trigger.** `MapCellData { on_enter: Option<TriggerRef>, ... }` where `TriggerRef` is a serde enum. Even if we only implement `TriggerRef::DebugLog { msg }` in v1, the shape is right for later.
5. **No hand-written map data in v1.** The data comes from parsing the user's CC archive; don't hard-code a test map in Rust. Forces the pipeline to work end-to-end.

---

## Sources

- [Bevy 0.18 release notes (2026-01-13)](https://bevy.org/news/bevy-0-18/) — HIGH confidence
- [Bevy 0.17 release notes (2025-09-30)](https://bevy.org/news/bevy-0-17/) — HIGH confidence
- [bevy_pixcam (atomicptr)](https://github.com/atomicptr/bevy_pixcam) — Bevy 0.17/0.18 branches confirmed; HIGH confidence
- [binrw 0.15 on docs.rs](https://docs.rs/binrw) — HIGH confidence
- [binrw vs deku comparison (official discussion)](https://github.com/jam1garner/binrw/discussions/184) — HIGH confidence
- [Bevy Cheat Book: Keyboard Input](https://bevy-cheatbook.github.io/input/keyboard.html) — HIGH confidence (community canonical resource)
- [Rhai 1.24 (2026-01-19)](https://docs.rs/crate/rhai/latest) — HIGH confidence
- [mlua 0.11.5](https://docs.rs/crate/mlua/latest) — HIGH confidence
- [bevy_mod_scripting 0.19 (Bevy 0.18 support)](https://github.com/makspll/bevy_mod_scripting) — MEDIUM confidence (doc generation currently on hold per README)
- [CC File Format (Xeen Wiki)](https://xeen.fandom.com/wiki/CC_File_Format) — MEDIUM confidence for format, HIGH for core structure (corroborated by OpenXeen & woxar)
- [ScummVM mm/xeen engine detection](https://github.com/scummvm/scummvm/tree/master/engines/mm/xeen) — HIGH confidence on `XEEN.CC` + `DARK.CC` as detection keys
- [OpenXeen (Java RE reference)](https://github.com/busyDuckman/OpenXeen) — reference material, not translated
- [FrostyHitoshura/woxar CC tool](https://github.com/FrostyHitoshura/woxar) — cross-check for CC layout
- [XDG Base Directory spec (ArchWiki)](https://wiki.archlinux.org/title/XDG_Base_Directory) — HIGH confidence for config path conventions
- [A Survey of Rust Embeddable Scripting Languages](https://www.boringcactus.com/2020/09/16/survey-of-rust-embeddable-scripting-languages.html) — MEDIUM confidence (2020 but still a useful map of the terrain)
- [Comparing Rust scripting languages in game development (LogRocket)](https://blog.logrocket.com/comparing-rust-scripting-language-game-development/) — MEDIUM confidence

---

*Stack research for: Rust + Bevy clean-room RPG reimplementation, v1.0 "Walk Around One Map"*
*Researched: 2026-04-16*
