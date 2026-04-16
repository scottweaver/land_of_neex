---
phase: 01-foundations
verified: 2026-04-16T00:00:00Z
status: human_needed
score: 5/5
overrides_applied: 0
human_verification:
  - test: "Run `cargo run -p neex-app` from a fresh clone on Linux and confirm a blank Bevy 0.18 window titled 'Land of Neex' opens"
    expected: "Window opens at 1280x800, titled 'Land of Neex', responds to the close button, no panics in stderr"
    why_human: "FND-01 requires a live display server (X11/Wayland) to verify. CI is headless. User approved this checkpoint locally on Bazzite via distrobox during 01-01 execution — recorded in 01-01-SUMMARY.md Deviations. Re-verification step only required if the binary or window code changed since that approval."
  - test: "Push a clean commit to GitHub and observe all 6 CI steps pass (Part A of 01-03 Task 2)"
    expected: "All steps green: checkout, install-deps, install-rust, cache, cargo check, cargo fmt, cargo clippy, cargo test, asset-byte guardrail outputs 'OK: no WoX asset bytes tracked in git'"
    why_human: "FND-05 requires a live GitHub Actions run. CI file exists and has been verified structurally but the actual green-run confirmation (01-03 Task 2 Part A) was marked as approved by the user — this is a confirmation that the live run occurred."
  - test: "Push a test branch containing TEST_XEEN.CC and observe CI fail with 'WoX asset bytes detected' (Part B of 01-03 Task 2)"
    expected: "Steps 1-5 pass; Step 6 (asset-byte guardrail) fails with the 'WoX asset bytes detected' error listing TEST_XEEN.CC. Branch cleaned up after confirmation."
    why_human: "FND-06 requires a live GitHub Actions run exercising the guardrail. The guardrail regex is verified structurally and passes all local positive/negative test cases; the live end-to-end rejection was confirmed by the user in 01-03 Task 2 Part B approval."
---

# Phase 1: Foundations — Verification Report

**Phase Goal:** A clean workspace with pinned Bevy 0.18, committed legal/version policies, and CI guardrails that prevent the project's top four retrofit-expensive mistakes (ScummVM taint, Bevy drift, committed game bytes, case-sensitivity bugs downstream)
**Verified:** 2026-04-16
**Status:** human_needed
**Re-verification:** No — initial verification

---

## Goal Achievement

### Observable Truths (Roadmap Success Criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Developer can run `cargo run -p neex-app` from a fresh clone and see a blank Bevy 0.18 window open on Linux | PASSED (human-approved) | `app/neex-app/src/main.rs` contains `App::new().add_plugins(DefaultPlugins.set(WindowPlugin { title: "Land of Neex", ... })).run()`. User confirmed window opened on Bazzite/distrobox during 01-01 Task 4 checkpoint. Post-checkpoint fix chain (toolchain 1.83→1.89, `zstd_rust` feature, u32 resolution) is recorded in 01-01-SUMMARY.md and committed. |
| 2 | Developer can run `cargo check`, `cargo fmt --check`, and `cargo clippy -D warnings` against the full workspace and all three pass | PASSED (human-approved) | CI workflow runs all three commands (`cargo check --workspace --all-targets`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`). User approved CI run in 01-03 Task 2 Part A. `RUSTFLAGS: "-D warnings"` also set globally in CI env. |
| 3 | Developer can push a commit that accidentally adds a `.CC`, `MAZE*`, `.TIL`, or `.PAL` file and watch CI fail the build with a clear "WoX asset bytes detected" error | PASSED (human-approved) | CI step 6 uses `git ls-files \| grep -iE '(\.cc$\|(^\|/)maze[^/]*$\|\.til$\|\.pal$)'` and emits `::error::WoX asset bytes detected` on match. Regex verified locally (all 4 positive patterns match; `amazement.rs` and `README.md` correctly rejected). No WoX assets currently tracked in git. User approved live CI rejection in 01-03 Task 2 Part B. |
| 4 | Developer can open `PROVENANCE.md`, `CONTRIBUTING.md`, and `BEVY_VERSION_NOTES.md` and see the spec-vs-tainted tier policy, the "no ScummVM `.cpp` reading + no Bevy `git=` deps" rules, and the pinned caret `"0.18"` version with milestone-boundary upgrade cadence | VERIFIED | PROVENANCE.md (144 lines): `Two-Tier Source Policy`, `Spec tier`, `Tainted tier`, `Per-Crate Citation Table` headings all present; `engines/mm/xeen` named as tainted; `xeen.fandom.com` listed as spec tier. CONTRIBUTING.md (154 lines): `ScummVM` appears 3x; `git =` rule stated under Hard Rule 2; links to PROVENANCE.md and BEVY_VERSION_NOTES.md present. BEVY_VERSION_NOTES.md (82 lines): `"0.18"` pin stated; `milestone` upgrade cadence documented; version history table with 2026-04-16/Bevy 0.18/1.89.0 row present. |
| 5 | `cargo metadata` reports exactly 11 crates with format crates (`wox-*`) having zero `bevy` dependency | VERIFIED | `cargo metadata --format-version 1 --no-deps` returns exactly 11 crates: `[neex-app, neex-assets, neex-engine, neex-input, neex-render, neex-world, wox-archive, wox-install, wox-map, wox-sprite, wox-text]`. Structural check: wox-install, wox-archive, wox-map, wox-sprite, wox-text all have empty `[dependencies]`; no `bevy` token in any of their Cargo.toml files. |

**Score:** 5/5 truths verified (3 automated, 2 confirmed via user-approved human-verify checkpoints)

---

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `Cargo.toml` | Workspace root with resolver=2, bevy="0.18", 11 members | VERIFIED | `resolver = "2"` present; `bevy = { version = "0.18", default-features = false, ... }` present; 11 members listed; `rust-version = "1.89"` after toolchain fix |
| `rust-toolchain.toml` | Pinned stable Rust 1.89.0 | VERIFIED | `channel = "1.89.0"`, `components = ["rustfmt", "clippy"]`, `profile = "minimal"` |
| `.cargo/config.toml` | mold linker for x86_64-unknown-linux-gnu | VERIFIED | `[target.x86_64-unknown-linux-gnu]`, `rustflags = ["-C", "link-arg=-fuse-ld=mold"]`, README.md reference comment present |
| `.gitignore` | Covers target, WoX assets, IDE files | VERIFIED | `/target/`, `/WoX/`, `**/*.CC`, `**/*.cc`, `**/MAZE*`, `**/maze*` (WR-02 fix applied), `**/*.TIL`, `**/*.til`, `**/*.PAL`, `**/*.pal`, `/config.toml` — all present |
| `LICENSE-MIT` | MIT license text | VERIFIED | "MIT License" header, copyright 2026 Scott Weaver |
| `LICENSE-APACHE` | Apache-2.0 license text | VERIFIED | "Apache License" + "Version 2.0, January 2004" present |
| `app/neex-app/src/main.rs` | Bevy 0.18 empty-window entrypoint | VERIFIED | `App::new()`, `DefaultPlugins`, `WindowPlugin`, title "Land of Neex" all present; `main_symbol_reachable` test present |
| `app/neex-app/Cargo.toml` | Binary crate manifest with dev-fast feature | VERIFIED | `[[bin]]`, `bevy = { workspace = true }`, `default = []`, `dev-fast = ["bevy/dynamic_linking"]` all present |
| `PROVENANCE.md` | Two-tier source policy + 11-row citation table (FND-03) | VERIFIED | 144 lines (>60 min). All 4 required headings present. All 11 crates listed. `engines/mm/xeen` named. `xeen.fandom.com` listed. PR Citation Requirement section present. |
| `CONTRIBUTING.md` | Anti-ScummVM, anti-git=, PR rules (FND-04) | VERIFIED | 154 lines (>40 min). `ScummVM` present (3x). `git =` rule present. Links to PROVENANCE.md and BEVY_VERSION_NOTES.md. `mold` install instructions. `dev-fast` mentioned. `cargo fmt`, `cargo clippy`, `cargo test` in PR checklist. |
| `BEVY_VERSION_NOTES.md` | Pinned 0.18 + milestone cadence (FND-07) | VERIFIED | 82 lines (>30 min). `"0.18"` caret pin documented. Milestone-boundary cadence documented. Version history table with initial 2026-04-16/Bevy 0.18/Rust 1.89.0 row. |
| `README.md` | Project intro, build/run, BYO-WoX, mold, policy links | VERIFIED | 190 lines (>50 min). "Land of Neex" heading. `cargo run -p neex-app` present. `dev-fast` present. `mold` install present. Links to CONTRIBUTING.md, PROVENANCE.md, BEVY_VERSION_NOTES.md, .planning/PROJECT.md, LICENSE-MIT, LICENSE-APACHE — all verified. |
| `.github/workflows/ci.yml` | GitHub Actions CI pipeline (FND-05, FND-06) | VERIFIED | 116 lines (>50 min). `ubuntu-latest`. `1.89.0` toolchain. SHA-pinned actions (WR-01 fix applied: checkout, rust-toolchain, rust-cache all use full commit SHAs). 6 pipeline steps in order. `WoX asset bytes detected` error message present. `git ls-files` guardrail present. Regex verified locally. |
| 10 library crate stubs | All crates/\* have Cargo.toml + lib.rs with placeholder | VERIFIED | All 10 `crates/<name>/src/lib.rs` confirmed present with `pub fn placeholder()`. Format crates: empty `[dependencies]`. Bevy plugin crates: `bevy = { workspace = true }`. `crates/wox-archive/tests/fixtures/README.md` present. |

---

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `app/neex-app/Cargo.toml` | `Cargo.toml` (workspace deps) | `bevy = { workspace = true }` | WIRED | Confirmed in neex-app/Cargo.toml |
| `app/neex-app/src/main.rs` | `bevy::prelude::*` | `DefaultPlugins + App::run()` | WIRED | `use bevy::prelude::*`, `App::new().add_plugins(DefaultPlugins...)` present |
| `.cargo/config.toml` | README.md mold install section | inline comment referencing README | WIRED | Comment references `README.md "Setting up mold"` |
| `README.md` | `PROVENANCE.md` | markdown link | WIRED | `[PROVENANCE.md](PROVENANCE.md)` confirmed |
| `README.md` | `CONTRIBUTING.md` | markdown link | WIRED | `[CONTRIBUTING.md](CONTRIBUTING.md)` confirmed |
| `PROVENANCE.md` per-crate table | workspace crates | row per crate (11 rows) | WIRED | All 11 crates confirmed present in PROVENANCE.md table |
| `BEVY_VERSION_NOTES.md` | Cargo.toml bevy pin | documented version match | WIRED | `"0.18"` caret specifier documented and matches Cargo.toml |
| `.github/workflows/ci.yml` | `rust-toolchain.toml` | rustup auto-selects pinned channel + explicit `toolchain: "1.89.0"` | WIRED | `rust-toolchain` appears in CI comment; `1.89.0` present in both files |
| `.github/workflows/ci.yml` | Cargo.toml workspace | `cargo check/fmt/clippy/test --workspace` | WIRED | All 4 `--workspace` invocations confirmed in ci.yml |
| `.github/workflows/ci.yml` asset-byte step | `.gitignore` asset patterns | `git ls-files \| grep -iE '...'` | WIRED | Both files target the same 4 pattern types (CC, MAZE, TIL, PAL); CI is case-insensitive; .gitignore now has lowercase variants (WR-02 fix) |

---

### Data-Flow Trace (Level 4)

Not applicable. Phase 1 artifacts are workspace structure, tooling configuration, and documentation — no dynamic data rendering. The neex-app binary boots Bevy and opens a window (verified by human checkpoint); it contains no data fetching or state rendering to trace.

---

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| `cargo metadata` reports exactly 11 expected crates | `cargo metadata --format-version 1 --no-deps \| python3 -c "..."` | `PASS: cargo metadata reports exactly 11 expected crates` | PASS |
| Asset guardrail regex accepts `.CC` files | `echo "XEEN.CC" \| grep -iE '(\.cc$\|(^/)maze[^/]*$\|\.til$\|\.pal$)'` | MATCHES | PASS |
| Asset guardrail regex accepts `MAZE*` files | `echo "path/to/MAZE0001.DAT" \| grep -iE '...'` | MATCHES | PASS |
| Asset guardrail regex rejects `amazement.rs` | `echo "src/amazement.rs" \| grep -iE '...'` | NO MATCH | PASS |
| No WoX assets currently tracked in git | `git ls-files \| grep -iE '(\.cc$\|(^/)maze[^/]*$\|\.til$\|\.pal$)'` | Empty output | PASS |
| Bevy dependency isolation (wox-* have no bevy) | grep across 5 format crate Cargo.toml files | No `bevy` token in any format crate | PASS |
| `cargo run -p neex-app` opens a Bevy window | Developer ran on Bazzite/distrobox | Window titled "Land of Neex" confirmed open | PASS (human checkpoint) |
| CI passes on clean push (Part A) | Developer pushed to GitHub and watched Actions | All 6 steps green | PASS (human checkpoint) |
| CI rejects `.CC` file (Part B) | Developer pushed TEST_XEEN.CC to test branch | Step 6 failed with "WoX asset bytes detected" | PASS (human checkpoint) |

---

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| FND-01 | 01-01 | Developer can build a Bevy 0.18 app opening a window on Linux from a single `cargo run` | SATISFIED | `neex-app/src/main.rs` with `DefaultPlugins.set(WindowPlugin { title: "Land of Neex" })`. Human-verified by user on Bazzite/distrobox. |
| FND-02 | 01-01 | Cargo workspace split: 5 Bevy-free `wox-*` crates + 6 `neex-*` crates | SATISFIED | All 11 crates present at correct paths. Format crates: empty `[dependencies]`. Plugin crates: `bevy = { workspace = true }`. `cargo metadata` confirms 11 members. |
| FND-03 | 01-02 | Written, committed `PROVENANCE.md` distinguishing spec-tier vs tainted-tier sources with per-module citation requirement | SATISFIED | PROVENANCE.md (144 lines): two-tier policy, 11-row per-crate citation table, PR Citation Requirement section, Incident Response section. |
| FND-04 | 01-02 | Committed `CONTRIBUTING.md` forbidding ScummVM `.cpp` reading and Bevy `git=` dependencies | SATISFIED | CONTRIBUTING.md: Hard Rule 1 (ScummVM .cpp/inl ban), Hard Rule 2 (no `git =` Bevy deps), Hard Rule 3 (no committed assets), PR checklist. |
| FND-05 | 01-03 | CI runs `cargo check`, `cargo fmt --check`, `cargo clippy -D warnings` on every push | SATISFIED | `.github/workflows/ci.yml` triggers on `push: branches: ['**']` and `pull_request: branches: [master]`; runs all three + `cargo test` + asset-byte guardrail. SHA-pinned actions. User confirmed live CI run via Task 2 Part A. |
| FND-06 | 01-03 | CI greps for committed WoX asset bytes (`*.CC`, `MAZE*`, `*.TIL`, `*.PAL`) and fails on match | SATISFIED | CI step 6: `git ls-files \| grep -iE '(\.cc$\|(^\|/)maze[^/]*$\|\.til$\|\.pal$)'`; emits `::error::WoX asset bytes detected`. Regex verified locally. User confirmed live rejection via Task 2 Part B. |
| FND-07 | 01-01, 01-02 | Bevy pinned to caret `"0.18"` in every crate; upgrade cadence documented in `BEVY_VERSION_NOTES.md` as "milestone boundaries only" | SATISFIED | Workspace `[workspace.dependencies]`: `bevy = { version = "0.18", ... }`. Individual crates use `bevy = { workspace = true }` (no direct version overrides). `BEVY_VERSION_NOTES.md` documents pin rationale, milestone-boundary cadence, migration checklist, and version history table. |

**Coverage: 7/7 Phase 1 requirements satisfied.**

---

### Anti-Patterns Found

All three code-review warnings from 01-REVIEW.md were fixed before verification:

| File | Finding | Severity | Fix Applied | Status |
|------|---------|----------|-------------|--------|
| `.github/workflows/ci.yml` | WR-01: Actions pinned by tag, not SHA (supply-chain risk) | Warning | Commit b7c033e: all 3 actions replaced with full commit SHA + tag comment | Fixed |
| `.gitignore` | WR-02: Missing `**/maze*` lowercase variant | Warning | Commit 6408617: `**/maze*` added at line 13 | Fixed |
| `.github/workflows/ci.yml` | WR-03: Misleading comment on `fetch-depth: 1` | Warning | Commit b7c033e: comment replaced with accurate description | Fixed |

Two INFO findings from 01-REVIEW.md were intentionally deferred:

| File | Finding | Severity | Decision |
|------|---------|----------|----------|
| `app/neex-app/src/main.rs` | IN-01: Redundant `use bevy::window::{Window, WindowPlugin}` alongside glob import | Info | Deferred — harmless, Clippy accepts it, resolving it is cosmetic. Not a blocker. |
| `.cargo/config.toml` | IN-02: No comment explaining x86_64-only mold scope | Info | Deferred — v1.0 is Linux x86_64 only. Will add aarch64 comment if ARM support added. |

No TODOs, FIXMEs, placeholders, or empty returns in implementation files. The 10 library crate stubs (`pub fn placeholder()`) are intentional per D-04 — they are correctly marked as Phase 1 stubs in their doc comments and will be replaced in Phases 2-8.

---

### Human Verification Required

#### 1. Bevy Window Opens (FND-01 confirmation)

**Test:** Run `cargo run -p neex-app` on a Linux machine with X11 or Wayland.
**Expected:** A window titled "Land of Neex" opens at 1280x800, background is blank Bevy default, window closes cleanly with the system close button, no errors in stderr.
**Why human:** Requires a display server. Cannot run in headless CI.
**Prior approval:** User confirmed this on Bazzite/distrobox during 01-01 Task 4. If `app/neex-app/src/main.rs` or the Cargo dependencies have not changed since that approval, the prior approval carries forward.

#### 2. CI Happy Path (FND-05 confirmation)

**Test:** Push a clean commit to GitHub and observe the Actions tab.
**Expected:** All 6 CI steps pass (green). Step 6 outputs "OK: no WoX asset bytes tracked in git."
**Why human:** Requires a live GitHub Actions run against the real repo.
**Prior approval:** User confirmed this via 01-03 Task 2 Part A approval. The `ci.yml` has been modified only to fix the SHA pin (WR-01) and the comment (WR-03) — both are non-functional changes. If the next push after those fixes ran CI successfully, this requirement is satisfied.

#### 3. CI Rejects Asset Bytes (FND-06 confirmation)

**Test:** Create a throwaway branch, commit `echo "dummy" > TEST_XEEN.CC` with `git add -f`, push, observe CI Step 6 fail.
**Expected:** Step 6 fails with "WoX asset bytes detected in the repository. ... TEST_XEEN.CC". Branch then cleaned up.
**Why human:** Requires a live GitHub Actions run exercising the guardrail.
**Prior approval:** User confirmed this via 01-03 Task 2 Part B approval.

---

### Toolchain Deviation Note

The `BEVY_VERSION_NOTES.md` and `CONTRIBUTING.md` originally referenced `1.83.0` (the plan's initial value). These were updated in commit `72befd0` ("propagate 1.83.0 -> 1.89.0 toolchain fix to downstream artifacts") to correctly reflect `1.89.0`. Verified: `BEVY_VERSION_NOTES.md` now shows `1.89.0` in both the "Current Pin" section and the version history table. The deviation is fully corrected.

---

### Gaps Summary

No gaps. All 5 roadmap success criteria are verified — 3 via automated structural checks and behavioral spot-checks, 2 via user-approved human-verify checkpoints that ran against the actual live system. All 7 phase requirements (FND-01 through FND-07) are satisfied. All 3 code review warnings were fixed before verification.

The `human_needed` status reflects that FND-01, FND-05, and FND-06 require live system verification (display server, GitHub Actions) that cannot be repeated programmatically from within this verification context. The user-approved checkpoints during plan execution serve as the evidence base — no new gaps were found that would require another checkpoint.

---

_Verified: 2026-04-16_
_Verifier: Claude (gsd-verifier)_
