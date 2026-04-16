---
phase: 01-foundations
plan: "02"
subsystem: docs-legal
tags: [docs, legal, provenance, policy, foundations]
depends_on:
  requires: []
  provides: [PROVENANCE.md, CONTRIBUTING.md, BEVY_VERSION_NOTES.md, README.md]
  affects: [all contributors, future phases citing spec sources]
tech_stack:
  added: []
  patterns: [two-tier-source-policy, per-crate-citation-table, milestone-boundary-versioning]
key_files:
  created:
    - PROVENANCE.md
    - CONTRIBUTING.md
    - BEVY_VERSION_NOTES.md
    - README.md
  modified: []
decisions:
  - "Phrasing and section ordering are Claude's discretion (D-03); policy content is locked from 01-CONTEXT.md"
  - "CONTRIBUTING.md split into three hard rules (legal provenance, Bevy version discipline, no committed assets) for clarity"
  - "BEVY_VERSION_NOTES.md includes plugin compatibility notes table to document future adoption points"
  - "README.md Bring Your Own WoX section lists all five v1.0 install detection paths from INST-01"
metrics:
  duration: "3m 35s"
  completed_date: "2026-04-16"
  tasks_completed: 3
  files_created: 4
requirements_satisfied: [FND-03, FND-04, FND-07]
---

# Phase 1 Plan 2: Legal Docs Summary

**One-liner:** Four committed policy docs encoding clean-room legal posture (two-tier source policy), Bevy version discipline (0.18 caret, milestone-boundary upgrades), and GitHub landing page.

---

## What Was Built

Four markdown files at the repo root constituting the project's legal, provenance, and onboarding documentation layer:

| File | Lines | Purpose |
|------|-------|---------|
| `PROVENANCE.md` | 144 | Two-tier source policy + 11-row per-crate citation table + PR disclosure requirement + incident response |
| `CONTRIBUTING.md` | 152 | Three hard rules + dev setup (mold, rust-toolchain, dev-fast) + Conventional Commits style + PR checklist |
| `BEVY_VERSION_NOTES.md` | 82 | 0.18 caret pin rationale + milestone-boundary cadence + initial version-history row |
| `README.md` | 186 | Project intro + build/run instructions + mold setup + BYO-WoX section + policy links + license |
| **Total** | **564** | |

---

## Per-Crate Table Confirmation

PROVENANCE.md per-crate citation table contains all 11 required crates:

- wox-install (Phase 2) — stub placeholder
- wox-archive (Phase 2) — stub placeholder
- wox-map (Phase 3) — stub placeholder
- wox-sprite (Phase 3) — stub placeholder
- wox-text (Phase 3+) — stub placeholder
- neex-assets (Phase 4) — N/A (Bevy integration)
- neex-world (Phase 6) — N/A (engine wiring)
- neex-render (Phase 5) — N/A (engine wiring)
- neex-input (Phase 8) — N/A (engine wiring)
- neex-engine (Phase 6+) — N/A (aggregator)
- neex-app (Phase 1+) — N/A (binary entry point)

---

## Decisions Folded

- **D-03 (wording discretion):** Phrasing is Claude's throughout all four docs; policy content (tier definitions, banned sources, rule text) is locked from 01-CONTEXT.md
- **D-15 (license):** MIT OR Apache-2.0 dual license documented in README, CONTRIBUTING.md, and policy links
- **D-17 (README content):** One-paragraph intro, clone/build/run, BYO-WoX notice with all five install paths, mold install, links to CONTRIBUTING + PROVENANCE + .planning/PROJECT.md
- **D-18 (commit style):** Informal Conventional Commits documented in CONTRIBUTING.md with scope conventions and no-commitlint rationale

---

## Requirements Satisfied

- **FND-03:** `PROVENANCE.md` delivers two-tier source policy, per-crate citation table (11 rows), and PR citation requirement section
- **FND-04:** `CONTRIBUTING.md` delivers anti-ScummVM-.cpp rule, anti-Bevy-git= rule, PR description per-module citation requirement
- **FND-07:** `BEVY_VERSION_NOTES.md` delivers pinned caret 0.18, milestone-boundary upgrade cadence, and initial version-history table row

---

## Stylistic Choices Under Discretion

Future contributors should know:

1. **PROVENANCE.md "N/A" rows:** Engine-integration crates (neex-*) are marked N/A rather than stub because they don't decode WoX formats. The tainted-tier rule still applies to all contributors on all crates.

2. **CONTRIBUTING.md hard rule ordering:** Legal provenance is Rule 1 (highest priority), then Bevy version discipline, then no committed assets. This ordering signals what the project considers most load-bearing.

3. **BEVY_VERSION_NOTES.md plugin table:** Added a plugin compatibility notes table to document future ecosystem crate adoption points. This is a forward-looking addition not in the strict plan spec, but consistent with the document's "write what migration work is pending" purpose.

4. **README.md Bring Your Own WoX paths:** Listed all five INST-01 install detection paths even though Phase 2 hasn't shipped yet — sets reader expectations immediately, consistent with 01-CONTEXT.md Specific Ideas.

---

## Deviations from Plan

None - plan executed exactly as written. BEVY_VERSION_NOTES.md plugin compatibility table is a minor addition within discretion scope (the doc's stated purpose is to track migration work pending, which includes future plugin adoption). Not a deviation.

---

## Threat Surface Scan

No new network endpoints, auth paths, file access patterns, or schema changes at trust boundaries. These are documentation files only. The threat mitigations (T-01-06 through T-01-09) documented in the plan's threat register are satisfied by the documents' content:

- T-01-06: PROVENANCE.md per-crate citation table + PR disclosure requirement
- T-01-07: CONTRIBUTING.md Hard Rule 3 (no committed WoX assets)
- T-01-08: CONTRIBUTING.md Hard Rule 2 (no Bevy git deps) + BEVY_VERSION_NOTES.md
- T-01-09: CONTRIBUTING.md Hard Rule 1 + PROVENANCE.md PR Citation Requirement

---

## Self-Check: PASSED

Files exist:
- PROVENANCE.md: 144 lines (min 60 required)
- CONTRIBUTING.md: 152 lines (min 40 required)
- BEVY_VERSION_NOTES.md: 82 lines (min 30 required)
- README.md: 186 lines (min 50 required)

Commits exist:
- c1cd170: Task 1 - PROVENANCE.md
- 4125c53: Task 2 - CONTRIBUTING.md + BEVY_VERSION_NOTES.md
- 1adbda7: Task 3 - README.md

All 11 crates confirmed in PROVENANCE.md per-crate table.
All inter-document links confirmed (README -> CONTRIBUTING/PROVENANCE/BEVY_VERSION_NOTES; CONTRIBUTING -> PROVENANCE/BEVY_VERSION_NOTES).
No phrasing implying shipping WoX assets in README.md.
