# Phase 1: Foundations - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-04-16
**Phase:** 01-foundations
**Areas discussed:** Crate bootstrap depth, CI platform + scope, Toolchain + dev ergonomics, License + repo hygiene

---

## Crate Bootstrap Depth

### Workspace directory layout

| Option | Description | Selected |
|--------|-------------|----------|
| crates/ + app/neex-app | Libraries under crates/{wox-*,neex-*}/, binary under app/neex-app/ — matches ARCHITECTURE.md and Fyrox/Rerun/Tauri convention | ✓ |
| Flat crates/ for everything | All 11 crates including neex-app under crates/* | |
| Cargo member-glob (crates/*) | workspace.members = ["crates/*"] with binary inside | |

### Shared dependency declaration

| Option | Description | Selected |
|--------|-------------|----------|
| [workspace.dependencies] table | Declare bevy, thiserror, serde, etc. once at workspace root; each crate uses bevy = { workspace = true } | ✓ |
| Per-crate explicit versions | Each crate's Cargo.toml spells out its own versions | |

### Cargo resolver version

| Option | Description | Selected |
|--------|-------------|----------|
| resolver = "2" | Edition 2021; matches Bevy 0.18's tooling baseline per STACK.md | ✓ |
| resolver = "3" | Edition 2024; flagged risky ("Bevy 0.18 tooling still targets 2021") | |

### Stub content per crate

| Option | Description | Selected |
|--------|-------------|----------|
| placeholder() + trivial test | Minimum that passes cargo check/test/clippy; no speculative types | ✓ |
| Skeleton types hinting at responsibility | Stub types like CcArchive, MapRoot, etc. | |
| Real Bevy window in neex-app, placeholder elsewhere | (Effectively refined into D-05: neex-app is the D-04 exception) | |

**User's choice:** All recommended options.
**Notes:** FND-02 + Success Criterion 5 in ROADMAP Phase 1 lock "all 11 crates must exist"; discussion scoped to what goes *inside* each stub. D-05 captures the neex-app special case (must run a Bevy window per FND-01).

---

## CI Platform + Scope

### CI host

| Option | Description | Selected |
|--------|-------------|----------|
| GitHub Actions | Free for public, standard Rust-community choice, authoritative non-bypassable gate | ✓ |
| Local pre-commit hooks only | Fast but bypassable with --no-verify; fails the spirit of FND-06 | |
| Both (hooks + Actions) | Belt-and-suspenders; more moving parts | |

### CI trigger

| Option | Description | Selected |
|--------|-------------|----------|
| Push on any branch + PRs to master | Feedback on every push; PRs get distinct status; matches FND-05 | ✓ |
| PR only | Skips GSD-to-master direct pushes — violates FND-05 | |
| Push to master + PRs | Misses feature branches that never get PR'd | |

### CI matrix

| Option | Description | Selected |
|--------|-------------|----------|
| Single ubuntu-latest | Linux-only matches PROJECT.md "Linux desktop only for v1" | ✓ |
| ubuntu + macos + windows matrix | Triples CI cost; PROJECT.md defers those to v2 | |
| ubuntu-latest + ubuntu-22.04 pin | Reproducibility via runner pin | |

### FND-06 asset-byte grep implementation

| Option | Description | Selected |
|--------|-------------|----------|
| Bash script in workflow, greps tracked files only | Uses git ls-files; WoX/ is gitignored so never appears; fails loud | ✓ |
| cargo xtask check-assets | Rust-coded, reusable; overkill for Phase 1 single check | |
| Git pre-receive hook | Same idea, different framing; tracked-files is the distinction | |

**User's choice:** All recommended options.
**Notes:** Deferred to backlog: cargo xtask framework (revisit when guardrail count grows); commitlint enforcement; cross-platform CI.

---

## Toolchain + Dev Ergonomics

### Rust toolchain pinning

| Option | Description | Selected |
|--------|-------------|----------|
| rust-toolchain.toml pins exact 1.83.0 | Local + CI use same compiler; bumps at milestone boundaries | ✓ |
| rust-toolchain.toml = "stable" | Floats latest; CI can fail without code change | |
| No rust-toolchain.toml, MSRV docs only | Works-on-my-machine drift risk | |

### .cargo/config.toml

| Option | Description | Selected |
|--------|-------------|----------|
| Commit with mold rustflags for linux-gnu | Fast builds as default; README documents mold install + fallback | ✓ |
| Committed .cargo/config.toml-example, real one gitignored | Per-contributor opt-in; more friction | |
| No .cargo/config.toml; README only | Zero baked-in opinion; slowest default | |

### Bevy dynamic_linking

| Option | Description | Selected |
|--------|-------------|----------|
| Opt-in dev-fast Cargo feature on neex-app | Default cargo run is static; cargo run --features dev-fast for iteration | ✓ |
| Always-on in debug profile via cfg(debug_assertions) | Some IDE/tool combos break with dynamic linking | |
| Document in README only, unwired | Per-contributor editing; most friction | |

### cargo-nextest

| Option | Description | Selected |
|--------|-------------|----------|
| Not wired in Phase 1; README optional | Stock cargo test sufficient at stub scale; revisit post-Phase 3 | ✓ |
| Wire into CI now | Future-proof; marginal benefit at 11 stubs | |

**User's choice:** All recommended options.
**Notes:** Dev-fast feature is opt-in specifically because STACK.md says "Never ship dynamic-linked."

---

## License + Repo Hygiene

### Project license

| Option | Description | Selected |
|--------|-------------|----------|
| MIT OR Apache-2.0 dual | Rust ecosystem standard; Bevy itself uses this; modder-friendly | ✓ |
| MIT-only | Simpler but slight compatibility friction with Apache patent-grant projects | |
| AGPL/GPL-3.0 | Incompatible optics with PROVENANCE anti-ScummVM rule | |
| Proprietary / no license yet | Blocks modder contribution; conflicts with PROJECT.md modding intent | |

### .gitignore scope

| Option | Description | Selected |
|--------|-------------|----------|
| Full safety set | /target, /WoX/, *.CC, MAZE*, *.TIL, *.PAL, /config.toml, IDE noise — defense in depth | ✓ |
| Minimal (/target + /WoX/) | Relies entirely on FND-06 CI grep | |
| cargo new defaults + /WoX/ | Leaves asset-byte prevention to CI alone | |

### README.md scope

| Option | Description | Selected |
|--------|-------------|----------|
| Full intro + build + WoX notice + links | Repo looks intentional on GitHub; sets reader expectations | ✓ |
| Stub: title + one-line + pointer to PROJECT.md | Minimum viable; less discoverable | |
| No README | Repo landing page has no narrative | |

### Commit conventions

| Option | Description | Selected |
|--------|-------------|----------|
| Informal Conventional Commits | Matches existing repo style; GSD generates sane messages; no enforcement | ✓ |
| Conventional Commits + commitlint CI | Overkill for single-maintainer | |
| Free-form | Git log becomes ungreppable | |

**User's choice:** All recommended options.

---

## Claude's Discretion

Areas where the user said "Claude decides" via the D-## entries in CONTEXT.md:

- Exact wording of PROVENANCE.md, CONTRIBUTING.md, BEVY_VERSION_NOTES.md, README.md
- Per-crate Cargo.toml metadata field population (description, repository, rust-version, etc.)
- CI workflow file name, job naming, Swatinem/rust-cache version pin

## Deferred Ideas

See CONTEXT.md §Deferred Ideas. Summary:
- Commitlint CI enforcement (future)
- cargo xtask framework for guardrails (when check count grows)
- macOS + Windows + WASM CI matrices (v2)
- cargo-nextest CI integration (post-Phase 3)
- Edition 2024 / resolver 3 (post-v1)
- Pre-commit hooks (layer later if needed)
- Dependabot/renovate for Bevy (conflicts with milestone-boundary upgrade policy — deliberate no)
- Shared `.vscode/extensions.json` (ad-hoc addition, non-blocking)
