# Architecture Research — Land of Neex v1.0

**Domain:** Clean-room CRPG engine reimplementation (Might & Magic 4–5: World of Xeen) on Rust + Bevy, targeting pixel-perfect 320×200 VGA, with modding-seam requirements baked into v1.
**Researched:** 2026-04-16
**Bevy version assumed:** 0.18 (released 2026-01-13; current stable)
**Confidence:** HIGH for Bevy API choices, crate layout, and asset-pipeline shape. MEDIUM for deep Xeen map-format structure (cross-checked against Xeen Wiki + XeenTools inventory, but not against bytes). LOW for 3D view pipeline internals (deferred past v1 by "walk around one map" scope — flagged).

---

## Executive Decisions (Load-Bearing)

Three architectural decisions drive almost every other choice in this document. Read these first — everything below is their consequence.

1. **Cargo workspace with format crates separated from engine crates.** `wox-archive`, `wox-map`, `wox-sprite`, etc. are pure data-format libraries (no Bevy dependency). `neex-assets`, `neex-render`, `neex-world`, `neex-app` are Bevy plugins that compose them. **This is the single biggest modding-seam decision in v1** — format crates stay reusable for tooling, tests, a future modding editor, and third-party data packs. If we collapse everything into one crate for "simplicity," modding requires extraction later and that extraction is expensive.
2. **`.CC` archives reified as `CcArchive` assets with labeled sub-assets exploded into native Bevy types.** `AssetLoader` reads `XEEN.CC`, produces labeled `Image`, `WoxMap`, `WoxText`, `AudioSource` handles. Gameplay code never sees archive bytes — only typed handles. This uses `LoadContext` labeled-asset API, which has been stable since Bevy 0.12 and is how GLTF works internally.
3. **Xeen is NOT raycast; it is a pre-rendered sprite-layer compositor at a fixed 16-cell forward view cone.** Walls at distance D in direction L/F/R are just sprites picked from indexed tables (`xxxx.FWL`, `xxxx.SWL`). This collapses "3D renderer" into "ordered 2D sprite layering" — a pile of regular Bevy sprites with `z`-ordering. **v1 ships top-down tile rendering only; the 3D view is Phase 2.** But the map-data schema must not throw away the per-tile wall-direction bytes, because those bytes ARE the 3D input.

---

## System Overview

```
┌──────────────────────────────────────────────────────────────────────┐
│                          neex-app (binary)                            │
│                  main(), CLI args, platform glue                      │
├──────────────────────────────────────────────────────────────────────┤
│                        neex-engine (PluginGroup)                      │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌──────────────┐    │
│  │ neex-world │  │ neex-render│  │ neex-input │  │ neex-ui (v2) │    │
│  │ map ECS,   │  │ pixel cam, │  │ keyboard → │  │ overlays,    │    │
│  │ player,    │  │ 320×200    │  │ intent     │  │ deferred     │    │
│  │ tile logic │  │ canvas     │  │ events     │  │              │    │
│  └─────┬──────┘  └─────┬──────┘  └─────┬──────┘  └──────────────┘    │
│        │               │               │                             │
│  ┌─────┴───────────────┴───────────────┴─────────────────────────┐   │
│  │                      neex-assets (Plugin)                    │   │
│  │   registers AssetLoaders, owns Handle<> lifetime              │   │
│  └─────┬────────────────────────────────────────────────┬────────┘   │
├────────┼────────────────────────────────────────────────┼────────────┤
│        │         FORMAT LAYER (no Bevy dep)             │            │
│  ┌─────▼──────┐  ┌────────────┐  ┌─────────────┐  ┌─────▼──────┐     │
│  │ wox-archive│  │   wox-map  │  │  wox-sprite │  │   wox-text │     │
│  │ .CC parser │  │ MAZE/MOB/  │  │ sprite/FWL/ │  │   TXT      │     │
│  │            │  │   EVT/HED  │  │ SWL/GND/SKY │  │            │     │
│  └─────┬──────┘  └─────┬──────┘  └──────┬──────┘  └─────┬──────┘     │
│        │               │                │               │            │
├────────┼───────────────┼────────────────┼───────────────┼────────────┤
│        │    wox-install (detect GOG/CD, resolve paths)  │            │
├────────┼───────────────────────────────────────────────────────────┬─┤
│  ┌─────▼─────────────────────────────────────────────────────────▼─┐│
│  │   Filesystem: user's WoX install (XEEN.CC / DARK.CC / etc.)     ││
│  └─────────────────────────────────────────────────────────────────┘│
└──────────────────────────────────────────────────────────────────────┘
```

Arrows flow *downward* for reads. Format crates know nothing about Bevy; engine crates depend on format crates, not the other way round. This is the modding seam — a third party writing a mod targets **format crates + asset plugin**, not gameplay internals.

---

## Component Responsibilities

| Component | Crate | Responsibility | Key types |
|-----------|-------|----------------|-----------|
| Install detector | `wox-install` | Locate GOG/CD install, validate files exist, expose paths | `WoxInstall`, `InstallDetectError` |
| Archive parser | `wox-archive` | Parse `.CC` container format; enumerate entries by hashed name | `CcArchive`, `CcEntry`, `CcError` |
| Map decoder | `wox-map` | Decode `MAZExxxx.DAT` (16×16 walls+surface), `.MOB` (monsters/objects), `.EVT` (events), `.HED` (tile good/bad hint) | `Map`, `Tile`, `Wall`, `Event`, `Mob` |
| Sprite decoder | `wox-sprite` | Decode `.SPR`, `.FWL`, `.SWL`, `.GND`, `.SKY`, `.OBJ`, `.MON` into raw indexed-color frames | `Sprite`, `Frame`, `Palette` |
| Text decoder | `wox-text` | Decode the Xeen text format into UTF-8 strings | `TextTable` |
| Asset plugin | `neex-assets` | Register `AssetLoader`s; expose typed handles; bootstrap archive load on startup | `CcLoaderPlugin`, `WoxMapLoader` |
| World | `neex-world` | Map entity, tile entities, player entity, tile-based movement system, `WorldState` resource | `MapRoot`, `TileCoord`, `Player`, `Facing` |
| Render | `neex-render` | 320×200 virtual canvas, integer-scaled, pixel-perfect; top-down tile draw for v1 | `PixelCanvas`, `TopDownViewPlugin` |
| Input | `neex-input` | Keyboard → semantic `MoveIntent`/`TurnIntent` events | `MoveIntent`, `TurnIntent` |
| Engine group | `neex-engine` | `PluginGroup` bundling all of the above for embeddable reuse | `NeexEnginePlugins` |
| App | `neex-app` | `main()`, CLI arg parsing (install path override), OS glue | — |

---

## Recommended Project Structure

```
land_of_neex/                           # workspace root
├── Cargo.toml                          # [workspace] with resolver = "2"
├── crates/
│   ├── wox-install/                    # no Bevy dep; pure std
│   │   └── src/lib.rs
│   ├── wox-archive/                    # .CC container parser
│   │   ├── src/lib.rs
│   │   ├── src/hash.rs                 # Xeen's name-hash algorithm
│   │   ├── src/toc.rs                  # table-of-contents parse
│   │   └── tests/xeen_cc.rs            # round-trip against fixtures
│   ├── wox-sprite/                     # sprite/FWL/SWL/GND/SKY decoders
│   ├── wox-map/                        # MAZE/MOB/EVT/HED decoders
│   │   ├── src/lib.rs
│   │   ├── src/tile.rs                 # Tile, Wall, Surface types
│   │   ├── src/events.rs               # event opcodes (data-only IR)
│   │   └── src/mob.rs
│   ├── wox-text/                       # text table decoder
│   ├── neex-assets/                    # Bevy AssetLoader wrappers
│   │   ├── src/lib.rs                  # plugin entry + app registration
│   │   ├── src/cc_loader.rs            # .cc → labeled sub-assets
│   │   ├── src/map_loader.rs           # .dat/.mob/.evt → WoxMap asset
│   │   └── src/sprite_loader.rs        # sprite family → Image
│   ├── neex-world/                     # ECS: map, tiles, player, movement
│   │   ├── src/lib.rs                  # plugin
│   │   ├── src/components.rs           # TileCoord, Facing, Player, …
│   │   ├── src/map.rs                  # MapRoot + tile spawn
│   │   ├── src/movement.rs             # movement system
│   │   └── src/events.rs               # Moved, Turned, EnteredTile
│   ├── neex-render/                    # camera, canvas, top-down draw
│   │   ├── src/lib.rs                  # plugin
│   │   ├── src/canvas.rs               # 320×200 render-to-texture
│   │   ├── src/upscale.rs              # integer-scaled output camera
│   │   └── src/top_down.rs             # v1 view (pre-3D)
│   ├── neex-input/                     # keyboard → intent events
│   │   └── src/lib.rs
│   └── neex-engine/                    # PluginGroup aggregator
│       └── src/lib.rs
├── app/
│   └── neex-app/                       # the binary
│       ├── Cargo.toml
│       └── src/main.rs
├── assets/                             # Bevy assets dir (intentionally tiny)
│   └── placeholder.png                 # until fonts/overlays ship
└── .planning/                          # GSD planning + research (existing)
```

### Structure Rationale

- **`crates/` for libraries, `app/` for the binary.** Clear split signals "libraries are reusable; the binary is glue." Matches conventions in Fyrox, Rerun, Tauri. Prevents accidentally depending on binary-only crates from libraries.
- **Format crates (`wox-*`) have zero Bevy dependency.** They take `&[u8]` in, return plain Rust structs out. Testable with `cargo test` in milliseconds. Usable from a CLI tool, a future editor, WASM, or a non-Bevy reimplementation. **This is the modding-seam foundation.**
- **`neex-assets` is the one-and-only bridge** between format-layer plain Rust and engine-layer ECS. Any future "load a mod pack" feature plugs in here — new `AssetLoader`s, new `AssetSource`s, new archive types.
- **`neex-world` splits into `components.rs` / `map.rs` / `movement.rs` / `events.rs`.** Components file is the data schema; the other three are logic. When the schema needs to stay modding-visible (see seam section), keeping it in one file makes that boundary legible.
- **`neex-engine` as a `PluginGroup`** lets downstream (tests, tooling, modders) say `NeexEnginePlugins` and get a running engine without `neex-app`.
- **`app/neex-app` is intentionally thin.** Calls `App::new().add_plugins((DefaultPlugins, NeexEnginePlugins)).run()` and that's close to it. Platform-specific stuff (window icon, cargo features for Linux-only deps) lives here.

---

## Bevy-Specific API Choices

### Asset Pipeline

**The `.CC` archive is NOT exploded at parse time; it is reified as a Bevy `Asset` with labeled sub-assets.** This uses the `LoadContext` labeled-asset API (same pattern as Bevy's built-in GLTF loader — a GLTF file yields `Scene0`, `Mesh0`, `Material0` handles from one load).

```rust
// In neex-assets/src/cc_loader.rs (sketch)
#[derive(Asset, TypePath)]
pub struct CcArchive {
    pub entries: Vec<CcEntryMeta>,  // names, sizes, types
}

pub struct CcLoader;

impl AssetLoader for CcLoader {
    type Asset = CcArchive;
    type Settings = ();
    type Error = CcLoadError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<CcArchive, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let archive = wox_archive::parse(&bytes)?;

        // explode into labeled sub-assets
        for entry in archive.entries() {
            match entry.kind() {
                EntryKind::Sprite => {
                    let image = wox_sprite::decode_to_image(entry.bytes())?;
                    load_context.add_labeled_asset(entry.label(), image);
                }
                EntryKind::Map => {
                    let map = wox_map::decode(entry.bytes())?;
                    load_context.add_labeled_asset(entry.label(), map.into());
                }
                EntryKind::Text => { /* ... */ }
                EntryKind::Sound => { /* ... */ }
                _ => {}
            }
        }

        Ok(CcArchive { entries: archive.metadata() })
    }

    fn extensions(&self) -> &[&str] { &["cc"] }
}
```

Downstream code loads `XEEN.CC#MAZE0001.DAT` and gets a `Handle<WoxMap>`. The archive container is incidental; gameplay sees typed handles.

**Why this shape, not alternatives:**

| Alternative | Why rejected |
|-------------|--------------|
| Parse `.CC` once into `Vec<u8>` map of entries, store as a giant `Resource` | Defeats Bevy's dependency tracking, hot-reload, and `AssetServer`. Would re-invent a worse `Assets<T>`. |
| Extract `.CC` entries to disk at startup, load from extracted dir | Works but adds a mutable side-effect and clutters user's filesystem. Wastes the labeled-asset API that exists for exactly this. |
| Custom `AssetReader` that makes `.CC` look like a virtual filesystem | Over-engineered for v1. Revisit if mod-pack archives need to override base archives. This is a Phase 3+ consideration. |

**Sprites become `Image`, not a custom `WoxSprite` type.** Indexed color + palette resolve to RGBA at decode time in `wox-sprite`; gameplay code sees `Handle<Image>` and can use every sprite the Bevy ecosystem offers (atlases, sprite sheets, render target uses). Palette-swap effects (Xeen dawn/dusk lighting) are deferred — when needed, add a second path that produces `WoxIndexedSprite` alongside the decoded `Image`.

**Maps do NOT become `Image` or any generic type.** They are a custom `WoxMap` asset because their structure (16×16 grid of tiles with wall bytes, events, mobs) is game-specific and the ECS spawn logic must consume rich structure, not pixels.

### Rendering: Pixel-Perfect 320×200

**Approach: render-to-texture, not sprite-by-sprite upscale.**

Two cameras, two `RenderLayers`:

1. **World camera** — orthographic, renders to an `Image` asset sized exactly 320×200. All game-world entities live on `RenderLayers::layer(0)`. One world unit = one VGA pixel. `ImagePlugin::default_nearest()` for nearest-neighbor sampling.
2. **Output camera** — renders the 320×200 image, scaled with integer factor to fit the window (letterboxed if aspect mismatches). Runs on `RenderLayers::layer(1)`. A system recomputes the scale on `WindowResized` events: `scale = min(window.w / 320, window.h / 200).floor().max(1)`.

```rust
// neex-render/src/canvas.rs (sketch)
#[derive(Resource)]
pub struct PixelCanvas {
    pub image: Handle<Image>,
    pub size: UVec2, // always (320, 200)
}

fn setup_canvas(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let size = Extent3d { width: 320, height: 200, depth_or_array_layers: 1 };
    let mut image = Image::new_fill(
        size,
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let handle = images.add(image);

    // world camera: renders to the 320×200 image
    commands.spawn((
        Camera2d,
        Camera { target: handle.clone().into(), ..default() },
        RenderLayers::layer(0),
    ));

    // output camera: renders the image, scaled to window
    commands.spawn((Camera2d, RenderLayers::layer(1)));
    commands.spawn((
        Sprite::from_image(handle.clone()),
        Transform::default(), // scale updated by fit_canvas_to_window
        RenderLayers::layer(1),
    ));

    commands.insert_resource(PixelCanvas { image: handle, size: UVec2::new(320, 200) });
}
```

**Why render-to-texture not sprite-upscale:**
- Future post-processing (palette cycling, CRT overlay, Phase 3 palette-swap lighting) attaches naturally — the 320×200 image is the pre-scale canvas.
- Sub-pixel camera scrolling stays clean; the canvas is always an integer grid, the output is always integer-scaled.
- `bevy_pixel_camera` / `bevy_pixcam` are fine for simple cases but add an external dep lagging Bevy by 1–2 versions. For a project targeting Bevy 0.18 and optimizing for the rendering pipeline's correctness, rolling the ~80 LOC ourselves is cheaper and avoids version pin.

### ECS Schema (v1)

**Resources (global state):**

```rust
#[derive(Resource)] pub struct WoxInstall { pub root: PathBuf, pub game: GameEdition /* Clouds | Dark */ }
#[derive(Resource)] pub struct CurrentMap { pub id: u16, pub handle: Handle<WoxMap> }
#[derive(Resource)] pub struct PixelCanvas { pub image: Handle<Image>, pub size: UVec2 }
#[derive(Resource)] pub struct PaletteTable { pub handle: Handle<Palette> }
```

**Components (entity state):**

```rust
#[derive(Component)] pub struct MapRoot;                          // entity that owns the tile grid
#[derive(Component, Copy, Clone, Eq, PartialEq, Hash)]
pub struct TileCoord { pub x: u8, pub y: u8 }                     // 0..16 each
#[derive(Component)] pub struct Tile {                            // one per grid cell
    pub surface: SurfaceKind,
    pub walls: WallSides,                                         // N/E/S/W wall IDs
    pub seen: bool,
    pub stepped: bool,
}
#[derive(Component)] pub struct Player;
#[derive(Component, Copy, Clone, Eq, PartialEq)]
pub enum Facing { North, East, South, West }
#[derive(Component)] pub struct WorldCamera;                      // the 320×200 camera
#[derive(Component)] pub struct OutputCamera;                     // the scale-to-window camera
#[derive(Component)] pub struct Mob { pub kind: u16, pub face: Facing }
#[derive(Component)] pub struct MapObject { pub kind: u16 }
```

**Events:**

```rust
#[derive(Event)] pub struct MoveIntent(pub RelativeDir /* Forward|Back|StrafeL|StrafeR */);
#[derive(Event)] pub struct TurnIntent(pub TurnDir /* Left|Right */);
#[derive(Event)] pub struct Moved   { pub from: TileCoord, pub to: TileCoord }
#[derive(Event)] pub struct Turned  { pub facing: Facing }
#[derive(Event)] pub struct EnteredTile { pub tile: TileCoord }   // feeds future event-script runner
```

**States:**

```rust
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState { #[default] Booting, DetectingInstall, LoadingArchives, InMap, Error }
```

**Schema-preservation promise:** these names + shapes MUST NOT be broken by Phase 2. Combat adds `Party`/`Character` entities (separate from `Player`), NPCs add a `Npc` marker alongside `Mob`, and event scripts add `EventScriptHandle` — none of that forces changes to `TileCoord`, `Tile`, `Facing`, or the intent/result event pair. That invariant is worth enforcing in reviews.

### Plugin Composition

```rust
// neex-engine/src/lib.rs
use bevy::{app::PluginGroupBuilder, prelude::*};

pub struct NeexEnginePlugins;

impl PluginGroup for NeexEnginePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(neex_assets::NeexAssetsPlugin)
            .add(neex_render::NeexRenderPlugin)
            .add(neex_input::NeexInputPlugin)
            .add(neex_world::NeexWorldPlugin)
    }
}
```

Each plugin registers its own resources, events, and systems. No cross-plugin `pub use` — they communicate via events and the ECS schema in `neex-world`.

---

## Data Representation for Tiles and Walls

The Xeen map format fits this shape (from Xeen Wiki `MAZExxxx.DAT` reference):
- 2-byte map ID
- 4 × 2-byte border neighbor IDs (N/E/S/W)
- 16×16 wall-data array (each byte = 4 × 4-bit nibbles → one wall ID per side)
- 16-byte indirect surface lookup table
- 32 bytes "seen" bitmap (16×16 bits)
- 32 bytes "stepped" bitmap (16×16 bits)
- Plus separate `.MOB` (mobs/objects), `.EVT` (event scripts), `.HED` (tile mood hints)

**Internal representation (in `wox-map`, plain Rust):**

```rust
pub struct Map {
    pub id: u16,
    pub neighbors: [Option<u16>; 4],            // N E S W
    pub tiles: [[MapTile; 16]; 16],             // struct-of-arrays alternative considered
    pub mobs: Vec<MobEntry>,                    // from .MOB
    pub objects: Vec<ObjectEntry>,              // from .MOB
    pub events: EventTable,                     // from .EVT, IR-parsed
    pub hed: HeadHints,                         // from .HED (per-tile good/bad/neutral)
}

pub struct MapTile {
    pub walls: [WallId; 4],                     // one per side, indexes into FWL/SWL
    pub surface: SurfaceKind,
    pub seen: bool,
    pub stepped: bool,
}

pub type WallId = u8; // 0 = open, nonzero = wall type in env set
```

**In the ECS (`neex-world`):**
The `MapRoot` entity owns 256 children, each with `TileCoord` + `Tile` component. This is a deliberate choice over keeping the grid as one `Resource`:

- **Why per-tile entities:** scripting/modding will need stable identity per tile (a script mutates "the tile at (3,5)"), Bevy's `Changed<Tile>` filter works naturally, and tile-local children (mobs, effects, decals) become Bevy parent/child relationships.
- **Performance cost:** 256 entities per map is nothing for Bevy. Even a combined 10k-tile overworld is fine.
- **Struct-of-arrays tile grid considered and rejected for v1:** it's faster for batch wall raycasts, but Xeen doesn't raycast and the modding-seam cost (scripts can't target a "tile entity") is too high.

**`MapRoot` keeps the non-tile data as its own components:**

```rust
commands.spawn((
    MapRoot,
    MapId(map.id),
    Neighbors(map.neighbors),
    EventTable(map.events),   // event scripts live WITH the map, not in each tile
    HeadHints(map.hed),
)).with_children(|parent| {
    for y in 0..16 {
        for x in 0..16 {
            parent.spawn((TileCoord { x, y }, Tile::from(map.tiles[y][x])));
        }
    }
});
```

**Events (the per-tile trigger scripts) live on `MapRoot`, keyed by `TileCoord`.** They are not copied into every tile entity because most tiles have no event. A `HashMap<TileCoord, EventScript>` inside an `EventTable` resource (or component on `MapRoot`) is the right density. A Phase 2 system handles `EnteredTile` → lookup → dispatch.

---

## Coordinate System and Grid Design

**Xeen convention:** (0,0) is bottom-left; x increases east, y increases north. The party stands *on* a tile (not between tiles) and faces one of N/E/S/W.

**Bevy world space:**
- 1 world unit = 1 VGA pixel = 1 tile cell for grid purposes
- Per-tile world-space size (v1, top-down debug view): choose e.g. 16×16 world units per tile → the full 16×16 map = 256×256 world units, which fits inside the 320×200 canvas with margin (plenty of room for HUD later)
- Tile (x,y) maps to world (`x * 16.0 + 8.0`, `y * 16.0 + 8.0`) — center-based
- **Y is NOT flipped in rendering.** Bevy Y-up matches Xeen's bottom-left origin. This is a happy coincidence; lean into it rather than fighting with a transform.
- Z-axis reserved for sprite layering: walls at different depths in the future 3D view need stable z-ordering

**Helper type in `neex-world`:**

```rust
pub const TILE_SIZE: f32 = 16.0;
impl TileCoord {
    pub fn to_world(self) -> Vec2 {
        Vec2::new(self.x as f32 * TILE_SIZE + TILE_SIZE / 2.0,
                  self.y as f32 * TILE_SIZE + TILE_SIZE / 2.0)
    }
    pub fn step(self, facing: Facing) -> Option<Self> {
        let (dx, dy) = facing.delta();
        let nx = self.x as i16 + dx;
        let ny = self.y as i16 + dy;
        if (0..16).contains(&nx) && (0..16).contains(&ny) {
            Some(TileCoord { x: nx as u8, y: ny as u8 })
        } else { None }
    }
}
```

**Border-crossing stays out of v1.** When `step()` returns `None`, v1 simply rejects the movement. Phase 2 replaces that rejection with a map-swap triggered by the neighbor IDs stored on `MapRoot`.

---

## The Modding Seam

### Where the Boundary Sits

```
┌──────────────────────────────────────────────────────────────────┐
│  Engine code (Rust, compiled): neex-render, movement systems,    │
│  schedule ordering, ECS internals, Bevy App construction          │
│                              ▲                                    │
│       scripts NEVER touch ───┤ (ABI cliff; engine changes allowed)│
│                              │                                    │
│  Modding-safe surface (stable contract):                          │
│    • wox-map::Map + MapTile shape   (data schema)                 │
│    • wox-sprite::Sprite shape       (data schema)                 │
│    • Event script IR (opcodes, parameters)                        │
│    • Asset labels in .cc archives   (named addressability)        │
│    • MoveIntent/TurnIntent/EnteredTile events   (tick interface)  │
│                              ▲                                    │
│       scripts CAN read/write ┤                                    │
│                              │                                    │
│  Mod packs (future): extra .cc archives, override maps, scripts   │
└──────────────────────────────────────────────────────────────────┘
```

A mod — data or scripted — only ever touches:
1. The **format schema** in `wox-map`, `wox-sprite`, `wox-text`. If we rename `Tile.walls` to `Tile.wall_ids` in a point release, every mod breaks.
2. The **event IR**, i.e. the decoded opcode list per tile. Scripts read triggers, issue intents, read tile state. They do NOT reach into Bevy schedules or rewire systems.
3. **Asset labels** (`XEEN.CC#MAZE0001.DAT`). Mod archives shadow these by layering a second `AssetSource` — standard Bevy pattern.
4. The **intent/event contract** (`MoveIntent` in, `EnteredTile` out). Scripts hook `EnteredTile`, not `movement_system::step_player`.

### What v1 Cannot Skip (Load-Bearing for Modding)

| Must be in v1 | Reason | Cost to skip then retrofit |
|---------------|--------|----------------------------|
| Workspace split format vs engine crates | Format schema is the PRIMARY modding surface; can't harden it if it's intertwined with Bevy types | 2–4 weeks of extraction later, plus breaking every caller |
| `AssetLoader` with labeled sub-assets | The "load a mod archive" UX is: drop a `.cc` into a mods folder, it registers handles with the same label scheme. Requires labels exist from day one. | Rework of every asset-consuming system |
| Events as data IR, not direct function calls | A scripting layer needs opcode-level decoding *even if v1 just ignores the decoded events*. If v1 hardcodes "when tile 3,5 is entered, print X," scripts can't hook in. | Total rewrite of the event runtime |
| Per-tile entities, not a flat tile grid resource | Scripts address tiles by identity; hot-reload + change detection depend on entity stability | Every script path would need rewriting |
| Stable schema for `Tile`, `TileCoord`, `Facing`, `MapRoot` | These are the schema scripts will reference. Changing them breaks mods. | Versioning system + compat layer |

### What v1 CAN Skip (Preserving the Seam)

| Can defer | Why it's safe |
|-----------|---------------|
| Actual script runtime (Rhai/mlua) | The seam is the IR + event contract. Adding an interpreter later plugs into existing events. |
| Event-opcode execution | `.EVT` just needs to decode into the IR; v1 ignores the IR, prints "[event on this tile]" to stderr. |
| Mod archive layering / `AssetSource` overrides | Standard Bevy API, adds cleanly when needed. |
| Save file format including mod state | No saves in v1 at all. |
| The full 3D view | Schema already carries wall IDs per side — Phase 2 adds a `FirstPersonViewPlugin` that reads the same ECS. |
| Combat / NPCs / quests | `MapRoot` children grow (already multi-component); no schema breakage. |

**Scripting language choice is deferred.** `bevy_mod_scripting` supports Rhai + Lua + Rune, but v1 does not need any of them. When the decision comes: Rhai for simpler embed-and-hot-reload semantics, mlua for ecosystem and performance. Both will plug into the event IR without changing the schema.

---

## Data Flow

### Startup Flow

```
app::main
    ↓
App::new().add_plugins((DefaultPlugins, NeexEnginePlugins))
    ↓
AppState::Booting → startup systems
    ↓
detect_install ─────────────────────────────────────→ WoxInstall resource
    ↓ (on success)
AppState::DetectingInstall → LoadingArchives
    ↓
asset_server.load::<CcArchive>("XEEN.CC")  ────────→ handle stored in BootHandles
    ↓
wait_for_archive_loaded() (system, polls AssetEvent<CcArchive>::Added)
    ↓
load_initial_map() ─→ asset_server.load("XEEN.CC#MAZE0001.DAT")
    ↓
wait_for_map_loaded()
    ↓
spawn_map_world: reads WoxMap asset, spawns MapRoot + 256 Tile entities
    ↓
AppState::InMap → gameplay systems run
```

### Input → Movement Flow (in-map)

```
keyboard_input (Update)
    ↓ emits
MoveIntent / TurnIntent events
    ↓ read by
movement_system (Update, .after(input_system))
    ↓ reads current Player entity's (TileCoord, Facing)
    ↓ calls tile.step(facing) to candidate next tile
    ↓ checks walls on current tile for passability
    ↓ if OK: updates (TileCoord, Facing) on Player entity
    ↓ emits
Moved / Turned / EnteredTile events
    ↓ read by
camera_follow_system (syncs WorldCamera.translation to Player.TileCoord.to_world())
    ↓
render_top_down (draws Tile entities via sprites)
    ↓
output_camera renders PixelCanvas image, integer-scaled to window
```

### Asset Reload Flow (v1 nice-to-have, modding-critical)

```
AssetEvent<WoxMap>::Modified  (fires on file change if --features bevy/file_watcher)
    ↓
CurrentMap handle stays the same (Bevy handles refcounting)
    ↓
on_map_reload system: despawn MapRoot children, re-spawn from new WoxMap data
    ↓
Player.TileCoord is preserved (same entity)
```

---

## Phased Build Order (the DAG)

v1 builds in these phases. Edges = hard dependencies; siblings can be parallelized by a single dev via short-context-switches, but the DAG prevents skipping.

```
                  ┌─────────────────────────────────┐
                  │ P1. workspace skeleton          │
                  │ crates + CI + lint + .editorconfig│
                  └──────────────────┬──────────────┘
                                     │
         ┌───────────────────────────┼────────────────────────────┐
         ▼                           ▼                            ▼
┌──────────────────┐    ┌──────────────────────┐    ┌──────────────────────┐
│ P2a. wox-install │    │ P2b. wox-archive     │    │ P2c. bevy_app boot   │
│  detect GOG/CD,  │    │  .CC parser,         │    │  empty App that runs,│
│  validate files  │    │  hash, TOC, entry    │    │  displays window     │
│                  │    │  extraction + tests  │    │                      │
└────────┬─────────┘    └───────────┬──────────┘    └──────────┬───────────┘
         │                          │                          │
         └────────────┬─────────────┘                          │
                      ▼                                        │
           ┌─────────────────────────┐                         │
           │ P3. wox-sprite decoder  │                         │
           │  sprite frames → RGBA   │                         │
           │  palette handling       │                         │
           │  (fixture-tested)       │                         │
           └───────────┬─────────────┘                         │
                       │                                       │
                       ▼                                       │
           ┌─────────────────────────┐                         │
           │ P4. wox-map decoder     │                         │
           │  MAZE.DAT + .MOB + .EVT │                         │
           │  + .HED → Map struct    │                         │
           │  events decoded as IR   │                         │
           │  (not executed)         │                         │
           └───────────┬─────────────┘                         │
                       │                                       │
                       └──────────┬────────────────────────────┘
                                  ▼
                   ┌───────────────────────────┐
                   │ P5. neex-assets plugin    │
                   │  AssetLoader<CcArchive>   │
                   │  labeled sub-assets       │
                   │  AssetLoader<WoxMap>      │
                   │  load XEEN.CC at startup  │
                   └─────────────┬─────────────┘
                                 │
                 ┌───────────────┼──────────────┐
                 ▼                              ▼
    ┌────────────────────────┐     ┌───────────────────────┐
    │ P6a. neex-render       │     │ P6b. neex-world       │
    │  320×200 canvas,       │     │  spawn MapRoot + 256  │
    │  integer-scale output, │     │  Tile entities from   │
    │  nearest filter        │     │  WoxMap asset         │
    └────────┬───────────────┘     └───────────┬───────────┘
             │                                 │
             └─────────────┬───────────────────┘
                           ▼
              ┌──────────────────────────┐
              │ P7. top-down debug view  │
              │  draw Tile surfaces as   │
              │  sprites on canvas       │
              │  ("you can see the map") │
              └────────────┬─────────────┘
                           │
                           ▼
              ┌──────────────────────────┐
              │ P8. neex-input + movement│
              │  keyboard → intents      │
              │  movement system         │
              │  wall-collision check    │
              │  camera follow           │
              │  ("you can walk")        │  ◀── v1.0 SHIPS HERE
              └──────────────────────────┘
```

**Parallelization notes:**
- P2a/P2b/P2c can all start on day one. Install detection is trivial, archive parser is the longest pole, `App::new` window is an hour.
- P3 can begin the moment P2b has the "list entries + extract raw bytes" API; sprite decoding doesn't need full archive support.
- P6a (render) and P6b (world-spawn) are genuinely independent: render can build the canvas with placeholder sprites; world can spawn tiles rendered as colored squares against a test camera. They merge at P7.

**Critical path:** P1 → P2b → P3 → P4 → P5 → P6b → P7 → P8. That's the "if any one slips, v1 slips" chain. Archive parser (P2b) and map decoder (P4) are the longest poles — budget RE time accordingly.

**Where research flags live (for roadmapper):**
- **P2b — `.CC` hash algorithm.** Two published variants exist; need to verify which Xeen uses by matching against GOG install fixtures.
- **P3 — Sprite format edge cases.** Transparency encoding and palette variants (ground vs wall vs monster) may diverge; allow a fixture-driven test suite up front.
- **P4 — Event IR design.** The opcode set for `.EVT` must be complete enough to round-trip every event in the chosen v1 map, even though v1 does not execute them. This is the opcode-freezing moment for the modding seam.
- **P6a — Integer-scaled output sizing.** Bevy 0.18 removed some deprecated scaling APIs; verify `ScalingMode::WindowSize(f32)` semantics haven't shifted.

---

## Architectural Patterns

### Pattern 1: Format Crate + Asset Plugin Bridge

**What:** A `wox-<format>` crate exposes pure-Rust decoders (`fn decode(&[u8]) -> Result<T, E>`). A `neex-assets` submodule wraps it in an `AssetLoader`.

**When to use:** Every file format in the WoX data set.

**Trade-offs:**
- Pro: Format crate is unit-testable in milliseconds, reusable outside Bevy, safe to publish to crates.io for the modding community.
- Pro: Asset plugin is a thin adapter — fixing a decoding bug doesn't touch Bevy integration.
- Con: Double the file count. Mitigated by one-file-per-format libraries (most `wox-*` crates are sub-500 LOC).

### Pattern 2: Intent → Result Event Pair

**What:** Input produces `MoveIntent`; movement system decides acceptance and produces `Moved` or nothing. Never `keyboard_input → direct mutation of Transform`.

**When to use:** Every player action that a script might want to hook or reject.

**Trade-offs:**
- Pro: Scripting layer can read `MoveIntent` and veto it, or observe `Moved` and react — both are testable contracts.
- Pro: Input-binding changes (keyboard → mouse → gamepad) don't ripple into movement code.
- Con: Two events per action instead of one field mutation. Negligible runtime cost.

### Pattern 3: Labeled Sub-Asset Expansion

**What:** The container (`.CC`) is the load target; its contents become handles via `load_context.add_labeled_asset()`.

**When to use:** Any container format where downstream code wants typed handles to inner resources.

**Trade-offs:**
- Pro: Clients get `Handle<Image>` / `Handle<WoxMap>` directly; Bevy tracks dependencies and refcounting.
- Pro: Mod archives plug in identically — different source file, same label scheme.
- Con: One archive parse produces many allocations up front. For Xeen this is fine (MB not GB).

### Pattern 4: Per-Tile Entities with Map-Level Resources

**What:** Each of the 256 tiles is an entity with `TileCoord` + `Tile`. Map-scoped data (events, neighbors, head hints) lives on the `MapRoot` parent as components.

**When to use:** Grid games where tiles have scriptable identity.

**Trade-offs:**
- Pro: Scripts target `TileCoord(3,5)` and get a stable ECS reference.
- Pro: Change detection (`Changed<Tile>`) works per tile.
- Con: 256 entities where a struct-of-arrays could be one allocation. Xeen's tile count is tiny; not a concern.

---

## Anti-Patterns

### Anti-Pattern 1: Collapsing format crates into the engine

**What people do:** Put MAZE decoding inside `neex-world/src/map_load.rs` as an `impl` block.
**Why it's wrong:** Format code and ECS code now share a lifetime; the format can't be tested, published, or reused without pulling in Bevy; modding community has no surface to target.
**Do this instead:** Format crates live alone, produce pure-Rust structs, and the engine adapts them at the `AssetLoader` boundary.

### Anti-Pattern 2: Storing archive bytes in a `Resource`

**What people do:** Parse `.CC` once, stash `HashMap<String, Vec<u8>>` in a resource, read bytes ad-hoc from systems.
**Why it's wrong:** Defeats asset hot-reload, defeats dependency tracking, forces every consuming system to re-decode on each access, and creates a parallel "which bytes are loaded?" truth next to Bevy's `Assets<T>`.
**Do this instead:** `AssetLoader<CcArchive>` with labeled sub-assets; gameplay code consumes typed handles.

### Anti-Pattern 3: Struct-of-arrays tile grid as a resource

**What people do:** One `Resource` containing `tiles: [[Tile; 16]; 16]`, with all tile logic a system reading the resource.
**Why it's wrong:** Sounds performant but (a) performance isn't the bottleneck, (b) scripts can't target individual tiles as entities, (c) `Changed<Tile>` doesn't work, (d) child entities (mobs on a tile) have no parent to attach to.
**Do this instead:** `MapRoot` with 256 tile children. Cheap at Xeen scale; preserves identity.

### Anti-Pattern 4: Direct `Transform` mutation from input

**What people do:** `Update` system reads keyboard, mutates `Transform` directly.
**Why it's wrong:** No scripting hook point; input-binding changes ripple everywhere; testability collapses; wall-collision logic has nowhere natural to live.
**Do this instead:** `MoveIntent` event; dedicated movement system. Scripts can observe/veto.

### Anti-Pattern 5: Bundling assets, "for convenience during development"

**What people do:** Copy `XEEN.CC` into `assets/` and commit. It's faster to iterate on!
**Why it's wrong:** Copyright. First external contributor pulling the repo inherits the violation. Gets the project flagged on GitHub.
**Do this instead:** `wox-install` detects the install path; `AssetSource` is configured to point there. Ship test fixtures that are either tiny hand-crafted files or derived data (hashes, structural summaries) — never extracted art or text.

### Anti-Pattern 6: Executing events directly from `.EVT` bytes

**What people do:** Skip the IR, implement an "event runtime" that reads bytes inline and calls game functions.
**Why it's wrong:** Every opcode is now entangled with engine internals; scripts can't hook in; the format is no longer a pure data contract.
**Do this instead:** `wox-map` decodes `.EVT` into an opcode IR (`Vec<EventOp>`). v1 can stub execution. Phase 2 writes an interpreter over the IR. Phase 3 scripting runtime consumes the same IR.

---

## Integration Points

### External / Filesystem

| Source | Access pattern | Notes |
|--------|----------------|-------|
| User's WoX install | `wox-install` resolves path, `AssetSource` points to it, `AssetServer` loads archives | NEVER copy out; only read in place. Config precedence: CLI flag → env var → XDG-config → auto-detect. |
| `$XDG_CONFIG_HOME/neex/config.toml` | serde-ron or toml in `neex-app` | Stores install path override, later key bindings, window size. |
| Mod archives (Phase 3+) | Second `AssetSource`, layered over base | Naming convention: same labels override base. |

### Internal Boundaries

| Boundary | Communication | Notes |
|----------|---------------|-------|
| `wox-*` ↔ `neex-assets` | Function calls + `AssetLoader` trait | The ONE place that knows both Bevy and formats. Keep it thin. |
| `neex-assets` ↔ `neex-world` | Typed `Handle<WoxMap>` + ECS resources | World does NOT re-parse archives; it reads decoded assets. |
| `neex-world` ↔ `neex-render` | ECS components + events | Render never mutates world state; world never touches GPU. |
| `neex-input` ↔ `neex-world` | Intent events | One-way. Input never reads game state directly. |
| `neex-world` ↔ future scripting | Event IR + intent/result events | Scripting subscribes to events, emits intents. Does NOT call systems. |

---

## Scaling Considerations (game scale, not user scale)

Xeen's total game world is roughly 60 maps × 256 tiles ≈ 15k tiles, plus assets. This is *tiny* by modern game standards, so "scaling" here means scope-growth, not load.

| Scope growth | Architecture adjustment |
|--------------|-------------------------|
| v1 → Phase 2 (adjacent maps, border crossing) | Keep `MapRoot` as one at a time; swap child set on border crossing. No architectural change. |
| Phase 2 → 3D first-person view | Add `neex-render-3d` module; subscribe to same tile entities; compose FWL/SWL sprites at draw distances 0-3. No schema change. |
| Phase 3 → combat, NPCs, inventory | Add entity kinds (`Character`, `Npc`, `Item`) as siblings of `Player`. No `Tile` schema change. |
| Phase 4 → save/load | Derive-`Reflect` on components, use `bevy_scene` or custom serde over components. `TileCoord`/`Facing` already trivially serializable. |
| Phase 5+ → scripting | Plug a runtime onto the `EventTable` IR + intent/result events. No engine rewiring. |
| Phase 6+ → mod archive layering | `AssetSource` override; label collisions = mod wins. Standard Bevy. |

**First thing that will actually break under scope growth:** the v1 top-down render. It was always a stepping stone; Phase 2's 3D view is a full rewrite of `neex-render`, and that's fine — by design the render crate is the one that is allowed to be rewritten. Schema/format/assets/world stay stable across that rewrite.

---

## Sources

- [Bevy 0.18 Release (2026-01-13)](https://bevy.org/news/bevy-0-18/) — current stable, assumed version
- [Bevy `AssetLoader` trait](https://docs.rs/bevy/latest/bevy/asset/trait.AssetLoader.html) — Context7 HIGH confidence
- [Bevy `LoadContext` labeled assets](https://docs.rs/bevy/latest/bevy/asset/struct.LoadContext.html) — Context7 HIGH confidence
- [Bevy Custom Asset example](https://bevy.org/examples/assets/custom-asset/) — HIGH confidence
- [Unofficial Bevy Cheat Book — 2D Camera](https://bevy-cheatbook.github.io/2d/camera.html) — Context7 HIGH confidence on `ScalingMode`, nearest-neighbor
- [Unofficial Bevy Cheat Book — Plugins](https://bevy-cheatbook.github.io/programming/plugins) — `PluginGroup` pattern
- [Unofficial Bevy Cheat Book — States](https://bevy-cheatbook.github.io/programming/states) — `AppState` pattern
- [Xeen Wiki — MAZExxxx.DAT](https://xeen.fandom.com/wiki/MAZExxxx.DAT_File_Format) — MEDIUM (community wiki, not verified against bytes yet)
- [Xeen Wiki — MAZExxxx.MOB](https://xeen.fandom.com/wiki/MAZExxxx.MOB_File_Format) — MEDIUM
- [Xeen Wiki — Event Scripting](https://xeen.fandom.com/wiki/Event_Scripting) — MEDIUM
- [Xeen Wiki — Sprite File Format](https://xeen.fandom.com/wiki/Sprite_File_Format) — MEDIUM
- [Xeen Wiki — Environment Set (FWL/SWL context)](https://xeen.fandom.com/wiki/Environment_Set) — MEDIUM
- [XeenTools (HiPhish)](https://github.com/HiPhish/XeenTools) — MEDIUM, inventory of supported formats
- [OpenXeen (busyDuckman)](https://github.com/busyDuckman/OpenXeen) — MEDIUM, format-reference only (Java; clean-room boundary)
- [`bevy_mod_scripting`](https://github.com/makspll/bevy_mod_scripting) — deferred-phase reference (Rhai/Lua/Rune)
- [`bevy_pixel_camera` (drakmaniso)](https://github.com/drakmaniso/bevy_pixel_camera) — pattern reference; not recommended as dep (lagging Bevy version)
- [`bevy_ecs_tilemap`](https://github.com/StarArawn/bevy_ecs_tilemap) — evaluated, NOT recommended for v1 (rendering model assumes many-tile scrolling, doesn't fit Xeen's fixed 16×16 + future 3D view)
- Cargo workspaces — [The Rust Book Ch. 14.3](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)

---

*Architecture research for: Land of Neex v1.0*
*Researched: 2026-04-16*
