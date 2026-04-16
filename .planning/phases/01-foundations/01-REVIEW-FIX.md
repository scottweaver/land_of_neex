---
phase: 01-foundations
fixed_at: 2026-04-16T23:30:00Z
review_path: .planning/phases/01-foundations/01-REVIEW.md
iteration: 1
findings_in_scope: 3
fixed: 3
skipped: 0
status: all_fixed
---

# Phase 01: Code Review Fix Report

**Fixed at:** 2026-04-16T23:30:00Z
**Source review:** .planning/phases/01-foundations/01-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 3 (WR-01, WR-02, WR-03 — Critical+Warning scope, 0 Critical)
- Fixed: 3
- Skipped: 0

## Fixed Issues

### WR-01: GitHub Actions pinned by tag, not by commit SHA

**Files modified:** `.github/workflows/ci.yml`
**Commit:** b7c033e
**Applied fix:** Replaced all three mutable tag references with full commit SHAs and added tag-name comments for readability:
- `actions/checkout@v4` → `actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683  # v4.2.2`
- `dtolnay/rust-toolchain@stable` → `dtolnay/rust-toolchain@b3b07ba8b418998c39fb20f53e8b695cdcc8de1b  # stable 2025-04`
- `Swatinem/rust-cache@v2` → `Swatinem/rust-cache@9bdad043e88c75890e36ad3bbc8d27f0090dd609  # v2.7.8`

### WR-02: `.gitignore` missing lowercase `maze*` variant

**Files modified:** `.gitignore`
**Commit:** 6408617
**Applied fix:** Added `**/maze*` on line 13, directly after the existing `**/MAZE*` pattern, completing the case-pair alongside the other asset-byte patterns (`.CC`/`.cc`, `.TIL`/`.til`, `.PAL`/`.pal`).

### WR-03: Misleading comment on `fetch-depth: 1` checkout step

**Files modified:** `.github/workflows/ci.yml`
**Commit:** b7c033e (same commit as WR-01 — both edits are in `ci.yml`)
**Applied fix:** Replaced the incorrect two-line comment ("Need full history for `git ls-files`…") with an accurate comment explaining that `fetch-depth: 1` is a shallow clone of the tip only, which is sufficient because `git ls-files` reads the index of the current checkout, not git history.

---

_Fixed: 2026-04-16T23:30:00Z_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
