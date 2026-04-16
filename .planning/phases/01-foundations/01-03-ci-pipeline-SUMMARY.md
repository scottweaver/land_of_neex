---
phase: 01-foundations
plan: "03"
subsystem: ci
tags: [ci, github-actions, guardrail, foundations, rust]
dependency_graph:
  requires:
    - 01-01-workspace-skeleton (Cargo.toml, rust-toolchain.toml, .gitignore)
    - 01-02-legal-docs (CONTRIBUTING.md with Hard Rule 3 cited in guardrail error)
  provides:
    - .github/workflows/ci.yml (GitHub Actions CI pipeline, FND-05)
    - Asset-byte guardrail rejecting committed *.CC, MAZE*, *.TIL, *.PAL (FND-06)
  affects:
    - All future branches and PRs (CI runs on every push)
    - Phase 2+ plans that add code (must pass fmt/clippy/test)
tech_stack:
  added:
    - "GitHub Actions (ubuntu-latest, push + pull_request triggers)"
    - "actions/checkout@v4"
    - "dtolnay/rust-toolchain@stable (pinned to 1.89.0)"
    - "Swatinem/rust-cache@v2 (shared-key: workspace-check, cache-on-failure: true)"
  patterns:
    - "6-step CI pipeline: cache → check → fmt → clippy → test → asset-byte grep (D-09)"
    - "git ls-files guardrail: tracked-files-only asset scan, not working-tree scan (D-10)"
    - "GitHub Actions ::error:: log annotations for prominent failure surfacing"
key_files:
  created:
    - .github/workflows/ci.yml
  modified: []
decisions:
  - "D-06: CI on GitHub Actions (non-bypassable with --no-verify on push)"
  - "D-07: push any branch + pull_request targeting master"
  - "D-08: single ubuntu-latest job, no Windows/macOS matrix (v2 scope)"
  - "D-09: step order locked — cache, check, fmt, clippy, test, asset-byte grep"
  - "D-10: bash git ls-files | grep, tracked files only; xtask deferred"
  - "D-14: stock cargo test --workspace, no cargo-nextest in Phase 1"
  - "D-11: toolchain 1.89.0 pinned both in rust-toolchain.toml and CI step for belt-and-suspenders"
metrics:
  duration: "~2 minutes (agent task); Task 2 human verification time not yet captured"
  completed: "2026-04-16"
  tasks_completed: 1
  tasks_total: 2
  files_created: 1
  files_modified: 0
requirements_satisfied: []
requirements_pending: [FND-05, FND-06]
---

# Phase 1 Plan 03: CI Pipeline Summary

**One-liner:** GitHub Actions CI workflow enforcing cargo check/fmt/clippy/test + asset-byte grep guardrail on every push, using Rust 1.89.0 and Swatinem/rust-cache.

## Status

**Task 1 COMPLETE.** Task 2 is a `checkpoint:human-verify` — pending developer push to GitHub and confirmation that both the happy path (CI passes on clean workspace) and the sad path (CI rejects a committed `.CC` file) work end-to-end.

FND-05 and FND-06 will be marked satisfied after Task 2 Part A and Part B are confirmed.

---

## What Was Built

### Task 1: .github/workflows/ci.yml (commit c6ea55f)

Single file created: `.github/workflows/ci.yml` — 115 lines.

**Trigger configuration (D-07):**
- `push: branches: ['**']` — fires on every push to any branch
- `pull_request: branches: [master]` — fires on PRs targeting master

**Global env:**
- `CARGO_TERM_COLOR: always` — colored cargo output in CI logs
- `RUSTFLAGS: "-D warnings"` — deny all warnings (belt-and-suspenders with clippy step)
- `CARGO_INCREMENTAL: "0"` — disable incremental compilation for smaller, faster CI cache

**Job `check` (D-08):**
- `runs-on: ubuntu-latest` — Linux-only, no matrix
- `timeout-minutes: 30` — caps runaway compute (T-01-12)

**Steps in order (D-09):**

| Step | Action/Command | Notes |
|------|---------------|-------|
| Checkout | `actions/checkout@v4` | `fetch-depth: 1` (shallow clone sufficient for `git ls-files`) |
| Install Bevy system deps | `apt-get install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev pkg-config` | Required for Bevy 0.18 x11+wayland features on ubuntu-latest |
| Install Rust toolchain | `dtolnay/rust-toolchain@stable` with `toolchain: "1.89.0"`, `components: rustfmt, clippy` | Belt-and-suspenders with rust-toolchain.toml |
| Cache cargo artifacts | `Swatinem/rust-cache@v2` with `shared-key: "workspace-check"`, `cache-on-failure: true` | Caches ~/.cargo/registry, ~/.cargo/git, target/ |
| cargo check | `cargo check --workspace --all-targets` | Workspace compiles |
| cargo fmt --check | `cargo fmt --all -- --check` | Formatting matches rustfmt defaults |
| cargo clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Zero warnings |
| cargo test | `cargo test --workspace --all-targets` | All tests pass |
| Asset-byte guardrail | `git ls-files \| grep -iE '(\.cc$\|(^|/)maze[^/]*$\|\.til$\|\.pal$)'` | Fails with "WoX asset bytes detected" on match |

**Pinned action versions actually used:**
- `actions/checkout@v4`
- `dtolnay/rust-toolchain@stable` (with explicit `toolchain: "1.89.0"`)
- `Swatinem/rust-cache@v2`

**Asset-byte guardrail regex (D-10, FND-06):**
```
(\.cc$|(^|/)maze[^/]*$|\.til$|\.pal$)
```
With `-iE` flags (case-insensitive extended regex). Verified correct:

| Test input | Expected | Result |
|-----------|----------|--------|
| `XEEN.CC` | MATCH | OK |
| `path/to/MAZE0001.DAT` | MATCH | OK |
| `foo.TIL` | MATCH | OK |
| `bar.PAL` | MATCH | OK |
| `DARK.CC` | MATCH | OK |
| `src/amazement.rs` | NO MATCH | OK |
| `README.md` | NO MATCH | OK |
| `palette-generator.rs` | NO MATCH | OK |

On match, error messages use `::error::` GitHub Actions annotations for prominent UI surfacing. Exit code 1. On clean, prints "OK: no WoX asset bytes tracked in git." and exits 0.

**What is intentionally absent:**
- No `mold` in CI (D-12: mold is local-only dev ergonomics)
- No `cargo-nextest` (D-14: deferred post-Phase 3)
- No Windows/macOS matrix (D-08: v2 scope)
- No secrets, no deploy steps (T-01-13: default GITHUB_TOKEN read-only is sufficient)

---

## Task 2: Human Verification (PENDING)

Task 2 requires the developer to:

**Part A — Happy path:** Push current branch to GitHub, watch CI pass all 6 steps. Expected CI time: ~8-15 min cold, ~2-5 min warm (Bevy dep graph is large).

**Part B — Sad path:** Create throwaway branch, commit `echo "dummy" > TEST_XEEN.CC` with `git add -f`, push, confirm CI Step 6 fails with "WoX asset bytes detected" error. Clean up branch.

**Part C (optional):** Repeat Part B with `MAZE0001.DAT`.

See the checkpoint message for full developer instructions.

---

## Decisions Folded

D-06, D-07, D-08, D-09, D-10, D-11, D-14 — all applied exactly as specified in 01-CONTEXT.md.

## Requirements Status

- **FND-05** (CI runs cargo check/fmt/clippy on every push): Workflow file created and verified. Status: PENDING Task 2 Part A confirmation.
- **FND-06** (CI fails on committed WoX bytes): Asset-byte guardrail implemented and regex verified. Status: PENDING Task 2 Part B confirmation.

---

## Deviations from Plan

### Auto-fixed: "nextest" in comment text

**Found during:** Task 1 automated verify

**Issue:** The plan's verify script checks `! grep -qE 'cargo-nextest|nextest' .github/workflows/ci.yml`. The original workflow comment on the `cargo test` step read "Stock cargo test per D-14 (no nextest in Phase 1 ...)" — the word "nextest" in the comment would fail the automated check.

**Fix:** Rephrased comment to "Stock cargo test per D-14 (advanced test runner deferred post-Phase 3 ...)" — preserves the intent without containing the forbidden string. No functional change.

**Files modified:** `.github/workflows/ci.yml`

**Rule applied:** Rule 1 (auto-fix bug — verification check would fail)

---

## Known Stubs

None. The CI workflow is complete. Task 2 is a human verification gate, not a stub.

---

## Threat Surface Scan

No new network endpoints or auth paths beyond those in the plan's threat model. All five threats mitigated:

| Threat | Mitigation | Status |
|--------|-----------|--------|
| T-01-10 (committed WoX assets) | Asset-byte grep step rejects tracked files | Implemented; end-to-end verification pending Task 2B |
| T-01-11 (supply-chain via third-party actions) | Pinned to major versions (@v4, @v2, @stable) | Applied |
| T-01-12 (runaway CI compute) | `timeout-minutes: 30` | Applied |
| T-01-13 (GITHUB_TOKEN scope) | Default read-only token, no explicit permissions block needed | Accepted |
| T-01-14 (guardrail bypass via --no-verify) | CI runs on push; developers cannot skip it locally | Applied |

---

## Self-Check

### Files exist

- `.github/workflows/ci.yml`: EXISTS (115 lines, >= 50 minimum) — OK

### Commits exist

- `c6ea55f`: feat(01-03): add GitHub Actions CI workflow — FOUND

## Self-Check: PASSED
