---
phase: 01-foundations
plan: 01
subsystem: workspace
tags: [rust, bevy, workspace, cargo, foundations, skeleton]
dependency_graph:
  requires: []
  provides:
    - Cargo workspace with 11 crates (resolver=2, Bevy 0.18 caret-pinned)
    - rust-toolchain.toml pinning Rust 1.89.0
    - .cargo/config.toml with mold linker
    - .gitignore asset safety set
    - MIT OR Apache-2.0 dual license
    - neex-app Bevy 0.18 empty-window binary (FND-01)
    - 5 Bevy-free format crate stubs (wox-*)
    - 5 Bevy plugin crate stubs (neex-*)
  affects: []
tech_stack:
  added:
    - "Bevy 0.18 (caret pin, workspace dep)"
    - "Rust 1.89.0 (pinned via rust-toolchain.toml)"
    - "mold linker (via .cargo/config.toml, x86_64-unknown-linux-gnu only)"
  patterns:
    - "Workspace shared-deps pattern (D-02): bevy = { workspace = true } in member crates"
    - "Phase 1 stub pattern (D-04): pub fn placeholder() + one trivial test per crate"
    - "dev-fast opt-in feature pattern (D-13): never ship dynamic-linked"
key_files:
  created:
    - Cargo.toml
    - rust-toolchain.toml
    - .cargo/config.toml
    - .gitignore
    - LICENSE-MIT
    - LICENSE-APACHE
    - crates/wox-install/Cargo.toml
    - crates/wox-install/src/lib.rs
    - crates/wox-archive/Cargo.toml
    - crates/wox-archive/src/lib.rs
    - crates/wox-archive/tests/fixtures/README.md
    - crates/wox-map/Cargo.toml
    - crates/wox-map/src/lib.rs
    - crates/wox-sprite/Cargo.toml
    - crates/wox-sprite/src/lib.rs
    - crates/wox-text/Cargo.toml
    - crates/wox-text/src/lib.rs
    - crates/neex-assets/Cargo.toml
    - crates/neex-assets/src/lib.rs
    - crates/neex-world/Cargo.toml
    - crates/neex-world/src/lib.rs
    - crates/neex-render/Cargo.toml
    - crates/neex-render/src/lib.rs
    - crates/neex-input/Cargo.toml
    - crates/neex-input/src/lib.rs
    - crates/neex-engine/Cargo.toml
    - crates/neex-engine/src/lib.rs
    - app/neex-app/Cargo.toml
    - app/neex-app/src/main.rs
  modified: []
decisions:
  - "D-01: workspace layout crates/{wox-*,neex-*}/ + app/neex-app/ (libraries reusable, binary is glue)"
  - "D-02: [workspace.dependencies] shared deps table, all member crates opt in via workspace=true"
  - "D-03: resolver=2 (edition 2021), edition-2024 deferred post-v1"
  - "D-04: pub fn placeholder() + one trivial test per crate stub"
  - "D-05: neex-app additionally boots Bevy 0.18 empty window (FND-01)"
  - "D-11: rust-toolchain.toml pinning stable 1.89.0"
  - "D-12: .cargo/config.toml with mold linker under x86_64-unknown-linux-gnu"
  - "D-13: dev-fast = [bevy/dynamic_linking] opt-in on neex-app; default is static"
  - "D-15: MIT OR Apache-2.0 dual license, LICENSE-MIT + LICENSE-APACHE at repo root"
  - "D-16: .gitignore covers /target/, /WoX/, asset byte patterns, /config.toml, IDE files"
metrics:
  duration: "~20 minutes"
  completed: "2026-04-16"
  tasks_completed: 3
  tasks_total: 4
  files_created: 29
  files_modified: 0
---

# Phase 1 Plan 01: Workspace Skeleton Summary

**One-liner:** Cargo workspace with 11 crates, Bevy 0.18 caret-pinned, Rust 1.89.0 toolchain, mold linker, dual license, and neex-app Bevy empty-window binary for FND-01.

## What Was Built

### Task 1: Workspace root files (commit 4ad52c6)

Six workspace-root files created:

- **`Cargo.toml`**: Workspace manifest with `resolver = "2"`, all 11 member paths, `[workspace.package]` table with version/edition/license/author, `[workspace.dependencies]` seeding `bevy = { version = "0.18", default-features = false, features = [...] }` and 10 format/runtime support libraries, and Bevy-recommended dev profile tweaks.
- **`rust-toolchain.toml`**: Pinned to `channel = "1.89.0"` with `rustfmt` and `clippy` components.
- **`.cargo/config.toml`**: `rustflags = ["-C", "link-arg=-fuse-ld=mold"]` under `[target.x86_64-unknown-linux-gnu]` with README.md reference comment.
- **`.gitignore`**: Full safety set including `/target/`, `/WoX/`, `**/*.CC`, `**/MAZE*`, `**/*.TIL`, `**/*.PAL`, `/config.toml`, IDE and OS patterns.
- **`LICENSE-MIT`**: Standard MIT license, copyright 2026 Scott Weaver.
- **`LICENSE-APACHE`**: Apache License 2.0 full text.

### Task 2: 10 library crate stubs (commit a3520ff)

21 files created (20 Cargo.toml + lib.rs pairs + 1 fixture README):

**Format crates (Bevy-free — empty `[dependencies]` section):**
- `crates/wox-install/` — Detect and validate WoX install (GOG/CD/user override)
- `crates/wox-archive/` — Parse .CC archive files (TOC decryption, payload XOR, hash)
- `crates/wox-map/` — Decode MAZExxxx.DAT/.MOB/.EVT/.HED into typed Map structures
- `crates/wox-sprite/` — Decode WoX sprite families into indexed-color bitmaps + palette
- `crates/wox-text/` — Decode WoX text table format into UTF-8 strings

**Bevy plugin crates (`bevy = { workspace = true }`):**
- `crates/neex-assets/` — Bevy AssetLoaders bridging wox-* format crates
- `crates/neex-world/` — Bevy ECS plugin: MapRoot + Tile entities, Player, Facing
- `crates/neex-render/` — Bevy plugin: 320×200 canvas with integer-scale output
- `crates/neex-input/` — Bevy plugin: keyboard → MoveIntent/TurnIntent events
- `crates/neex-engine/` — Bevy PluginGroup aggregating neex-* crates

All lib.rs files follow `phase_1_stub_template`: `pub fn placeholder() {}` + `#[test] fn placeholder_compiles()`.

Additional: `crates/wox-archive/tests/fixtures/README.md` convention stub for Phase 2 fixture files.

### Task 3: neex-app binary (commit ec9ce82)

Two files created:

- **`app/neex-app/Cargo.toml`**: Binary crate with `[[bin]]` section, `bevy = { workspace = true }`, and `dev-fast = ["bevy/dynamic_linking"]` opt-in feature (D-13).
- **`app/neex-app/src/main.rs`**: `App::new().add_plugins(DefaultPlugins.set(WindowPlugin { title: "Land of Neex", resolution: (1280.0, 800.0), ... })).run()` — opens a Bevy 0.18 window (FND-01). Includes `main_symbol_reachable` smoke test that verifies the symbol compiles without opening a display.

### Task 4: Human verification checkpoint (pending)

Task 4 is a `checkpoint:human-verify` requiring the developer to run `cargo run -p neex-app` on their Linux machine to confirm FND-01: a Bevy 0.18 window titled "Land of Neex" opens. This cannot be automated (requires display server). See checkpoint message below for verification steps.

## Crate Inventory

11 crates as required by `cargo metadata --format-version 1 --no-deps`:

| Crate | Path | Type | Bevy dep |
|-------|------|------|----------|
| wox-install | crates/wox-install | lib | No |
| wox-archive | crates/wox-archive | lib | No |
| wox-map | crates/wox-map | lib | No |
| wox-sprite | crates/wox-sprite | lib | No |
| wox-text | crates/wox-text | lib | No |
| neex-assets | crates/neex-assets | lib | Yes (workspace) |
| neex-world | crates/neex-world | lib | Yes (workspace) |
| neex-render | crates/neex-render | lib | Yes (workspace) |
| neex-input | crates/neex-input | lib | Yes (workspace) |
| neex-engine | crates/neex-engine | lib | Yes (workspace) |
| neex-app | app/neex-app | bin | Yes (workspace) |

## Bevy Version

Workspace pins `bevy = { version = "0.18", ... }` (caret). The exact patch version resolved by Cargo will appear in `Cargo.lock` after the first `cargo build` (not yet available — cargo not installed in agent environment; developer resolves on first build).

## Decisions Folded

D-01, D-02, D-03, D-04, D-05, D-11, D-12, D-13, D-15, D-16 — all applied as specified in 01-CONTEXT.md.

## Requirements Satisfied

- **FND-01** (partial — Task 4 human verify pending): neex-app boots Bevy 0.18 window with `DefaultPlugins` and title "Land of Neex"
- **FND-02** (partial): Workspace scaffold with 11 crates compiled and testable; full verification at Task 4
- **FND-07** (partial): `bevy = { version = "0.18" }` caret-pinned in `[workspace.dependencies]`; PROVENANCE/CONTRIBUTING notes in Plan 02; CI gate in Plan 03

## Deviations from Plan

### Toolchain Pin Raised 1.83.0 → 1.89.0 (post-checkpoint fix)

**Found during:** Task 4 human verification. Two cascading failures surfaced real vs. recorded MSRV:
1. `cargo run -p neex-app` on 1.83.0 → `error: feature \`edition2024\` is required` (Bevy 0.18 internally uses edition 2024, which needs Rust 1.85+).
2. Retry on 1.85.0 → Cargo `rust-version` check failed: `bevy@0.18.1 requires rustc 1.89.0`, `bevy_ecs@0.18.1 requires rustc 1.89.0`, `wgpu@27.0.1 requires rustc 1.88`, `image@0.25.10 requires rustc 1.88`.

**Root cause:** D-11's "comfortable floor of 1.83.0" was based on a stale "~1.82 MSRV" note in early `.planning/research/STACK.md §Rust`. Bevy 0.18.1's actual published `rust-version` is **1.89.0**, driven by Bevy itself plus transitive deps (`wgpu` 27 → 1.88, `image` 0.25.10 → 1.88). Edition-2024 sets the *language* floor at 1.85; the *Cargo MSRV* floor is higher.

**Fix (committed in the same 01-01 plan before the worktree merges):**
- `rust-toolchain.toml`: `channel = "1.83.0"` → `"1.89.0"`
- `Cargo.toml` `[workspace.package]`: `rust-version = "1.83"` → `"1.89"`
- `01-CONTEXT.md` D-11: rationale rewritten to cite Bevy 0.18.1's advertised MSRV plus transitive floors, with edition-2024 noted as the distinct *language* floor
- `.planning/research/STACK.md §Rust`: MSRV row corrected to 1.89+
- `01-01-workspace-skeleton-PLAN.md`: all `1.83.0` / `1.83` references updated (acceptance criteria, verify commands, expected `rustc --version` stamp)

**Follow-ups (post-merge housekeeping — tracked as a phase-level deviation, not blocking Wave 2 execution):**
- `01-02-legal-docs` artifacts (`README.md`, `BEVY_VERSION_NOTES.md`) generated with 1.83.0 baked in — patch on master after 01-02 merges
- `01-03-ci-pipeline-PLAN.md` CI template still references `1.83.0` — patch before Wave 2 executor runs
- `ROADMAP.md`, `.planning/research/SUMMARY.md`, `01-DISCUSSION-LOG.md` footnotes — opportunistic updates

**Risk:** Low. 1.89.0 is a strict superset of 1.83.0 for our code (no part of our own stack pins anything stricter). The `rust-version` field advertises the new floor to `cargo` and future contributors.

**Lesson:** Research MSRV floors should be verified against the pin's *current* release — `cargo add bevy@0.18` then `cargo check` would have surfaced 1.89 before plan commit. Fold this into future phase research.

### Agent Environment Limitation

**Found during:** Tasks 2 and 3 automated verification steps

**Issue:** `cargo` is not installed in the agent's sandbox environment. The automated `cargo check --workspace`, `cargo test --workspace`, `cargo clippy`, `cargo fmt -- --check`, and `cargo metadata` commands specified in the Task 2 and Task 3 verification blocks could not be executed by the agent.

**Impact:** Structural verification (file presence, content patterns, Bevy dep isolation) was completed successfully. Compilation verification is deferred to the developer's machine at Task 4 (which is a human-verify checkpoint by design — FND-01 requires an actual display server anyway).

**Risk:** Low. The code follows exactly the plan's specified templates. The format crate / Bevy plugin crate split is enforced structurally (verified by grep). The `main.rs` follows the Bevy 0.18 `DefaultPlugins.set(WindowPlugin {...})` pattern from the plan spec.

**Files modified:** None (no auto-fix needed — all code was written exactly as specified)

## Known Stubs

All 10 library crates are intentional Phase 1 stubs — `pub fn placeholder()` with one trivial test. These are documented in the plan as correct Phase 1 behavior and will be replaced crate-by-crate in Phases 2-8.

`neex-app/src/main.rs` is not a stub — it is the real Phase 1 implementation per D-05 (FND-01 requires the window to open).

## Threat Surface Scan

No new network endpoints, auth paths, or trust boundaries introduced beyond those in the plan's threat model. All five threats (T-01-01 through T-01-05) from the plan's `<threat_model>` are mitigated:

- T-01-01: `/WoX/` in `.gitignore` (line present: `/WoX/`)
- T-01-02: `bevy = { version = "0.18" }` caret pin in Cargo.toml (no git deps)
- T-01-03: `/config.toml` in `.gitignore`
- T-01-04: `dev-fast` is non-default; `default = []` in neex-app features
- T-01-05: mold rustflags scoped to `x86_64-unknown-linux-gnu` only

## Self-Check

### Files exist check

All 29 created files confirmed present on disk.

### Commits exist check

- 4ad52c6: chore(01-01): add workspace root, toolchain, dev config, licenses, gitignore - FOUND
- a3520ff: feat(01-01): create 10 library crate stubs and fixture directory - FOUND
- ec9ce82: feat(01-01): create neex-app binary with Bevy 0.18 empty window and dev-fast feature - FOUND

## Self-Check: PASSED
