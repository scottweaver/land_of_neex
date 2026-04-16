---
phase: 01-foundations
plan: 01
type: execute
wave: 1
depends_on: []
files_modified:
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
autonomous: false
requirements: [FND-01, FND-02, FND-07]
tags: [rust, bevy, workspace, cargo, foundations]
must_haves:
  truths:
    - "`cargo run -p neex-app` from a fresh clone opens a blank Bevy 0.18 window on Linux"
    - "`cargo check --workspace --all-targets` passes cleanly"
    - "`cargo fmt --all -- --check` passes with zero diffs"
    - "`cargo clippy --workspace --all-targets -- -D warnings` passes with zero warnings"
    - "`cargo test --workspace` passes (each crate has one trivial passing test)"
    - "`cargo metadata --format-version 1` reports exactly the 11 named crates"
    - "Format crates (wox-*) have zero bevy dependency transitively"
    - "`neex-app --features dev-fast` uses Bevy dynamic_linking; default `cargo run -p neex-app` does not"
  artifacts:
    - path: "Cargo.toml"
      provides: "Workspace root with resolver=2, [workspace.dependencies] including bevy = \"0.18\""
      contains: "resolver = \"2\""
    - path: "rust-toolchain.toml"
      provides: "Pinned stable Rust 1.89.0"
      contains: "channel = \"1.89.0\""
    - path: ".cargo/config.toml"
      provides: "mold linker config for x86_64-unknown-linux-gnu"
      contains: "fuse-ld=mold"
    - path: ".gitignore"
      provides: "Repo hygiene covering target, WoX assets, IDE files, user config"
      contains: "/target/"
    - path: "LICENSE-MIT"
      provides: "MIT license text"
    - path: "LICENSE-APACHE"
      provides: "Apache-2.0 license text"
    - path: "app/neex-app/src/main.rs"
      provides: "Bevy 0.18 empty-window entrypoint (FND-01)"
      contains: "App::new"
    - path: "app/neex-app/Cargo.toml"
      provides: "neex-app binary crate manifest with dev-fast feature"
      contains: "dev-fast"
  key_links:
    - from: "app/neex-app/Cargo.toml"
      to: "Cargo.toml (workspace deps)"
      via: "bevy = { workspace = true }"
      pattern: "workspace\\s*=\\s*true"
    - from: "app/neex-app/src/main.rs"
      to: "bevy::prelude::*"
      via: "DefaultPlugins + App::run()"
      pattern: "DefaultPlugins"
    - from: ".cargo/config.toml"
      to: "README.md mold install section"
      via: "inline comment pointing to README"
      pattern: "mold"
---

<objective>
Establish the Cargo workspace skeleton, toolchain pinning, dev-ergonomics config, and dual-license files for Land of Neex. Create all 11 named crates (5 Bevy-free `wox-*` format crates + 6 `neex-*` Bevy plugin/app crates), each containing a minimal stub that compiles cleanly and passes one trivial test. The `neex-app` binary additionally boots a blank Bevy 0.18 window on Linux (FND-01).

Purpose: Establish the retrofit-expensive structural decisions (workspace split, Bevy pinning, shared deps table, repo hygiene) before any format-decoding code exists. Every downstream phase builds on this skeleton; getting the shape right here means later phases add real code without fighting prior guesses.

Output: A compilable, lintable, testable cargo workspace with 11 crates and a runnable empty-Bevy-window binary.
</objective>

<execution_context>
@$HOME/.claude/get-shit-done/workflows/execute-plan.md
@$HOME/.claude/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/PROJECT.md
@.planning/ROADMAP.md
@.planning/STATE.md
@.planning/REQUIREMENTS.md
@.planning/phases/01-foundations/01-CONTEXT.md
@.planning/research/STACK.md
@.planning/research/ARCHITECTURE.md
@.planning/research/PITFALLS.md

<interfaces>
<!-- Component responsibility reference (from ARCHITECTURE.md §Component Responsibilities). -->
<!-- These are the Phase 1 stub content framing — real implementation comes in later phases. -->

Format crates (Bevy-free, pure std/serde/binrw):
- wox-install: Locate GOG/CD install, validate files → Phase 2
- wox-archive: Parse .CC container, hash, TOC, entry extraction → Phase 2
- wox-map: MAZE/MOB/EVT/HED decoders → Phase 3
- wox-sprite: sprite/FWL/SWL/GND/SKY/OBJ/MON → indexed-color + palette resolve → Phase 3
- wox-text: text table decoder → Phase 3+

Bevy plugin crates (depend on bevy workspace dep):
- neex-assets: AssetLoaders, labeled sub-assets → Phase 4
- neex-world: MapRoot, 256 tile entities, Player, Facing → Phase 6
- neex-render: 320×200 canvas, integer-scale output → Phase 5
- neex-input: keyboard → MoveIntent/TurnIntent events → Phase 8
- neex-engine: PluginGroup aggregator → Phase 6+
- neex-app: main binary, CLI glue, empty Bevy window (Phase 1 only real code) → now
</interfaces>

<phase_1_stub_template>
<!-- Every library crate stub (all 11 except neex-app) follows this exact shape per D-04. -->

```rust
// crates/<crate-name>/src/lib.rs
//! <one-line purpose from Component Responsibilities, marked "stub — Phase X will add real code">

/// Phase 1 placeholder. Replaced in the phase that owns this crate's responsibility.
pub fn placeholder() {}

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder_compiles() {
        super::placeholder();
    }
}
```
</phase_1_stub_template>
</context>

<tasks>

<task type="auto" tdd="false">
  <name>Task 1: Create workspace root, toolchain, dev-ergonomics, licenses, and gitignore</name>
  <read_first>
    - .planning/phases/01-foundations/01-CONTEXT.md (D-01 through D-18 — authoritative decisions)
    - .planning/research/STACK.md (Bevy 0.18 feature list, workspace deps, mold config)
    - Cargo.toml (check if already exists; must be a NEW file)
    - .gitignore (check if already exists; must be a NEW file)
  </read_first>
  <files>Cargo.toml, rust-toolchain.toml, .cargo/config.toml, .gitignore, LICENSE-MIT, LICENSE-APACHE</files>
  <behavior>
    - `cargo metadata --format-version 1` succeeds from workspace root (even before crates exist — workspace manifest must be valid)
    - `cargo --version` run in workspace respects rust-toolchain.toml and reports 1.89.0
    - `.gitignore` prevents tracking of `WoX/`, `target/`, `config.toml` (user runtime config), and `*.CC` / `MAZE*` / `*.TIL` / `*.PAL` asset patterns
  </behavior>
  <action>
Create six files at the repository root, each with exact content specified below.

---

**File: `Cargo.toml`** (workspace root manifest, per D-01, D-02, D-03, D-15)

```toml
[workspace]
resolver = "2"
members = [
    "crates/wox-install",
    "crates/wox-archive",
    "crates/wox-map",
    "crates/wox-sprite",
    "crates/wox-text",
    "crates/neex-assets",
    "crates/neex-world",
    "crates/neex-render",
    "crates/neex-input",
    "crates/neex-engine",
    "app/neex-app",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.89"
license = "MIT OR Apache-2.0"
repository = "https://github.com/scottweaver/land_of_neex"
authors = ["Scott Weaver <scott.t.weaver@gmail.com>"]

[workspace.dependencies]
# Bevy pinned to caret 0.18 per D-02, FND-07, Pitfall 6 (version churn).
# Upgrade cadence: milestone boundaries only.
bevy = { version = "0.18", default-features = false, features = [
    "bevy_asset",
    "bevy_core_pipeline",
    "bevy_render",
    "bevy_sprite",
    "bevy_text",
    "bevy_ui",
    "bevy_winit",
    "bevy_window",
    "x11",
    "wayland",
    "multi_threaded",
    "tonemapping_luts",
] }

# Format + runtime support libraries (placeholder entries; crates that need them
# will opt in via `dep.workspace = true`. Phase 1 stubs do not pull these in.)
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

[profile.dev]
# Bevy's recommended dev profile tweak: optimize dependencies even in dev to
# keep iteration latency low. Zero risk in v1.
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

---

**File: `rust-toolchain.toml`** (per D-11)

```toml
[toolchain]
channel = "1.89.0"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

---

**File: `.cargo/config.toml`** (per D-12; comment references README per 01-CONTEXT.md Specific Ideas)

Make the parent directory first if it doesn't exist (you may need `mkdir -p .cargo`). Then:

```toml
# mold linker for fast Linux incremental builds.
# Requires `mold` on PATH — see README.md "Setting up mold" for install
# instructions (`sudo dnf install mold` / `apt install mold`) and fallback.
# If mold is not available, comment out the two lines below.
[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

---

**File: `.gitignore`** (per D-16 — full safety set including defense-in-depth asset patterns)

```gitignore
# Rust build artifacts
/target/
**/*.rs.bk
Cargo.lock.bak

# Developer's local WoX install (never commit game data — copyright + Pitfall 11)
/WoX/

# WoX asset bytes — defense-in-depth (FND-06 CI grep is the authoritative gate)
**/*.CC
**/*.cc
**/MAZE*
**/*.TIL
**/*.til
**/*.PAL
**/*.pal

# User-provided runtime config (may contain install paths or private overrides)
/config.toml

# IDE / editor
.idea/
.vscode/*
!.vscode/extensions.json

# OS
.DS_Store
Thumbs.db

# Debug / profiling output
perf.data*
flamegraph.svg
*.profraw
```

NOTE: `Cargo.lock` itself is NOT gitignored — for application workspaces, committing Cargo.lock is standard and matches Bevy's own practice.

---

**File: `LICENSE-MIT`** (standard Rust-ecosystem MIT boilerplate per D-15)

```
MIT License

Copyright (c) 2026 Scott Weaver

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

**File: `LICENSE-APACHE`** — fetch the canonical Apache-2.0 2.0 license text. Use the exact verbatim text from `https://www.apache.org/licenses/LICENSE-2.0.txt`. You may copy from any verified source (Bevy repo uses the same text). The file must include the full Apache License 2.0 text beginning with `Apache License` / `Version 2.0, January 2004` and ending with the `END OF TERMS AND CONDITIONS` / boilerplate `APPENDIX: How to apply the Apache License...` section. Do NOT paraphrase or truncate.

---

No downstream crate creates these files; this task owns them exclusively. After writing all six, stage them but do NOT commit yet (commit happens after all three tasks pass verification — execute-plan handles commit orchestration).
  </action>
  <verify>
    <automated>
test -f Cargo.toml && grep -q 'resolver = "2"' Cargo.toml && grep -q 'bevy = { version = "0.18"' Cargo.toml && test -f rust-toolchain.toml && grep -q 'channel = "1.89.0"' rust-toolchain.toml && test -f .cargo/config.toml && grep -q 'fuse-ld=mold' .cargo/config.toml && test -f .gitignore && grep -qE '^/target/$' .gitignore && grep -qE '^/WoX/$' .gitignore && grep -qE '\*\*/\*\.CC' .gitignore && grep -qE '\*\*/MAZE\*' .gitignore && grep -qE '\*\*/\*\.TIL' .gitignore && grep -qE '\*\*/\*\.PAL' .gitignore && test -f LICENSE-MIT && grep -q 'MIT License' LICENSE-MIT && test -f LICENSE-APACHE && grep -q 'Apache License' LICENSE-APACHE && echo "TASK-1 OK"
    </automated>
  </verify>
  <acceptance_criteria>
    - `Cargo.toml` exists at workspace root, contains `resolver = "2"`, a `[workspace]` section with all 11 member paths, and `[workspace.dependencies]` with `bevy = { version = "0.18", ...` (caret pin, NOT `0.18.0`, NOT `git = "..."`)
    - `Cargo.toml` `[workspace.dependencies]` contains `bevy`, `binrw = "0.15"`, `bytes = "1"`, `thiserror = "2"`, `anyhow = "1"`, `tracing = "0.1"`, `tracing-subscriber`, `serde`, `toml = "0.8"`, `directories = "5"`, `walkdir = "2"`
    - `rust-toolchain.toml` exists at workspace root with `channel = "1.89.0"`, `components = ["rustfmt", "clippy"]`
    - `.cargo/config.toml` exists, contains `[target.x86_64-unknown-linux-gnu]` and `rustflags = ["-C", "link-arg=-fuse-ld=mold"]`, and has a leading comment referencing README.md
    - `.gitignore` contains (as exact lines): `/target/`, `/WoX/`, `**/*.CC`, `**/MAZE*`, `**/*.TIL`, `**/*.PAL`, `/config.toml`
    - `LICENSE-MIT` contains `MIT License` and a copyright line with 2026 and "Scott Weaver"
    - `LICENSE-APACHE` contains `Apache License` and `Version 2.0, January 2004` and the `END OF TERMS AND CONDITIONS` marker
    - No file overlaps with Plan 02 or Plan 03 (zero conflict)
    - `cargo metadata --format-version 1 --no-deps` does NOT yet need to succeed (members don't exist; Task 2 creates them)
  </acceptance_criteria>
  <done>Six workspace-root files exist with exact content per acceptance criteria. Staged for commit.</done>
</task>

<task type="auto" tdd="false">
  <name>Task 2: Create 10 library crate stubs and 1 fixture directory</name>
  <read_first>
    - Cargo.toml (from Task 1 — workspace manifest must exist and list these members)
    - .planning/phases/01-foundations/01-CONTEXT.md (D-04: `pub fn placeholder()` + one trivial test per crate; D-15: license field)
    - .planning/research/ARCHITECTURE.md §Component Responsibilities (one-line purpose per crate)
    - .planning/research/PITFALLS.md Pitfall 8 (three-layer split — format crates must have zero Bevy dep)
  </read_first>
  <files>
    crates/wox-install/Cargo.toml, crates/wox-install/src/lib.rs,
    crates/wox-archive/Cargo.toml, crates/wox-archive/src/lib.rs, crates/wox-archive/tests/fixtures/README.md,
    crates/wox-map/Cargo.toml, crates/wox-map/src/lib.rs,
    crates/wox-sprite/Cargo.toml, crates/wox-sprite/src/lib.rs,
    crates/wox-text/Cargo.toml, crates/wox-text/src/lib.rs,
    crates/neex-assets/Cargo.toml, crates/neex-assets/src/lib.rs,
    crates/neex-world/Cargo.toml, crates/neex-world/src/lib.rs,
    crates/neex-render/Cargo.toml, crates/neex-render/src/lib.rs,
    crates/neex-input/Cargo.toml, crates/neex-input/src/lib.rs,
    crates/neex-engine/Cargo.toml, crates/neex-engine/src/lib.rs
  </files>
  <behavior>
    - Each crate's `cargo check -p <crate>` succeeds individually
    - Each crate's `cargo test -p <crate>` passes exactly one trivial test
    - `cargo tree -p wox-archive` contains zero `bevy*` entries (format crates have no Bevy dep per D-02, Pitfall 8)
    - `cargo tree -p wox-install`, `-p wox-map`, `-p wox-sprite`, `-p wox-text` likewise contain zero `bevy*` entries
    - `cargo tree -p neex-world` (and neex-assets/neex-render/neex-input/neex-engine) DO contain `bevy` (declared via `workspace = true`)
  </behavior>
  <action>
Create 10 library crate stubs following the shape in `<phase_1_stub_template>` from the `<context>` block. For each crate, create two files: `crates/<name>/Cargo.toml` and `crates/<name>/src/lib.rs`. Additionally, create one fixture README for wox-archive per 01-CONTEXT.md Specific Ideas.

**Shared Cargo.toml template — format crates (wox-install, wox-archive, wox-map, wox-sprite, wox-text):**

```toml
[package]
name = "<crate-name>"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
authors.workspace = true
description = "<one-line purpose — see per-crate table below>"

[dependencies]
```

The `[dependencies]` table is INTENTIONALLY EMPTY for Phase 1 stubs per D-04. Later phases will add `binrw.workspace = true`, etc. Do NOT add bevy here — Pitfall 8 + D-02.

**Shared Cargo.toml template — Bevy plugin crates (neex-assets, neex-world, neex-render, neex-input, neex-engine):**

```toml
[package]
name = "<crate-name>"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
authors.workspace = true
description = "<one-line purpose — see per-crate table below>"

[dependencies]
bevy = { workspace = true }
```

**Per-crate description strings (copy verbatim into the `description` field):**

| Crate | Description |
|-------|-------------|
| wox-install | "Detect and validate a World of Xeen install (GOG/CD/user override) — Bevy-free." |
| wox-archive | "Parse .CC archive files (TOC decryption, payload XOR, 16-bit filename hash) — Bevy-free." |
| wox-map | "Decode MAZExxxx.DAT/.MOB/.EVT/.HED into typed Map structures — Bevy-free." |
| wox-sprite | "Decode WoX sprite/FWL/SWL/GND/SKY/OBJ/MON families into indexed-color bitmaps + palette resolution — Bevy-free." |
| wox-text | "Decode WoX text table format into UTF-8 strings — Bevy-free." |
| neex-assets | "Bevy AssetLoaders bridging wox-* format crates into Bevy's asset system via labeled sub-assets." |
| neex-world | "Bevy ECS plugin: MapRoot + 256 Tile entities, Player, Facing, tile-grid movement." |
| neex-render | "Bevy plugin: 320×200 render-to-texture canvas with AspectCorrectionMode integer-scale output." |
| neex-input | "Bevy plugin: keyboard input → MoveIntent / TurnIntent events (discrete press, WoX turn-grid semantics)." |
| neex-engine | "Bevy PluginGroup aggregating neex-assets + neex-world + neex-render + neex-input for embedded reuse." |

**Shared lib.rs template (identical for all 10 library crates):**

```rust
//! <copy the description string from the table above>
//!
//! **Phase 1 stub.** Real implementation lands in a later phase — see
//! `.planning/ROADMAP.md` for phase sequencing.

/// Phase 1 placeholder. Replaced when this crate's owning phase begins.
pub fn placeholder() {}

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder_compiles() {
        super::placeholder();
    }
}
```

Use the crate's description as the top-line doc comment (first `//!`), then the standard stub body. Do this identically for all 10 library crates.

**Additional file: `crates/wox-archive/tests/fixtures/README.md`** (per 01-CONTEXT.md Specific Ideas — convention stub only):

```markdown
# wox-archive test fixtures

This directory holds synthetic `.CC` fixture files used by `wox-archive`'s
test suite (Phase 2).

## Convention

- Fixtures are hand-constructed tiny CC archives — never extracted from a
  real game install. The repo must not contain any `XEEN.CC` / `DARK.CC` /
  `MAZE*` / `*.TIL` / `*.PAL` bytes (see `.gitignore` and CI guardrail).
- Golden-file tests against the developer's real `XEEN.CC` live in
  `tests/golden.rs` and read the file from the resolved install path at
  test time. They are opt-in via `cargo test --features golden` and not
  enabled in CI.

## Phase 1 status

This directory is intentionally empty except for this README. Phase 2
will populate it with `minimal.cc`, `two-entries.cc`, and similar
synthetic fixtures.
```

**Execution sequence (for the executor):**

1. Create each `crates/<name>/Cargo.toml` with the appropriate template + description.
2. Create each `crates/<name>/src/lib.rs` with the shared stub body + description.
3. Create `crates/wox-archive/tests/fixtures/README.md` with the exact content above.
4. After all 21 files are in place, run `cargo check --workspace` to verify the workspace resolves. The command must succeed (emptystrata Bevy transitive download OK).
5. Run `cargo test --workspace` to verify all 10 `placeholder_compiles` tests pass. Note: `neex-app` test is part of Task 3, so at this point you may have 10 passing tests plus a compile error / missing member for `app/neex-app`. That's expected — Task 3 creates `neex-app` and after Task 3 the full workspace builds.

**Do NOT add bevy to format-crate Cargo.toml files.** Pitfall 8 explicitly requires `cargo tree -p wox-archive` to contain zero `bevy*` matches. This is verified in the automated check.

**Do NOT `mkdir` `app/neex-app` yet** — Task 3 owns that path.
  </action>
  <verify>
    <automated>
for c in wox-install wox-archive wox-map wox-sprite wox-text neex-assets neex-world neex-render neex-input neex-engine; do test -f "crates/$c/Cargo.toml" || { echo "MISSING crates/$c/Cargo.toml"; exit 1; }; test -f "crates/$c/src/lib.rs" || { echo "MISSING crates/$c/src/lib.rs"; exit 1; }; grep -q "name = \"$c\"" "crates/$c/Cargo.toml" || { echo "NAME MISMATCH $c"; exit 1; }; grep -q 'pub fn placeholder' "crates/$c/src/lib.rs" || { echo "MISSING placeholder in $c"; exit 1; }; done && test -f crates/wox-archive/tests/fixtures/README.md && for fc in wox-install wox-archive wox-map wox-sprite wox-text; do ! grep -q 'bevy' "crates/$fc/Cargo.toml" || { echo "BEVY LEAKED INTO $fc"; exit 1; }; done && for bc in neex-assets neex-world neex-render neex-input neex-engine; do grep -q 'bevy = { workspace = true }' "crates/$bc/Cargo.toml" || { echo "MISSING bevy in $bc"; exit 1; }; done && cargo check -p wox-install -p wox-archive -p wox-map -p wox-sprite -p wox-text && cargo test -p wox-install -p wox-archive -p wox-map -p wox-sprite -p wox-text && echo "TASK-2 OK"
    </automated>
  </verify>
  <acceptance_criteria>
    - All 10 `crates/<name>/Cargo.toml` files exist with correct `name = "<name>"` matching the directory
    - All 10 `crates/<name>/src/lib.rs` files exist containing `pub fn placeholder()` and a `#[cfg(test)] mod tests` block with one `#[test] fn placeholder_compiles()` function
    - `crates/wox-archive/tests/fixtures/README.md` exists
    - Format crates (`wox-install`, `wox-archive`, `wox-map`, `wox-sprite`, `wox-text`): `Cargo.toml` contains NO `bevy` token anywhere (verified by `! grep -q 'bevy' crates/<fc>/Cargo.toml`)
    - Bevy plugin crates (`neex-assets`, `neex-world`, `neex-render`, `neex-input`, `neex-engine`): `Cargo.toml` contains `bevy = { workspace = true }`
    - `cargo check -p wox-install -p wox-archive -p wox-map -p wox-sprite -p wox-text` succeeds (format crates compile without Bevy)
    - `cargo test -p wox-install -p wox-archive -p wox-map -p wox-sprite -p wox-text` runs 5 tests, all pass
    - `cargo tree -p wox-archive 2>/dev/null | grep -c '^bevy'` returns 0 (no Bevy in format crate dep tree) — run this after `cargo check` has populated the lockfile
    - Every Cargo.toml uses `license.workspace = true` (from the workspace.package table in the root manifest, which resolves to `"MIT OR Apache-2.0"` per D-15)
  </acceptance_criteria>
  <done>10 library crates compile, test, and have correct Bevy/non-Bevy dependency posture. Fixture README stub exists.</done>
</task>

<task type="auto" tdd="false">
  <name>Task 3: Create neex-app binary crate with Bevy 0.18 empty window and dev-fast feature</name>
  <read_first>
    - Cargo.toml (Task 1 — workspace manifest must list `app/neex-app` as a member)
    - .planning/phases/01-foundations/01-CONTEXT.md (D-05: neex-app has Bevy empty-window main; D-13: dev-fast feature for dynamic_linking)
    - .planning/research/STACK.md (Bevy feature list — v1 uses `DefaultPlugins`; `dynamic_linking` behind dev-fast)
    - .planning/research/ARCHITECTURE.md (§Plugin Composition — neex-app is intentionally thin)
  </read_first>
  <files>app/neex-app/Cargo.toml, app/neex-app/src/main.rs</files>
  <behavior>
    - `cargo run -p neex-app` (no features) compiles and launches a Bevy window on Linux; window title is "Land of Neex" and closes with the system close button
    - `cargo run -p neex-app --features dev-fast` (requires `libbevy_dylib.so` to build) enables Bevy's dynamic_linking feature
    - `cargo check -p neex-app` succeeds
    - Default `cargo build -p neex-app` does NOT produce a dynamic-linked binary (zero risk of accidentally shipping dynamic-linked per D-13 / STACK.md "Never ship dynamic-linked")
  </behavior>
  <action>
Create two files under `app/neex-app/`.

**File: `app/neex-app/Cargo.toml`** (per D-05, D-13, D-15)

```toml
[package]
name = "neex-app"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true
authors.workspace = true
description = "Land of Neex binary — thin main() wiring DefaultPlugins + future NeexEnginePlugins."

[[bin]]
name = "neex-app"
path = "src/main.rs"

[dependencies]
bevy = { workspace = true }

[features]
# Opt-in fast rebuilds via Bevy dynamic_linking (per D-13, STACK.md §Dev Tools).
# Enable with: cargo run -p neex-app --features dev-fast
# Default cargo run/build is STATIC — never ship dynamic-linked.
default = []
dev-fast = ["bevy/dynamic_linking"]
```

**File: `app/neex-app/src/main.rs`** (per D-05, FND-01, FND-03 acceptance criterion 1)

```rust
//! Land of Neex — binary entry point.
//!
//! Phase 1 content: boot Bevy 0.18 with `DefaultPlugins` and open a window.
//! Real gameplay wiring (NeexEnginePlugins, CLI args, install path override)
//! lands in later phases.

use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Land of Neex".to_string(),
                resolution: (1280.0, 800.0).into(),
                ..default()
            }),
            ..default()
        }))
        .run();
}

#[cfg(test)]
mod tests {
    //! Binary crate smoke test. Keeps Phase 1's "one trivial test per crate"
    //! invariant (D-04) consistent even for the binary.

    #[test]
    fn main_symbol_reachable() {
        // Don't actually call main() — it would try to open a window.
        // Presence of the symbol + successful compilation is the test.
        let _ = super::main as fn();
    }
}
```

**Notes on the implementation:**
- `DefaultPlugins.set(WindowPlugin { ... })` — customizes the window title per standard Bevy 0.18 pattern. No custom scaling or aspect mode here; that's Phase 5.
- `resolution: (1280.0, 800.0)` — generous default window size; Phase 5 will introduce `AspectCorrectionMode` and a 320×200 canvas. Phase 1 just opens a window.
- The test is a compile-time check that `main` exists; running the test does NOT open a window (would fail in CI without a display server).
- `cargo run -p neex-app` requires a display (X11 or Wayland) to succeed. In CI (headless ubuntu-latest), we use `cargo check` / `cargo build` only — never `cargo run` — which matches D-09's CI step list.

**After writing both files, run:**
1. `cargo check -p neex-app` — must succeed.
2. `cargo test -p neex-app` — must pass one test (`main_symbol_reachable`).
3. `cargo check --workspace --all-targets` — must succeed (full workspace now compiles).
4. `cargo test --workspace` — must pass 11 tests total (10 from Task 2 + 1 from neex-app).
5. `cargo metadata --format-version 1 --no-deps | jq '.packages | map(.name) | sort'` — must report exactly these 11 names: `["neex-app", "neex-assets", "neex-engine", "neex-input", "neex-render", "neex-world", "wox-archive", "wox-install", "wox-map", "wox-sprite", "wox-text"]`.

**Do NOT commit yet.** The execute-plan workflow will commit all three tasks' files together after the human-verify checkpoint passes.
  </action>
  <verify>
    <automated>
test -f app/neex-app/Cargo.toml && grep -q 'name = "neex-app"' app/neex-app/Cargo.toml && grep -q 'dev-fast = \["bevy/dynamic_linking"\]' app/neex-app/Cargo.toml && test -f app/neex-app/src/main.rs && grep -q 'App::new' app/neex-app/src/main.rs && grep -q 'DefaultPlugins' app/neex-app/src/main.rs && cargo check -p neex-app && cargo test -p neex-app && cargo check --workspace --all-targets && cargo test --workspace && META_COUNT=$(cargo metadata --format-version 1 --no-deps 2>/dev/null | python3 -c "import sys,json; d=json.load(sys.stdin); names=sorted(p['name'] for p in d['packages']); expected=['neex-app','neex-assets','neex-engine','neex-input','neex-render','neex-world','wox-archive','wox-install','wox-map','wox-sprite','wox-text']; print('OK' if names==expected else 'MISMATCH: '+str(names))") && test "$META_COUNT" = "OK" && echo "TASK-3 OK"
    </automated>
  </verify>
  <acceptance_criteria>
    - `app/neex-app/Cargo.toml` exists with `name = "neex-app"`, `[[bin]]` section, `bevy = { workspace = true }`, and `dev-fast = ["bevy/dynamic_linking"]` feature (exact string match)
    - `app/neex-app/src/main.rs` exists with `App::new()` and `DefaultPlugins` (or `.add_plugins(DefaultPlugins` at minimum) — Bevy 0.18 window boot
    - `app/neex-app/src/main.rs` title string contains `"Land of Neex"`
    - `cargo check -p neex-app` exits 0
    - `cargo check --workspace --all-targets` exits 0
    - `cargo test --workspace` exits 0 and reports 11 passing tests total
    - `cargo clippy --workspace --all-targets -- -D warnings` exits 0 (zero warnings across all 11 crates)
    - `cargo fmt --all -- --check` exits 0 (all files are formatted per rustfmt defaults)
    - `cargo metadata --format-version 1 --no-deps` reports exactly 11 packages matching: `neex-app`, `neex-assets`, `neex-engine`, `neex-input`, `neex-render`, `neex-world`, `wox-archive`, `wox-install`, `wox-map`, `wox-sprite`, `wox-text`
    - Default `cargo build -p neex-app` (no `--features dev-fast`) succeeds and produces a static binary (validate by: `cargo build -p neex-app 2>&1 | tee /dev/null` succeeds; do NOT need to verify static-linking at the ELF level — Cargo's default is static, which is the invariant)
  </acceptance_criteria>
  <done>neex-app compiles, tests, lints, formats cleanly. Full workspace reports exactly 11 crates. Default build is static; dev-fast opt-in enables dynamic_linking.</done>
</task>

<task type="checkpoint:human-verify" gate="blocking">
  <name>Task 4: Human verification — `cargo run -p neex-app` opens a Bevy window on Linux</name>
  <what-built>
    - Cargo workspace with 11 crates (Tasks 1-3)
    - Bevy 0.18 caret-pinned in workspace deps; `neex-app` uses `bevy = { workspace = true }`
    - rust-toolchain.toml pinning 1.89.0, .cargo/config.toml with mold, .gitignore safety set, MIT+Apache dual license
    - `neex-app` main() that opens a Bevy window titled "Land of Neex"
    - `dev-fast` feature opt-in for Bevy dynamic_linking
    - All 11 crates compile, test, lint, and format cleanly
  </what-built>
  <how-to-verify>
    **Developer: open a terminal in the repo root and run the following. Phase 1 Success Criterion #1 (FND-01) requires a WINDOW to actually open on Linux — CI can't verify this because it's headless.**

    1. Verify toolchain is correct:
       ```
       rustc --version
       ```
       Expected: `rustc 1.89.0 (<hash> <release-date>)` — rust-toolchain.toml should auto-install/select 1.89.0 on first cargo invocation.

    2. Run the default (static) build and window:
       ```
       cargo run -p neex-app
       ```
       Expected:
       - Compilation succeeds (first run will take several minutes pulling Bevy deps; subsequent runs are fast)
       - A window titled "Land of Neex" opens, 1280×800, with a default Bevy background (grey/black)
       - Window responds to close-button clicks (closes the app)
       - No panics, no errors printed to stderr

    3. Run the dev-fast (dynamic-linking) build:
       ```
       cargo run -p neex-app --features dev-fast
       ```
       Expected:
       - First build creates `libbevy_dylib.so` in `target/debug/deps/`
       - Subsequent edits rebuild 3-5× faster
       - Same window behavior as step 2
       - `ldd target/debug/neex-app | grep -i bevy` should show `libbevy_dylib.so` linked

    4. Verify `cargo metadata` crate count (sanity check the workspace):
       ```
       cargo metadata --format-version 1 --no-deps | python3 -c "import sys,json; d=json.load(sys.stdin); names=sorted(p['name'] for p in d['packages']); print(f'{len(names)} crates:'); [print(f'  - {n}') for n in names]"
       ```
       Expected: `11 crates:` followed by the 11 names (neex-app, neex-assets, neex-engine, neex-input, neex-render, neex-world, wox-archive, wox-install, wox-map, wox-sprite, wox-text).

    **If any step fails, do NOT approve. Describe the failure (error output, screenshots of wrong window title, etc.) and the planner will route a gap-closure revision.**
  </how-to-verify>
  <resume-signal>Type "approved" if all four steps pass. Otherwise describe the failure.</resume-signal>
  <files>n/a — human verification only; no files are produced or modified by this task</files>
  <action>Present the <how-to-verify> instructions above to the developer and wait for the resume signal. Automated invariants from Tasks 1-3 have already been verified programmatically; this task exclusively confirms that `cargo run -p neex-app` opens a real Bevy window on the developer's Linux machine (FND-01 — requires a display server, cannot run in headless CI). No file modifications are made.</action>
  <verify>Developer manually runs the four commands in the how-to-verify block and types "approved" as the resume signal, OR describes the failure for gap-closure routing. There is no automated verification — that is the point of this checkpoint.</verify>
  <done>Developer has confirmed via the resume signal that FND-01 is met: a Bevy 0.18 window titled "Land of Neex" opens on their Linux machine, both with and without `--features dev-fast`, and `cargo metadata` reports exactly the 11 expected crates.</done>
</task>

</tasks>

<threat_model>
## Trust Boundaries

| Boundary | Description |
|----------|-------------|
| Developer → local filesystem | Phase 1 writes files to the repo; no untrusted input |
| Local filesystem → Git | `.gitignore` defines the boundary between tracked workspace and untracked game assets (`WoX/`) |
| Local filesystem → Cargo.io | `Cargo.toml` pulls Bevy 0.18 from crates.io (no `git = "..."` deps per Pitfall 11) |

## STRIDE Threat Register

| Threat ID | Category | Component | Disposition | Mitigation Plan |
|-----------|----------|-----------|-------------|-----------------|
| T-01-01 | Information disclosure | `WoX/` directory | mitigate | `.gitignore` entry `/WoX/` prevents committing the developer's copyrighted game install to git (Pitfall 11, FND-06 secondary gate — primary is CI grep in Plan 03) |
| T-01-02 | Tampering | Bevy dependency chain | mitigate | Pin Bevy to caret `"0.18"` (not git, not main) per D-02, D-11, Pitfall 6/11. Cargo.lock committed so builds are reproducible |
| T-01-03 | Information disclosure | `config.toml` (user runtime config, future) | mitigate | `.gitignore` entry `/config.toml` prevents user's install-path overrides from leaking into public commits (Pitfall future — Phase 2 adds config loading) |
| T-01-04 | Denial of service | Bevy `dynamic_linking` in release | mitigate | `dev-fast` feature is non-default; default `cargo build --release` is static per D-13. Accidental dynamic-linked release is structurally prevented |
| T-01-05 | Elevation of privilege | Build-time RUSTFLAGS / custom linker | accept | `.cargo/config.toml` sets `-fuse-ld=mold` for the developer's linux target. Rustflags are scoped to `x86_64-unknown-linux-gnu` only, low-value attack surface, local-only |
</threat_model>

<verification>
Overall phase checks after Plan 01:

```bash
# Structural
test -f Cargo.toml && test -f rust-toolchain.toml && test -f .cargo/config.toml && test -f .gitignore && test -f LICENSE-MIT && test -f LICENSE-APACHE

# Crate count
cargo metadata --format-version 1 --no-deps | python3 -c "import sys,json; d=json.load(sys.stdin); assert sorted(p['name'] for p in d['packages']) == ['neex-app','neex-assets','neex-engine','neex-input','neex-render','neex-world','wox-archive','wox-install','wox-map','wox-sprite','wox-text']"

# Workspace health
cargo check --workspace --all-targets
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Modding seam: format crates have zero Bevy dep
for fc in wox-install wox-archive wox-map wox-sprite wox-text; do
  cargo tree -p "$fc" 2>/dev/null | grep -E '^bevy' && { echo "$fc has Bevy dep — seam broken"; exit 1; }
done

# Toolchain pin
grep -q 'channel = "1.89.0"' rust-toolchain.toml

# Human verify (Task 4)
cargo run -p neex-app  # developer sees a window open
```
</verification>

<success_criteria>
Plan 01 completes when:
1. All six workspace-root files exist with correct content (Cargo.toml, rust-toolchain.toml, .cargo/config.toml, .gitignore, LICENSE-MIT, LICENSE-APACHE)
2. All 11 crates exist at the correct paths (5 `crates/wox-*`, 5 `crates/neex-*` libraries, 1 `app/neex-app` binary)
3. Format crates have zero Bevy dependency (`cargo tree -p wox-*` contains no `bevy` lines)
4. `cargo check --workspace --all-targets`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` all pass
5. `cargo metadata --format-version 1` reports exactly the 11 expected crate names
6. Developer confirms via Task 4 checkpoint that `cargo run -p neex-app` opens a Bevy 0.18 window on Linux (FND-01)
7. `neex-app --features dev-fast` enables `bevy/dynamic_linking`; default build is static (D-13)
</success_criteria>

<output>
After completion, create `.planning/phases/01-foundations/01-01-workspace-skeleton-SUMMARY.md` using the standard summary template. The summary must record:
- Actual Bevy 0.18 minor.patch resolved (from Cargo.lock)
- Exact 11 crate names as reported by `cargo metadata`
- Confirmation that format crates have zero Bevy dep
- Developer's notes from the Task 4 checkpoint (OS, whether window opened correctly, any anomalies)
- Decisions folded: D-01 through D-05, D-11, D-12, D-13, D-15, D-16
- Requirements satisfied: FND-01, FND-02, FND-07 (partial — PROVENANCE/CONTRIBUTING in Plan 02, CI in Plan 03)
</output>
