---
phase: 01-foundations
reviewed: 2026-04-16T23:21:08Z
depth: standard
files_reviewed: 33
files_reviewed_list:
  - .cargo/config.toml
  - .github/workflows/ci.yml
  - .gitignore
  - BEVY_VERSION_NOTES.md
  - Cargo.toml
  - CONTRIBUTING.md
  - LICENSE-APACHE
  - LICENSE-MIT
  - PROVENANCE.md
  - README.md
  - app/neex-app/Cargo.toml
  - app/neex-app/src/main.rs
  - crates/neex-assets/Cargo.toml
  - crates/neex-assets/src/lib.rs
  - crates/neex-engine/Cargo.toml
  - crates/neex-engine/src/lib.rs
  - crates/neex-input/Cargo.toml
  - crates/neex-input/src/lib.rs
  - crates/neex-render/Cargo.toml
  - crates/neex-render/src/lib.rs
  - crates/neex-world/Cargo.toml
  - crates/neex-world/src/lib.rs
  - crates/wox-archive/Cargo.toml
  - crates/wox-archive/src/lib.rs
  - crates/wox-archive/tests/fixtures/README.md
  - crates/wox-install/Cargo.toml
  - crates/wox-install/src/lib.rs
  - crates/wox-map/Cargo.toml
  - crates/wox-map/src/lib.rs
  - crates/wox-sprite/Cargo.toml
  - crates/wox-sprite/src/lib.rs
  - crates/wox-text/Cargo.toml
  - crates/wox-text/src/lib.rs
  - rust-toolchain.toml
findings:
  critical: 0
  warning: 3
  info: 2
  total: 5
status: issues_found
---

# Phase 01: Code Review Report

**Reviewed:** 2026-04-16T23:21:08Z
**Depth:** standard
**Files Reviewed:** 33
**Status:** issues_found

## Summary

Phase 1 delivers a well-structured workspace skeleton. The Cargo workspace,
rust-toolchain pin, stub crates (intentional per D-04), legal documents,
PROVENANCE two-tier policy, and the neex-app Bevy 0.18 window boot are all
sound. No hardcoded secrets, no git dependencies, no supply-chain injection
vectors in run-steps.

Three issues warrant attention before the phase is closed:

1. All three GitHub Actions are tag-pinned (`@v4`, `@stable`, `@v2`) rather
   than SHA-pinned — a supply-chain risk if any action tag is force-pushed.
2. The `.gitignore` is missing a lowercase variant for `maze*` patterns,
   creating a gap between what `.gitignore` blocks and what the CI guardrail
   catches.
3. The `fetch-depth: 1` checkout step carries a comment that says the opposite
   of what the setting does, which will mislead the next person who reads it.

The 10 stub library crates are intentionally minimal per D-04 and are not
flagged.

---

## Warnings

### WR-01: GitHub Actions pinned by tag, not by commit SHA

**File:** `.github/workflows/ci.yml:29`, `:51`, `:59`

**Issue:** All three third-party actions are pinned to mutable tags:

```yaml
uses: actions/checkout@v4           # line 29
uses: dtolnay/rust-toolchain@stable # line 51
uses: Swatinem/rust-cache@v2        # line 59
```

A tag such as `@v4` or `@v2` can be force-pushed by the action author at any
time, silently replacing the code that runs in CI with arbitrary code that
has write access to `GITHUB_TOKEN` and the build environment. This is a
well-documented supply-chain attack vector (GitHub's own security hardening
guide recommends SHA pinning for all third-party actions).

**Fix:** Pin each action to the full commit SHA of the version you intend to
use, with a comment recording the tag for human readability:

```yaml
- name: Checkout
  uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683  # v4.2.2

- name: Install Rust toolchain
  uses: dtolnay/rust-toolchain@b3b07ba8b418998c39fb20f53e8b695cdcc8de1b  # stable 2025-04

- name: Cache cargo artifacts
  uses: Swatinem/rust-cache@9bdad043e88c75890e36ad3bbc8d27f0090dd609  # v2.7.8
```

Retrieve current SHAs with:
```
gh api /repos/actions/checkout/git/ref/tags/v4 | jq .object.sha
gh api /repos/dtolnay/rust-toolchain/git/ref/tags/stable | jq .object.sha
gh api /repos/Swatinem/rust-cache/git/ref/tags/v2 | jq .object.sha
```

Note: `dtolnay/rust-toolchain@stable` uses a `toolchain: "1.89.0"` override
so the installed channel is already pinned — the exposure is limited to the
action's own setup script. Still worth pinning for defense in depth.

---

### WR-02: `.gitignore` missing lowercase `maze*` variant on Linux case-sensitive filesystems

**File:** `.gitignore:12`

**Issue:** The `.gitignore` guards for the MAZE pattern are:

```
**/MAZE*
```

On Linux, `git`'s `.gitignore` matching is case-sensitive by default (it
follows the filesystem). The pattern `**/MAZE*` will not match `maze0001.dat`
or `mazeXXXX.mob` if a developer's game files use lowercase names. The CI
guardrail (`.github/workflows/ci.yml:104`) uses `grep -iE` (case-insensitive)
and would catch such files — but only after they are already staged and
checked in to git. The `.gitignore` is meant to be the first-line prevention
layer; a lowercase-named MAZE file would bypass it and reach the CI guardrail
only at push time.

**Fix:** Add a lowercase variant alongside the existing uppercase pattern:

```gitignore
# WoX asset bytes — defense-in-depth (FND-06 CI grep is the authoritative gate)
**/*.CC
**/*.cc
**/MAZE*
**/maze*
**/*.TIL
**/*.til
**/*.PAL
**/*.pal
```

Alternatively, configure core.ignorecase = false explicitly in `.git/config`
(repo-scoped) and add a single case-insensitive pattern, but the explicit
pair is more portable.

---

### WR-03: Misleading comment on `fetch-depth: 1` checkout step

**File:** `.github/workflows/ci.yml:31-33`

**Issue:** The comment directly contradicts the setting:

```yaml
- name: Checkout
  uses: actions/checkout@v4
  with:
    # Need full history for `git ls-files` to enumerate tracked files
    # accurately in the asset-byte grep step.
    fetch-depth: 1
```

The comment claims full history is needed, but `fetch-depth: 1` produces a
*shallow* clone of only the tip commit — the opposite of full history.
`git ls-files` operates on the index of the current working tree checkout,
not on git history, so `fetch-depth: 1` is functionally correct and
sufficient for the asset-byte grep. The comment is simply wrong and will
mislead future maintainers.

**Fix:** Replace the misleading comment with an accurate one:

```yaml
- name: Checkout
  uses: actions/checkout@v4
  with:
    # fetch-depth: 1 (shallow clone, tip only) is sufficient for the
    # asset-byte guardrail step — `git ls-files` reads the index of the
    # current checkout, not git history.
    fetch-depth: 1
```

---

## Info

### IN-01: Redundant explicit import alongside `bevy::prelude::*` glob

**File:** `app/neex-app/src/main.rs:7-8`

**Issue:** `Window` and `WindowPlugin` are both re-exported by
`bevy::prelude` (via `bevy_window::prelude`) and are also explicitly imported:

```rust
use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin};
```

The explicit import from `bevy::window` resolves to the same items as the
glob and takes precedence for name resolution. This is not a bug — Rust
handles this correctly — but it is redundant noise. Clippy may or may not
flag it depending on whether the glob contribution is seen as "unused."

**Fix:** Remove the explicit import and rely on the glob, which is the
idiomatic Bevy pattern:

```rust
use bevy::prelude::*;
```

`Window` and `WindowPlugin` are included in `bevy::prelude` in Bevy 0.18.

---

### IN-02: `mold` linker config applies only to `x86_64-unknown-linux-gnu` (intentional, but worth documenting scope)

**File:** `.cargo/config.toml:5-6`

**Issue:** The mold linker is configured only for the x86-64 Linux target:

```toml
[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

v1.0 is Linux-only per D-08, and this is the correct scope. However, if a
contributor builds on an `aarch64-unknown-linux-gnu` machine (e.g., ARM
Raspberry Pi, Ampere cloud instance) or cross-compiles, mold will not be
engaged even if it is installed — and there is no comment explaining why
aarch64 is excluded.

This is intentional and appropriate for Phase 1, but the absence of a comment
explaining the deliberate scope (rather than an oversight) makes it look like
a gap. No action required if v1.0 truly targets x86-64 only; a one-line
comment clarifying the scope would prevent future "why isn't mold picking up
on my ARM box" confusion.

**Fix (optional):** Add a clarifying comment:

```toml
# mold linker for fast Linux incremental builds — x86-64 only (v1.0 target).
# Requires `mold` on PATH — see README.md "Setting up mold".
# For aarch64-unknown-linux-gnu, add a matching [target.aarch64-unknown-linux-gnu]
# block when/if ARM support is added.
[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

---

## Items Confirmed Clean

The following security-sensitive areas were explicitly checked and found
clean:

- **No git dependencies** in any `Cargo.toml` — all deps use caret version
  ranges. Hard Rule 2 (D-11) is satisfied.
- **No hardcoded secrets** in any source file.
- **No script injection** in CI `run:` steps — all `run:` blocks use fixed
  commands with no user-controlled interpolation.
- **Asset-byte guardrail** logic is correct: `set -eo pipefail` with `|| true`
  on the grep is the right pattern to capture "no matches" as empty string
  rather than exit 1.
- **`.gitignore` uppercase coverage** is complete for `.CC`, `.TIL`, `.PAL`
  with both upper and lower variants. Only `MAZE*`/`maze*` has the gap noted
  in WR-02.
- **Workspace resolver = 2** is set, which is required for Bevy 0.18 feature
  unification to work correctly.
- **All 10 stub crates** follow the D-04 pattern: one `pub fn placeholder()`
  and one trivial `#[test]`. No issues.
- **`dev-fast` feature** correctly isolates `bevy/dynamic_linking` behind an
  opt-in feature with no `default = ["dev-fast"]` — it cannot accidentally
  ship in release builds.
- **`rust-toolchain.toml`** correctly pins `channel = "1.89.0"` matching the
  `toolchain:` field in the CI step.

---

_Reviewed: 2026-04-16T23:21:08Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
