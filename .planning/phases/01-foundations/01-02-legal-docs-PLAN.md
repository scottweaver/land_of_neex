---
phase: 01-foundations
plan: 02
type: execute
wave: 1
depends_on: []
files_modified:
  - PROVENANCE.md
  - CONTRIBUTING.md
  - BEVY_VERSION_NOTES.md
  - README.md
autonomous: true
requirements: [FND-03, FND-04, FND-07]
tags: [docs, legal, provenance, policy, foundations]
must_haves:
  truths:
    - "Developer can open PROVENANCE.md and see the two-tier source policy (spec-tier vs tainted-tier) with per-crate citation table"
    - "Developer can open CONTRIBUTING.md and see the anti-ScummVM-.cpp rule, anti-Bevy-git= rule, and PR description per-module citation requirement"
    - "Developer can open BEVY_VERSION_NOTES.md and see pinned caret 0.18, milestone-boundary upgrade cadence, and a version-history table with the initial row"
    - "Developer can open README.md and see project intro, clone/build/run instructions, BYO-WoX notice, mold install guidance, and links to the three policy docs"
    - "An auditor (or future contributor) can grep across the four docs and confirm zero references to ScummVM .cpp source as an allowed reading"
  artifacts:
    - path: "PROVENANCE.md"
      provides: "Two-tier source policy and per-crate citation table (FND-03)"
      contains: "Spec tier"
      min_lines: 60
    - path: "CONTRIBUTING.md"
      provides: "Anti-ScummVM-.cpp and anti-Bevy-git= rules plus PR requirements (FND-04)"
      contains: "ScummVM"
      min_lines: 40
    - path: "BEVY_VERSION_NOTES.md"
      provides: "Pinned 0.18 caret policy + milestone-boundary upgrade cadence (FND-07)"
      contains: "0.18"
      min_lines: 30
    - path: "README.md"
      provides: "Project intro, setup instructions, BYO-WoX notice, mold install, policy links"
      contains: "Land of Neex"
      min_lines: 50
  key_links:
    - from: "README.md"
      to: "PROVENANCE.md"
      via: "markdown link"
      pattern: "\\[.*\\]\\(PROVENANCE\\.md\\)"
    - from: "README.md"
      to: "CONTRIBUTING.md"
      via: "markdown link"
      pattern: "\\[.*\\]\\(CONTRIBUTING\\.md\\)"
    - from: "PROVENANCE.md per-crate table"
      to: "workspace crates"
      via: "row per crate (11 rows)"
      pattern: "wox-install|wox-archive|wox-map|wox-sprite|wox-text|neex-"
    - from: "BEVY_VERSION_NOTES.md"
      to: "Cargo.toml bevy pin"
      via: "documented version match"
      pattern: "0\\.18"
---

<objective>
Create the four committed legal, provenance, and documentation files that encode Phase 1's retrofit-expensive policy decisions: `PROVENANCE.md` (two-tier source policy, per-module citation table), `CONTRIBUTING.md` (anti-ScummVM-`.cpp` + anti-Bevy-`git=` rules, PR description requirements), `BEVY_VERSION_NOTES.md` (pinned caret `0.18`, milestone-boundary upgrade cadence, version history table), and `README.md` (project intro, clone/build/run, BYO-WoX, mold install, policy links).

Purpose: These documents codify the project's clean-room legal posture (Pitfall 1), Bevy version discipline (Pitfall 6, 11), and contributor expectations — preventing the top failure modes that are cheap to establish now and expensive to retrofit. `PROVENANCE.md`'s per-crate citation table establishes the format Phase 2+ fills with real citations rather than inventing the table later.

Output: Four markdown files at the repo root, committed and discoverable from the GitHub landing page.
</objective>

<execution_context>
@$HOME/.claude/get-shit-done/workflows/execute-plan.md
@$HOME/.claude/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/PROJECT.md
@.planning/ROADMAP.md
@.planning/REQUIREMENTS.md
@.planning/phases/01-foundations/01-CONTEXT.md
@.planning/research/PITFALLS.md
@.planning/research/STACK.md
@.planning/research/ARCHITECTURE.md
@.planning/research/SUMMARY.md

<interfaces>
<!-- Policy decisions from 01-CONTEXT.md that these docs must encode verbatim. -->

From D-15 (license): MIT OR Apache-2.0 dual.
From D-17 (README): one-paragraph intro, clone/build/run, BYO-WoX notice, mold install, links to CONTRIBUTING + PROVENANCE + .planning/PROJECT.md.
From D-11 (toolchain): rust-toolchain.toml pinning 1.83.0 — document for contributors.
From D-12 (mold): .cargo/config.toml assumes mold; README must document install + fallback.
From D-13 (dev-fast): Bevy dynamic_linking behind `--features dev-fast` — README must show both commands.
From Pitfall 1 (two-tier policy):
  - Spec tier (safe): wiki/OpenXeen/XeenTools/woxar/hex-editor/DOSBox observation/ScummVM `.h` headers
  - Tainted tier (forbidden while implementing): ScummVM `.cpp`/`.inl` under engines/mm/xeen/
From Pitfall 6/11 (Bevy pinning): caret `0.18`, milestone-boundary bumps only, no `git =` deps.
From CONTRIBUTING rules: PR description must cite spec-tier source per changed module; no `// matches scummvm behavior` comments; no git-dep Bevy; commit style is informal Conventional Commits (D-18).

<crate_list>
The 11 crates (for PROVENANCE.md per-crate citation table):
- wox-install (Phase 2)
- wox-archive (Phase 2)
- wox-map (Phase 3)
- wox-sprite (Phase 3)
- wox-text (Phase 3+)
- neex-assets (Phase 4)
- neex-world (Phase 6)
- neex-render (Phase 5)
- neex-input (Phase 8)
- neex-engine (Phase 6+)
- neex-app (Phase 1+)
</crate_list>
</interfaces>
</context>

<tasks>

<task type="auto" tdd="false">
  <name>Task 1: Write PROVENANCE.md with two-tier source policy and per-crate citation table</name>
  <read_first>
    - .planning/phases/01-foundations/01-CONTEXT.md (D-03 discretion note on wording; canonical refs list)
    - .planning/research/PITFALLS.md §Pitfall 1 (GPL-3 contamination rules)
    - .planning/research/SUMMARY.md §Critical Pitfalls item 1 (for the consolidated rules statement)
    - REQUIREMENTS.md §Foundations FND-03 (authoritative acceptance criteria)
  </read_first>
  <files>PROVENANCE.md</files>
  <behavior>
    - Document states explicitly that spec-tier sources (wiki, OpenXeen, XeenTools, woxar, hex-editor, DOSBox observation, ScummVM `.h` header files) are safe to cite
    - Document states explicitly that tainted-tier sources (ScummVM `.cpp`, `.inl` files under `engines/mm/xeen/`) must not be read while implementing
    - Per-crate citation table has one row per crate (11 rows) with columns for crate, primary spec sources, status
    - Phase 1 rows use "N/A — stub, no format code yet" where applicable, establishing the table format for Phase 2+ to fill
  </behavior>
  <action>
Write `PROVENANCE.md` at the repo root with the exact structure and content below. Phrasing is Claude's discretion (D-03 note), but the policy itself is locked.

```markdown
# Provenance — Land of Neex

**Purpose:** Document where every World of Xeen format implementation in this
repository came from. This is the counsel-ready paper trail that proves Land
of Neex is a clean-room reimplementation, not a line-by-line port of any
GPL-3 codebase.

**Authoritative:** If this document and implementation disagree, this document
wins — the implementation is the defect.

**Updated:** 2026-04-16 (Phase 1 established; per-crate rows populated as later
phases land)

---

## Two-Tier Source Policy

All format-level knowledge used to implement Land of Neex comes from one of
two tiers. Implementers must track which tier informed each module and cite
sources per-crate in the table below.

### Spec tier — safe to read, safe to cite

Sources in this tier describe WoX's data formats as factual information
about a shipped binary product. They are the canonical references this
project was written from.

- **Xeen Wiki** — https://xeen.fandom.com/ (CC file format, MAZE*.DAT
  format, Sprite File Format, Environment Set, Event Scripting, etc.)
- **OpenXeen (Java)** — https://github.com/busyDuckman/OpenXeen — read as a
  format reference; license verified permissive at Phase 0 (confirm when
  first cited). Do not translate Java code; consult as format documentation.
- **XeenTools** — https://github.com/HiPhish/XeenTools — another open-source
  toolset that corroborates format details.
- **woxar** — https://github.com/FrostyHitoshura/woxar — CC archive tooling
  useful for building golden-file fixtures and cross-checking TOC
  algorithms.
- **Direct hex-editor inspection** of the developer's own `XEEN.CC` / other
  files. First-hand observation of a commercial binary product is research,
  not derivation.
- **DOSBox behavioral observation** — running the original game in DOSBox
  and documenting what it does on screen. Observation is spec-tier.
- **ScummVM C++ header files (`.h` only)** under
  `engines/mm/xeen/` — structural declarations (struct layouts, constant
  names like slot-list names) are spec-tier because they describe format
  facts. **`.cpp` / `.inl` files are NOT spec-tier — see below.**
- **Community writeups, disassembly notes, mailing lists** — cite the URL
  and accessed-date.

### Tainted tier — DO NOT READ while implementing

Sources in this tier are GPL-3 licensed executable code. Reading them in
service of writing equivalent Rust creates derivative-work exposure.

- **ScummVM `.cpp` and `.inl` files** under `engines/mm/xeen/`.
  Specifically includes `interface_scene.cpp` (ordering of the 132/170-slot
  draw lists), all engine-level gameplay logic, and any C++ file expressing
  algorithm or behavior rather than structure. If you have read these
  files recently, you may still contribute to unrelated modules; you must
  not author new code for format decoders whose implementation you read.
- **Any other GPL-3 or copyleft-licensed WoX reimplementation** source.

If a question cannot be answered from spec-tier sources, the answer is:
observe DOSBox running the original, or leave the question open and
document the gap. Reading ScummVM `.cpp` to "just check one detail" is the
exact pattern the policy exists to prevent.

---

## Per-Crate Citation Table

Every crate that decodes a WoX format logs its spec-tier sources here.
Phase 1 populates the table with placeholder rows; subsequent phases add
real citations as modules ship.

| Crate | Phase | Primary spec sources | Status |
|-------|-------|-----------------------|--------|
| wox-install | Phase 2 | XDG Base Directory spec; GOG Linux install path conventions; ScummVM detection heuristics (header-level, `.h` only) | Stub — Phase 1 placeholder. Populated in Phase 2. |
| wox-archive | Phase 2 | Xeen Wiki `CC_File_Format`; `woxar` README/CLI docs (cross-check for TOC+hash); direct hex inspection of developer's `XEEN.CC` | Stub — Phase 1 placeholder. Populated in Phase 2. |
| wox-map | Phase 3 | Xeen Wiki `MAZExxxx.DAT_File_Format`, `.MOB`, `.EVT`, `.HED`, `Event_Scripting`, `Environment_Set`; OpenXeen Java format readers (as reference, no translation) | Stub — Phase 1 placeholder. Populated in Phase 3. |
| wox-sprite | Phase 3 | Xeen Wiki `Sprite_File_Format`, `Environment_Set`; VGA Mode 13h documentation (Wikipedia, VOGONS) | Stub — Phase 1 placeholder. Populated in Phase 3. |
| wox-text | Phase 3+ | Xeen Wiki text-table reference pages; hex inspection of text archive entries | Stub — Phase 1 placeholder. Populated when text features land. |
| neex-assets | Phase 4 | Bevy 0.18 `AssetLoader` / `LoadContext` official docs; Bevy GLTF loader pattern (reference implementation); Bevy Cheat Book asset chapters | N/A — Bevy integration, not a WoX format decoder. |
| neex-world | Phase 6 | ECS schema derived from `wox-map` types; Bevy `Component`/`Event`/`State` official docs | N/A — engine wiring, consumes spec-tier format crates. |
| neex-render | Phase 5 | Bevy 0.18 `Camera2d`, `Camera.target`, `RenderLayers`, `ImagePlugin::default_nearest()` official docs; VGA Mode 13h 1.2 PAR references (Wikipedia, VOGONS) | N/A — engine wiring. |
| neex-input | Phase 8 | Bevy 0.18 `ButtonInput` / `.just_pressed()` docs; Bevy Cheat Book keyboard chapter | N/A — engine wiring. |
| neex-engine | Phase 6+ | Bevy `PluginGroup` / `PluginGroupBuilder` docs | N/A — aggregator, no format code. |
| neex-app | Phase 1+ | Bevy 0.18 `DefaultPlugins`, `WindowPlugin` docs | N/A — binary entry point, no format code. |

**Note on "N/A" rows:** Rows marked N/A are engine-integration crates that
consume format-crate output but do not themselves decode WoX formats. They
are not subject to the tainted-tier policy the way format crates are —
though the general "no ScummVM `.cpp` reading" rule still applies to all
contributors.

---

## PR Citation Requirement

Every pull request that touches a format-crate (`wox-*`) must include, in
its description:

1. **What format concern it addresses** — e.g., "adds `.EVT` event opcode
   decoding" or "fixes rolling-XOR drift in TOC entry 0-2".
2. **Which spec-tier sources informed the change** — list URLs or local
   paths (e.g., `xeen.fandom.com/wiki/Event_Scripting`,
   `OpenXeen: src/formats/Event.java:45`).
3. **Explicit statement** that the author did not consult any tainted-tier
   source while writing this change. A boilerplate sentence like
   *"Implementation derived from spec-tier sources listed above; no
   ScummVM `.cpp` or `.inl` files consulted."* satisfies this requirement.

PRs without this disclosure are rejected until amended.

---

## Incident Response

If tainted-tier source consultation is discovered retroactively (self-
reported by a contributor, or inferred from a code review), the project
response is:

1. Document the incident in a new `INCIDENTS.md` entry — which contributor,
   which file, approximate reading depth.
2. Revert the affected module(s) and rewrite from spec-tier sources only,
   with a fresh contributor if available.
3. Update this file's per-crate citation table to reflect the rewrite.

The goal is a paper trail that shows corrective action, not a perfect
record of never having made the mistake.

---

## Updates to This Policy

This document evolves when:

- A new spec-tier source is adopted (add to the list above)
- A new tainted-tier source is identified (add to the list above)
- A crate ships real format-decoding code (update its row in the table)
- The legal posture changes (rare; would require a milestone-boundary
  decision by the project owner)

Last updated: Phase 1 / 2026-04-16
```

After writing, run `wc -l PROVENANCE.md` — the file should be around 110-130 lines.
  </action>
  <verify>
    <automated>
test -f PROVENANCE.md && [ "$(wc -l < PROVENANCE.md)" -ge 60 ] && grep -qi 'Two-Tier Source Policy' PROVENANCE.md && grep -qi 'Spec tier' PROVENANCE.md && grep -qi 'Tainted tier' PROVENANCE.md && grep -q 'engines/mm/xeen' PROVENANCE.md && grep -q 'xeen.fandom.com' PROVENANCE.md && grep -q 'wox-install' PROVENANCE.md && grep -q 'wox-archive' PROVENANCE.md && grep -q 'wox-map' PROVENANCE.md && grep -q 'wox-sprite' PROVENANCE.md && grep -q 'wox-text' PROVENANCE.md && grep -q 'neex-assets' PROVENANCE.md && grep -q 'neex-world' PROVENANCE.md && grep -q 'neex-render' PROVENANCE.md && grep -q 'neex-input' PROVENANCE.md && grep -q 'neex-engine' PROVENANCE.md && grep -q 'neex-app' PROVENANCE.md && grep -qi 'PR Citation Requirement\|PR description\|pull request' PROVENANCE.md && echo "TASK-1 OK"
    </automated>
  </verify>
  <acceptance_criteria>
    - `PROVENANCE.md` exists at repo root
    - Contains the literal headings: `Two-Tier Source Policy`, `Spec tier`, `Tainted tier`, `Per-Crate Citation Table`
    - Explicitly names `engines/mm/xeen` as the tainted-tier location
    - Explicitly lists: Xeen Wiki (`xeen.fandom.com`), OpenXeen, XeenTools, woxar, hex-editor, DOSBox observation, ScummVM `.h` headers as spec-tier
    - Per-crate table contains rows (or table body entries) for all 11 crates: `wox-install`, `wox-archive`, `wox-map`, `wox-sprite`, `wox-text`, `neex-assets`, `neex-world`, `neex-render`, `neex-input`, `neex-engine`, `neex-app`
    - Document contains a PR citation requirement section describing what PR descriptions must include
    - File is at least 60 lines long (substantive, not a stub)
  </acceptance_criteria>
  <done>PROVENANCE.md exists with two-tier policy, 11-row per-crate citation table, PR disclosure requirement, and incident-response section.</done>
</task>

<task type="auto" tdd="false">
  <name>Task 2: Write CONTRIBUTING.md and BEVY_VERSION_NOTES.md</name>
  <read_first>
    - PROVENANCE.md (from Task 1 — CONTRIBUTING.md must cross-reference this)
    - .planning/phases/01-foundations/01-CONTEXT.md (D-03 wording discretion; D-18 commit style)
    - .planning/research/PITFALLS.md §Pitfall 6, 11 (Bevy version policy, no git deps)
    - REQUIREMENTS.md §Foundations FND-04, FND-07 (authoritative acceptance criteria)
  </read_first>
  <files>CONTRIBUTING.md, BEVY_VERSION_NOTES.md</files>
  <behavior>
    - CONTRIBUTING.md states: no ScummVM `.cpp`/`.inl` reading; no Bevy `git=` / `branch=` / `main=` deps; PR descriptions must cite spec-tier sources per changed module
    - CONTRIBUTING.md includes dev setup (rust-toolchain.toml auto-handles Rust version, mold install hints, `cargo run -p neex-app` + `--features dev-fast`)
    - BEVY_VERSION_NOTES.md states: Bevy pinned to caret `"0.18"`; upgrade cadence is milestone boundaries only; version history table has at least one row (the v0.1.0 initial pin)
  </behavior>
  <action>
Write two separate files.

---

**File: `CONTRIBUTING.md`**

```markdown
# Contributing to Land of Neex

Thank you for considering a contribution. Land of Neex has a small set of
**hard rules** that exist for legal and engineering-hygiene reasons. They
are load-bearing — the project cannot ship without them. Everything else
is flexible.

---

## Hard Rule 1 — Legal Provenance

**Do not read ScummVM `.cpp` or `.inl` source files while implementing
anything for this project.** See [`PROVENANCE.md`](PROVENANCE.md) for the
full two-tier policy and the list of safe (spec-tier) sources.

Short version:

- **Safe to read & cite:** Xeen Wiki (`xeen.fandom.com`), OpenXeen (Java),
  XeenTools, woxar, direct hex-editor inspection of `XEEN.CC`, DOSBox
  behavioral observation, ScummVM `.h` header files.
- **Do not read while implementing:** anything under
  `scummvm/engines/mm/xeen/*.cpp` or `*.inl`.

Pull requests touching a format crate (`wox-*`) MUST include in the
description:

1. What format concern the change addresses.
2. Which spec-tier sources informed it (URLs or file paths).
3. The explicit statement: *"Implementation derived from spec-tier sources
   listed above; no ScummVM `.cpp` or `.inl` files consulted."*

PRs without this disclosure are rejected until amended. Code comments like
`// matches scummvm behavior` are grounds for review rejection.

---

## Hard Rule 2 — Bevy Version Discipline

**Do not add Bevy as a git dependency.** No `bevy = { git = "..." }`, no
`branch = "main"`, no tracking unreleased commits.

Bevy is pinned to caret `"0.18"` in `Cargo.toml` — this allows `0.18.x`
patch updates automatically but NOT `0.19`. See
[`BEVY_VERSION_NOTES.md`](BEVY_VERSION_NOTES.md) for the rationale and the
upgrade-at-milestone-boundaries cadence.

If a pre-release Bevy feature is genuinely required, open an issue first
and discuss. Do not introduce a git dep in a PR.

---

## Hard Rule 3 — No Committed WoX Assets

`.CC`, `.TIL`, `.PAL`, and `MAZE*` files are copyrighted game assets. They
must never be committed to this repository. `.gitignore` is the
defense-in-depth first line; CI enforces the rule as the authoritative
gate (see `.github/workflows/ci.yml` asset-byte guardrail step).

The developer's local `WoX/` directory is gitignored — keep your game
install there (or anywhere outside the repo); the engine will find it at
runtime.

---

## Development Setup

Requirements:

- **Rust 1.83.0** (pinned in `rust-toolchain.toml` — `rustup` will
  auto-install on first `cargo` invocation).
- **Linux desktop** (X11 or Wayland). v1.0 is Linux-only.
- **mold linker** (optional but recommended — Bevy link times are painful
  without it).

Install mold:

- Fedora / RHEL: `sudo dnf install mold`
- Debian / Ubuntu: `sudo apt install mold`
- Arch / Manjaro: `sudo pacman -S mold`

If mold is not available, comment out the `[target.x86_64-unknown-linux-gnu]`
block in `.cargo/config.toml`. Builds will be slower but will work.

Build and run:

```
cargo run -p neex-app
```

Fast-iteration build (uses Bevy dynamic linking — never ship release
builds with this feature):

```
cargo run -p neex-app --features dev-fast
```

Run the test suite:

```
cargo test --workspace
```

Lint (matches CI):

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

---

## Commit Messages

Land of Neex uses informal [Conventional Commits](https://www.conventionalcommits.org/):

- `feat(scope): ...` for new features
- `fix(scope): ...` for bug fixes
- `docs(scope): ...` for documentation changes
- `refactor(scope): ...` for non-behavioral code changes
- `test(scope): ...` for test additions
- `chore(scope): ...` for tooling and repo hygiene

Scope is typically a crate name (`wox-archive`, `neex-world`) or a phase
identifier (`01-foundations`). No commitlint enforcement — this is a
single-maintainer convention, not a CI rule.

---

## Pull Request Checklist

Before opening a PR:

- [ ] `cargo check --workspace --all-targets` passes
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace` passes
- [ ] PR description cites spec-tier sources if any `wox-*` crate is
      touched (see Hard Rule 1)
- [ ] No new `git = "..."` dependency on Bevy or any Bevy ecosystem crate
- [ ] No WoX asset bytes (`.CC`, `.TIL`, `.PAL`, `MAZE*`) added to the
      working tree — CI will reject otherwise

---

## Questions

- For the legal/provenance rationale → [`PROVENANCE.md`](PROVENANCE.md)
- For the Bevy version policy → [`BEVY_VERSION_NOTES.md`](BEVY_VERSION_NOTES.md)
- For the project vision, scope, and constraints →
  [`.planning/PROJECT.md`](.planning/PROJECT.md)
- For the current roadmap and phase status →
  [`.planning/ROADMAP.md`](.planning/ROADMAP.md)
```

---

**File: `BEVY_VERSION_NOTES.md`**

```markdown
# Bevy Version Notes — Land of Neex

**Purpose:** Record which Bevy version this project is pinned to, why, when
to bump, and what migration work is pending. Bevy ships a breaking minor
release every ~3 months; without a written policy, a multi-year passion
project churns through 8+ major versions before v1.0 Full ships.

---

## Current Pin

**Bevy version:** `0.18` (caret, in `Cargo.toml` `[workspace.dependencies]`)
**Cargo specifier:** `bevy = { version = "0.18", default-features = false, features = [...] }`
**Rust toolchain:** 1.83.0 (pinned in `rust-toolchain.toml`)
**Pinned at:** 2026-04-16 (Phase 1 / Milestone v1.0)

The caret `"0.18"` resolves to the latest `0.18.x` patch release at build
time. Patch updates happen transparently; minor/major updates require an
intentional bump tracked in the "Version History" table below.

---

## Upgrade Cadence

**Upgrade Bevy only at milestone boundaries.** Specifically: between
`/gsd-complete-milestone` and the first `/gsd-start-milestone` of the
next milestone.

Rationale (see `.planning/research/PITFALLS.md` §Pitfall 6):

- Bevy breaks its minor API every ~3 months. Mid-milestone bumps introduce
  second-order bugs at the worst possible time.
- Community plugins (`bevy_pixcam`, `bevy_mod_scripting`, etc.) lag Bevy
  releases by weeks to months. Bumping mid-milestone means waiting for
  the ecosystem to catch up.
- Pin-then-move-once cadence lets us write a deliberate migration note
  (what APIs changed, what tests needed updating) rather than reacting
  to random breakage.

**Do NOT track Bevy `main`.** No `git = "..."`, no `branch = "main"`, no
pre-release commits in `Cargo.toml`. See
[`CONTRIBUTING.md`](CONTRIBUTING.md) Hard Rule 2.

---

## Plugin Compatibility Notes

Phase 1 ships only Bevy itself. Future phases will evaluate ecosystem
plugins at adoption time:

| Plugin | Intended phase | Notes |
|--------|----------------|-------|
| `bevy_pixcam` (or hand-rolled equivalent) | Phase 5 (render canvas) | Research recommends starting with `bevy_pixcam`; absorb its ~200 LOC in-tree if it lags Bevy 0.18. |
| Bevy `dynamic_linking` feature | Phase 1 (dev-fast opt-in) | Behind `dev-fast` feature on `neex-app`; never enable in release builds. |
| `bevy_mod_scripting` | Post-v1.0 (scripting deferred) | Not in v1.0 scope; tracked as a v1.1+ concern. |

---

## Migration Checklist (template for future bumps)

When bumping Bevy to the next minor version, perform in order:

1. Read Bevy's migration guide (`bevy.org/learn/migration-guides/0-NN-to-0-MM/`).
2. Update `[workspace.dependencies]` in `Cargo.toml` to the new caret pin.
3. Update any plugins that track Bevy minor (e.g. `bevy_pixcam`).
4. Run `cargo check --workspace --all-targets` — fix compile errors.
5. Run `cargo test --workspace` — fix test regressions.
6. Run the app (`cargo run -p neex-app`) and walk the happy path in-app.
7. Update this file's "Version History" table with the bump record.
8. Commit as `chore(bevy): bump to 0.NN (milestone boundary)`.

---

## Version History

| Date | Bevy | Rust | Milestone | Notes |
|------|------|------|-----------|-------|
| 2026-04-16 | 0.18 | 1.83.0 | v1.0 (planning) | Initial pin. `default-features = false` with explicit feature list per `STACK.md` recommendations. No community Bevy-ecosystem plugins adopted yet — Phase 1 ships the workspace skeleton only. |

---

*Updated: 2026-04-16 (Phase 1 / Milestone v1.0)*
```

After writing both files, run `wc -l CONTRIBUTING.md BEVY_VERSION_NOTES.md`. CONTRIBUTING.md should be ~120+ lines, BEVY_VERSION_NOTES.md should be ~50+ lines.
  </action>
  <verify>
    <automated>
test -f CONTRIBUTING.md && [ "$(wc -l < CONTRIBUTING.md)" -ge 40 ] && grep -qi 'ScummVM' CONTRIBUTING.md && grep -qi 'git\s*=' CONTRIBUTING.md && grep -q 'PROVENANCE.md' CONTRIBUTING.md && grep -q 'BEVY_VERSION_NOTES.md' CONTRIBUTING.md && grep -qi 'mold' CONTRIBUTING.md && grep -qi 'dev-fast' CONTRIBUTING.md && grep -qi 'clippy' CONTRIBUTING.md && test -f BEVY_VERSION_NOTES.md && [ "$(wc -l < BEVY_VERSION_NOTES.md)" -ge 30 ] && grep -q '"0.18"\|= "0.18"\|0.18' BEVY_VERSION_NOTES.md && grep -qi 'milestone' BEVY_VERSION_NOTES.md && grep -qi 'Version History\|version history' BEVY_VERSION_NOTES.md && grep -q '1.83.0' BEVY_VERSION_NOTES.md && echo "TASK-2 OK"
    </automated>
  </verify>
  <acceptance_criteria>
    - `CONTRIBUTING.md` exists at repo root
    - CONTRIBUTING.md contains the literal token `ScummVM` (anti-`.cpp` rule statement)
    - CONTRIBUTING.md contains `git =` or equivalent (anti-git-dep rule statement)
    - CONTRIBUTING.md explicitly links to `PROVENANCE.md` and `BEVY_VERSION_NOTES.md`
    - CONTRIBUTING.md mentions `mold` install instructions
    - CONTRIBUTING.md mentions the `dev-fast` feature for Bevy dynamic_linking
    - CONTRIBUTING.md lists the PR checklist including `cargo fmt`, `cargo clippy`, `cargo test`
    - `BEVY_VERSION_NOTES.md` exists at repo root
    - BEVY_VERSION_NOTES.md references the pinned version `0.18`
    - BEVY_VERSION_NOTES.md states upgrade cadence is `milestone` boundaries
    - BEVY_VERSION_NOTES.md includes the Rust toolchain `1.83.0` pin
    - BEVY_VERSION_NOTES.md contains a "Version History" table with at least the initial 2026-04-16 / Bevy 0.18 row
    - CONTRIBUTING.md is at least 40 lines; BEVY_VERSION_NOTES.md is at least 30 lines
  </acceptance_criteria>
  <done>CONTRIBUTING.md encodes three hard rules (legal provenance, Bevy version discipline, no committed assets) plus dev setup + PR checklist. BEVY_VERSION_NOTES.md records 0.18 pin, milestone-boundary cadence, initial version-history row.</done>
</task>

<task type="auto" tdd="false">
  <name>Task 3: Write README.md with project intro, build/run, BYO-WoX, mold, and policy links</name>
  <read_first>
    - PROVENANCE.md (from Task 1 — README must link to it)
    - CONTRIBUTING.md (from Task 2 — README must link to it)
    - BEVY_VERSION_NOTES.md (from Task 2 — README should link to it)
    - .planning/PROJECT.md (§What This Is — mirror this paragraph in README intro)
    - .planning/phases/01-foundations/01-CONTEXT.md (D-17 README content spec; Specific Ideas for BYO-WoX bullet list of install locations)
    - .planning/research/STACK.md §5 WoX install detection on Linux (supported install location list)
  </read_first>
  <files>README.md</files>
  <behavior>
    - README opens with a one-paragraph "What This Is" intro mirroring PROJECT.md
    - README includes clone/build/run instructions for the default (static) build and the dev-fast build
    - README includes a "Bring Your Own WoX" section explaining the engine reads from the user's install, not bundled data, and lists supported install locations
    - README includes a "Setting up mold" section with distro-specific commands and a fallback instruction
    - README links to CONTRIBUTING.md, PROVENANCE.md, and .planning/PROJECT.md
  </behavior>
  <action>
Write `README.md` at the repo root. The README is the GitHub landing page — make it informative, skimmable, and linkable. Phrasing is Claude's discretion within the structure below (D-17).

```markdown
# Land of Neex

A clean-room Rust + Bevy reimplementation of *Might and Magic 4-5: World
of Xeen* (1992-1994, originally DOS/VGA). Land of Neex reverse-engineers
WoX's data formats and builds a fresh engine on top of them — letting
players run the original game (and eventually community-made adventures)
natively on modern systems without DOSBox.

**Current target:** milestone **v1.0 — "Walk Around One Map"** on Linux
desktop.

## Status

**Phase 1 of 9 — Foundations.** The repository is a Cargo workspace
skeleton with pinned Bevy 0.18, committed legal/provenance policies, and
CI guardrails. No WoX formats have been decoded yet.

See [`.planning/ROADMAP.md`](.planning/ROADMAP.md) for the full milestone
plan and [`.planning/STATE.md`](.planning/STATE.md) for current progress.

---

## Building and Running

### Prerequisites

- **Linux desktop** (X11 or Wayland). v1.0 is Linux-only; other platforms
  arrive post-v1.
- **Rust** — `rustup` installs 1.83.0 automatically on first `cargo`
  invocation via the pinned `rust-toolchain.toml`.
- **mold linker** (recommended, see below).

### Clone

```
git clone https://github.com/scottweaver/land_of_neex.git
cd land_of_neex
```

### Build and run

Default build (static, release-safe):

```
cargo run -p neex-app
```

Fast-iteration build with Bevy dynamic linking (developer-only; never
ship):

```
cargo run -p neex-app --features dev-fast
```

Both commands open an empty Bevy window — Phase 1's visible deliverable.
Actual gameplay lands in later phases.

### Tests and lints (matches CI)

```
cargo check --workspace --all-targets
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Setting up mold

Bevy's link times are painful without `mold`. Install it once:

- Fedora / RHEL: `sudo dnf install mold`
- Debian / Ubuntu: `sudo apt install mold`
- Arch / Manjaro: `sudo pacman -S mold`

The repo's `.cargo/config.toml` sets `-fuse-ld=mold` for
`x86_64-unknown-linux-gnu` automatically. If mold is unavailable or you
prefer `ld`/`lld`, comment out the `[target.x86_64-unknown-linux-gnu]`
section in `.cargo/config.toml`.

---

## Bring Your Own WoX

**Land of Neex does not ship any World of Xeen game data.** The engine
reads assets from the player's own original game install at runtime
(`XEEN.CC` and `DARK.CC` archive files). This is a legal requirement —
the game data is copyrighted — and a deliberate preservation choice.

WoX is available via:

- **GOG.com:** "Might and Magic 4-5: World of Xeen" — both on Linux
  (native or Wine/Proton) and Windows.
- **Original CD-ROM:** the 1993/1994 boxed copies.

Install detection (Phase 2 feature; v1.0 targets):

- `~/GOG Games/Might and Magic 4-5 - World of Xeen/`
- `~/.wine/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/`
- `~/.var/app/com.usebottles.bottles/data/bottles/bottles/*/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/`
- `~/.local/share/Steam/steamapps/common/Might and Magic 4-5 - World of Xeen/`
- `./WoX/` (developer fallback — place your install here)

v1.0 also supports manual override via `--wox-path`, `WOX_PATH` env var,
or a `config.toml` entry. Details in Phase 2.

---

## Project Structure

```
land_of_neex/
├── Cargo.toml                    # workspace root (resolver=2, [workspace.dependencies])
├── rust-toolchain.toml           # Rust 1.83.0 pin
├── .cargo/config.toml            # mold linker config
├── crates/
│   ├── wox-install/              # locate the user's WoX install (Bevy-free)
│   ├── wox-archive/              # parse .CC archives (Bevy-free)
│   ├── wox-map/                  # decode MAZE/MOB/EVT/HED (Bevy-free)
│   ├── wox-sprite/               # decode sprites + palettes (Bevy-free)
│   ├── wox-text/                 # decode text tables (Bevy-free)
│   ├── neex-assets/              # Bevy AssetLoaders bridging wox-* crates
│   ├── neex-world/               # ECS: map, player, tile movement
│   ├── neex-render/              # 320×200 pixel-perfect render canvas
│   ├── neex-input/               # keyboard → intent events
│   └── neex-engine/              # PluginGroup aggregator
└── app/
    └── neex-app/                 # the binary (thin main())
```

The **`wox-*` format crates have zero Bevy dependency** — they're plain
Rust libraries, reusable by future modding tools. This is the primary
modding seam.

---

## Contributing

This is primarily a personal passion project, but external contributions
are welcome. Please read:

- [`CONTRIBUTING.md`](CONTRIBUTING.md) — hard rules (legal provenance,
  Bevy version discipline, no committed assets) and development setup
- [`PROVENANCE.md`](PROVENANCE.md) — two-tier source policy explaining
  why ScummVM `.cpp` files must not be read while implementing
- [`BEVY_VERSION_NOTES.md`](BEVY_VERSION_NOTES.md) — Bevy 0.18 pin
  rationale and milestone-boundary upgrade cadence

For the project vision and scope:

- [`.planning/PROJECT.md`](.planning/PROJECT.md) — vision, core value,
  constraints, key decisions
- [`.planning/ROADMAP.md`](.planning/ROADMAP.md) — 9-phase v1.0
  milestone plan
- [`.planning/REQUIREMENTS.md`](.planning/REQUIREMENTS.md) — 53
  v1.0 requirements across 10 categories

---

## License

Dual-licensed under MIT OR Apache-2.0 — the Rust ecosystem standard. See
[`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).

Contributions are accepted under the same dual license.

---

## Reference Material

Land of Neex is a clean-room reimplementation. It uses factual format
documentation and behavioral observation as source material. See
[`PROVENANCE.md`](PROVENANCE.md) for the full list and citation policy.
Key references:

- [Xeen Wiki](https://xeen.fandom.com/) — comprehensive format and
  behavior documentation
- [OpenXeen](https://github.com/busyDuckman/OpenXeen) — Java
  reimplementation reference (format docs, no translation)
- [woxar](https://github.com/FrostyHitoshura/woxar) — CC archive tooling
- DOSBox running the original game — behavioral oracle

---

*Land of Neex — built with ♥ on Linux. No game data shipped.*
```

After writing, run `wc -l README.md` — the file should be around 150-180 lines. Verify the four link targets resolve: `CONTRIBUTING.md`, `PROVENANCE.md`, `BEVY_VERSION_NOTES.md`, `.planning/PROJECT.md`.
  </action>
  <verify>
    <automated>
test -f README.md && [ "$(wc -l < README.md)" -ge 50 ] && grep -q 'Land of Neex' README.md && grep -q 'cargo run -p neex-app' README.md && grep -q 'dev-fast' README.md && grep -qi 'mold' README.md && grep -qi 'Bring Your Own WoX\|bring your own' README.md && grep -q 'GOG' README.md && grep -q 'XEEN.CC' README.md && grep -qE '\[.*\]\(CONTRIBUTING\.md\)' README.md && grep -qE '\[.*\]\(PROVENANCE\.md\)' README.md && grep -qE '\[.*\]\(BEVY_VERSION_NOTES\.md\)' README.md && grep -qE '\[.*\]\(\.planning/PROJECT\.md\)' README.md && grep -qE '\[.*\]\(LICENSE-MIT\)' README.md && grep -qE '\[.*\]\(LICENSE-APACHE\)' README.md && echo "TASK-3 OK"
    </automated>
  </verify>
  <acceptance_criteria>
    - `README.md` exists at repo root, at least 50 lines
    - Contains the project name "Land of Neex" as a top-level heading
    - Contains the exact command `cargo run -p neex-app` (default build instruction)
    - Contains the token `dev-fast` (documented fast-iteration feature)
    - Contains `mold` install instructions (dnf/apt/pacman commands)
    - Contains a "Bring Your Own WoX" section (or equivalent heading) mentioning GOG and `XEEN.CC`
    - Contains markdown links to: `CONTRIBUTING.md`, `PROVENANCE.md`, `BEVY_VERSION_NOTES.md`, `.planning/PROJECT.md`, `LICENSE-MIT`, `LICENSE-APACHE`
    - Does NOT contain any `XEEN.CC` or `MAZE*` filenames in a context that implies shipping them (sanity check: the only matches should be in the BYO-WoX section describing files the user provides)
  </acceptance_criteria>
  <done>README.md is the GitHub landing page — intro, build/run, mold, BYO-WoX, policy links, license, reference material.</done>
</task>

</tasks>

<threat_model>
## Trust Boundaries

| Boundary | Description |
|----------|-------------|
| Git repository ↔ external contributors | Documents encode policy that governs what PR authors may and may not do |
| Repository ↔ rightsholders (Ubisoft/M&M IP) | `PROVENANCE.md` is the counsel-ready paper trail |
| Repository ↔ GPL-3 codebases (ScummVM) | `CONTRIBUTING.md` + `PROVENANCE.md` are the firewall against derivative-work exposure |

## STRIDE Threat Register

| Threat ID | Category | Component | Disposition | Mitigation Plan |
|-----------|----------|-----------|-------------|-----------------|
| T-01-06 | Repudiation | Per-module provenance citations | mitigate | `PROVENANCE.md` per-crate citation table creates a durable record of which spec-tier sources informed each module; PR disclosure requirement extends this forward to every change |
| T-01-07 | Information disclosure | WoX asset bytes in git | mitigate | `CONTRIBUTING.md` Hard Rule 3 states the rule; `.gitignore` (Plan 01) and CI grep (Plan 03) are the technical gates. Docs reinforce the behavioral expectation |
| T-01-08 | Tampering | Accidental Bevy git-dep introduction | mitigate | `CONTRIBUTING.md` Hard Rule 2 + `BEVY_VERSION_NOTES.md` make the rule unambiguous; PR reviewers can reject with a documented reference |
| T-01-09 | Repudiation | PR authors claiming clean-room without disclosure | mitigate | `CONTRIBUTING.md` Hard Rule 1 + `PROVENANCE.md` PR Citation Requirement require explicit boilerplate in PR descriptions — omission is grounds for rejection |
</threat_model>

<verification>
Overall phase checks after Plan 02:

```bash
# All four files exist
test -f PROVENANCE.md && test -f CONTRIBUTING.md && test -f BEVY_VERSION_NOTES.md && test -f README.md

# Policy tokens present
grep -q 'Two-Tier Source Policy' PROVENANCE.md
grep -q 'engines/mm/xeen' PROVENANCE.md
grep -qi 'ScummVM' CONTRIBUTING.md
grep -qi 'milestone' BEVY_VERSION_NOTES.md

# Per-crate table has all 11 crates
for c in wox-install wox-archive wox-map wox-sprite wox-text neex-assets neex-world neex-render neex-input neex-engine neex-app; do
  grep -q "$c" PROVENANCE.md || { echo "PROVENANCE missing $c"; exit 1; }
done

# README links to the three policy docs
grep -qE '\[.*\]\(PROVENANCE\.md\)' README.md
grep -qE '\[.*\]\(CONTRIBUTING\.md\)' README.md
grep -qE '\[.*\]\(BEVY_VERSION_NOTES\.md\)' README.md

# Policy consistency: PROVENANCE.md tainted tier is explicitly engines/mm/xeen/*.cpp
grep -E '\.cpp|\.inl' PROVENANCE.md

# No phrasing that implies shipping WoX assets
! grep -qi 'bundled\|included.*XEEN\.CC\|ships.*game.*data' README.md
```
</verification>

<success_criteria>
Plan 02 completes when:
1. `PROVENANCE.md` exists with two-tier policy, per-crate citation table (11 rows), PR disclosure requirement (FND-03)
2. `CONTRIBUTING.md` exists with the three hard rules (legal provenance, Bevy version discipline, no committed assets), dev setup, commit style, PR checklist (FND-04)
3. `BEVY_VERSION_NOTES.md` exists with pinned 0.18 caret, milestone-boundary upgrade cadence, initial version-history row (FND-07)
4. `README.md` exists with project intro, build/run, mold setup, BYO-WoX, policy links (D-17)
5. All inter-doc links resolve (README → CONTRIBUTING/PROVENANCE/BEVY_VERSION_NOTES; CONTRIBUTING → PROVENANCE/BEVY_VERSION_NOTES)
6. No file in this plan conflicts with Plan 01's file list (zero `files_modified` overlap confirmed)
</success_criteria>

<output>
After completion, create `.planning/phases/01-foundations/01-02-legal-docs-SUMMARY.md` using the standard summary template. The summary must record:
- Final line counts for each of the four files
- Confirmation that per-crate table lists all 11 crate names
- Decisions folded: D-03 (discretion on wording), D-15, D-17, D-18
- Requirements satisfied: FND-03 (PROVENANCE), FND-04 (CONTRIBUTING), FND-07 (BEVY_VERSION_NOTES)
- Any stylistic choices made under discretion that future contributors should know about
</output>
