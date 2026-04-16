# Phase 1: Foundations - Context

**Gathered:** 2026-04-16
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 1 delivers **preventive foundations** — the retrofit-expensive decisions that must be right before any format-decoding code exists. Scope:

- Cargo workspace with 11 named crates (5 Bevy-free `wox-*` format crates + 6 `neex-*` Bevy plugin/app crates), Bevy 0.18 caret-pinned
- Empty Bevy 0.18 window that runs from `cargo run -p neex-app` on Linux
- Committed legal/provenance policy (`PROVENANCE.md` two-tier, `CONTRIBUTING.md` anti-ScummVM/`git=`, `BEVY_VERSION_NOTES.md`)
- CI (GitHub Actions) running `cargo check`, `cargo fmt --check`, `cargo clippy -D warnings`, plus the asset-byte grep guardrail (FND-06)
- Repo hygiene: `.gitignore`, `rust-toolchain.toml`, `.cargo/config.toml`, LICENSE, README

Out of Phase 1 (downstream): actual format decoders (Phase 2+), install detection logic (Phase 2), VFS layer (Phase 2), asset loaders (Phase 4), rendering (Phase 5+).

The phase boundary is FIXED. New capabilities belong in other phases.

</domain>

<decisions>
## Implementation Decisions

### Crate Bootstrap

- **D-01:** Workspace layout is `crates/{wox-*, neex-*}/` for libraries + `app/neex-app/` for the binary. Matches `ARCHITECTURE.md §Recommended Project Structure` and Fyrox/Rerun/Tauri conventions — signals "libraries are reusable; the binary is glue."
- **D-02:** Shared dependencies live in `[workspace.dependencies]` at workspace root; each crate's `Cargo.toml` uses `bevy = { workspace = true }`, etc. Single touch-point for Bevy milestone-boundary upgrades (per `BEVY_VERSION_NOTES.md` discipline).
- **D-03:** `resolver = "2"` (edition 2021). Matches Bevy 0.18's tooling baseline per `STACK.md §Rust`. Edition-2024/resolver-3 migration deferred to post-v1.
- **D-04:** Each of the 11 crate stubs contains `pub fn placeholder() {}` plus one trivial `#[test]` that passes. Minimum viable content that still passes `cargo check`, `cargo test`, and `cargo clippy -D warnings`. Later phases fill real code without fighting prior guesses.
- **D-05:** `neex-app` is the exception to D-04: it additionally contains the Bevy 0.18 empty-window `main()` required by FND-01 (`App::new().add_plugins(DefaultPlugins).run()` or equivalent).

### CI (GitHub Actions)

- **D-06:** CI runs on GitHub Actions. Not local-only / not pre-commit-hook-only — Pitfall 1 (GPL) and Pitfall 11 (committed assets) need a non-bypassable authoritative gate, not one a forgetful `--no-verify` can skip.
- **D-07:** CI fires on `push` (any branch) AND `pull_request` (target master). Matches FND-05 "runs on every push" and gives PRs a distinct status. Single-maintainer + GSD-to-master flow means push-on-any-branch is the guarantee, not PR-only.
- **D-08:** CI job matrix is **single `ubuntu-latest`** for Phase 1. Linux-only tracks PROJECT.md's "Linux desktop only for v1" constraint. Windows/macOS matrix earns its place when platform expansion becomes v2 scope.
- **D-09:** CI job steps, in order: (1) cache via `Swatinem/rust-cache`; (2) `cargo check --workspace --all-targets`; (3) `cargo fmt --all -- --check`; (4) `cargo clippy --workspace --all-targets -- -D warnings`; (5) `cargo test --workspace`; (6) asset-byte grep guardrail.
- **D-10:** Asset-byte grep (FND-06) is a **bash step inside the workflow** that uses `git ls-files | grep -E '...'` over tracked files only (not the working tree). Patterns: `*.CC`, `MAZE*`, `*.TIL`, `*.PAL`. Match → print offending path → `exit 1`. `WoX/` is gitignored so it never appears in `git ls-files`. A Rust `cargo xtask` version is deferred; bash is sufficient for a single-command check.

### Toolchain + Dev Ergonomics

- **D-11:** Commit `rust-toolchain.toml` pinning **exact stable 1.89.0** — the real MSRV of Bevy 0.18.1 (and its transitive deps: `bevy_ecs` 0.18.1 → 1.89, `wgpu` 27 → 1.88, `image` 0.25.10 → 1.88). Bevy itself uses `edition = "2024"` internally, so 1.85 is the *edition* floor but 1.89 is the *Cargo MSRV* floor. The "~1.82 MSRV" figure in early `STACK.md §Rust` was stale research. Our workspace stays on edition 2021 (D-03), but the compiler floor is dictated by Bevy's advertised `rust-version`. Local and CI use the same compiler; bump cadence = milestone boundaries, alongside Bevy bumps.
- **D-12:** Commit `.cargo/config.toml` setting `rustflags = ["-C", "link-arg=-fuse-ld=mold"]` under `[target.x86_64-unknown-linux-gnu]`. Assumes mold installed; README documents install instructions + fallback for contributors without mold. Ships fast local builds as the default experience.
- **D-13:** Bevy `dynamic_linking` is exposed as an **opt-in Cargo feature on `neex-app`**: `dev-fast = ["bevy/dynamic_linking"]`. Default `cargo run` is static; fast iteration is `cargo run --features dev-fast`. Zero risk of accidentally shipping a dynamic-linked release (matches `STACK.md` "Never ship dynamic-linked").
- **D-14:** `cargo-nextest` is **NOT** wired into Phase 1 CI. Stock `cargo test` is enough while every crate is a stub. Nextest earns its place post-Phase 3 when test count grows. README lists it as an optional developer convenience.

### License + Repo Hygiene

- **D-15:** License is **MIT OR Apache-2.0 dual** — the Rust ecosystem standard (Bevy itself uses this). Commit `LICENSE-MIT` and `LICENSE-APACHE` at repo root; every crate's `Cargo.toml` sets `license = "MIT OR Apache-2.0"`. Maximum compatibility + modder-friendly, aligning with PROJECT.md's modding-seam goal.
- **D-16:** `.gitignore` covers the full safety set: `/target/`, `/WoX/`, `**/*.CC`, `**/MAZE*`, `**/*.TIL`, `**/*.PAL`, `/config.toml` (user-provided runtime config), `.idea/`, `.vscode/*` (except `.vscode/extensions.json`). The asset-pattern globs are defense-in-depth — even if someone types `git add WoX/XEEN.CC` accidentally, git refuses. FND-06 guards the commit-to-remote step; `.gitignore` prevents the accident upstream.
- **D-17:** `README.md` at Phase 1 exit contains: one-paragraph project intro (mirroring PROJECT.md "What This Is"), clone/build/run instructions, explicit "bring your own WoX install" notice, mold install instructions, and links to `CONTRIBUTING.md` / `PROVENANCE.md` / `.planning/PROJECT.md`. Makes the repo look intentional to anyone landing on the GitHub page.
- **D-18:** Commit messages follow informal Conventional Commits (matches existing repo style: `docs:`, `feat:`, `fix:`, `chore:`). No commitlint CI enforcement — GSD slash commands already generate well-formed messages and single-maintainer overhead isn't worth it.

### Claude's Discretion

- Exact wording/content of `PROVENANCE.md` — two-tier policy structure is locked (spec tier = wiki/OpenXeen/XeenTools/woxar/hex-editor/DOSBox observation/ScummVM `.h` headers; tainted tier = ScummVM `.cpp`/`.inl`), but precise phrasing and per-module citation table format is Claude's to draft.
- Exact wording of `CONTRIBUTING.md` — rules are locked (no ScummVM `.cpp` reading; no Bevy `git=`/`branch=`/`main=` deps; PR description must cite spec-tier source per changed module), phrasing is Claude's.
- `BEVY_VERSION_NOTES.md` format — "milestone boundaries only" policy is locked; the version-history table format and initial row contents are Claude's call.
- README wording and section ordering (within the Phase 1 scope above) — Claude's discretion to produce something readable.
- Which specific crate-level `Cargo.toml` metadata fields to populate beyond `license` (e.g., `description`, `repository`, `rust-version`, `categories`). Default to a complete-but-minimal set.
- CI workflow file name, job name, step naming, and Swatinem/rust-cache version pin — all Claude's call.

### Folded Todos

None — no pending todos matched Phase 1 scope.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project-level contracts (mandatory)

- `.planning/PROJECT.md` — Vision, core value, Active requirements, Constraints, Key Decisions table. Particularly: Bevy pin rationale, clean-room legal stance, modding-seam constraint.
- `.planning/REQUIREMENTS.md §Foundations` — FND-01 through FND-07 acceptance criteria (authoritative for what Phase 1 must deliver).
- `.planning/ROADMAP.md §Phase 1: Foundations` — Phase goal statement, 5 Success Criteria, dependencies (none — first phase).
- `.planning/STATE.md` — Current position, blockers, Phase 1 readiness.

### Phase-specific research (mandatory)

- `.planning/research/SUMMARY.md` — Consolidated research findings; Phase 1 section discusses Bevy pin, workspace split, CI guardrails, legal policy.
- `.planning/research/STACK.md` — Bevy 0.18 rationale, MSRV floor (Rust 1.85 — Bevy's internal edition-2024 raises the floor above the "1.82" figure captured in early research), mold linker recommendation, `dynamic_linking` dev-only guidance, cargo-nextest deferred note, `directories`/`walkdir`/`thiserror`/`anyhow`/`bytes`/`tracing`/`serde`/`toml` picks (most not Phase 1 but workspace deps table seeds from here).
- `.planning/research/ARCHITECTURE.md` — §Recommended Project Structure (workspace layout), §Component Responsibilities (per-crate purpose = stub context), §Modding Seam (why format crates must have zero Bevy dep).
- `.planning/research/PITFALLS.md` — Pitfalls 1 (GPL contamination → PROVENANCE + CONTRIBUTING), 2 (case-sensitivity → Phase 2 but noted here), 5 (Bevy churn → BEVY_VERSION_NOTES), 11 (committed assets → .gitignore + CI grep), 12 (milestone cheats → exit-gate framing for Phase 9).
- `.planning/research/FEATURES.md` — Feature list confirming first-person-v1 scope (informs crate responsibility framing).

### External references (link-only; no fetching required at plan time)

- Bevy 0.18 release notes — https://bevy.org/news/bevy-0-18/ (version-confirmation)
- Bevy Cheat Book §Plugins — https://bevy-cheatbook.github.io/programming/plugins (PluginGroup pattern for later phases)
- `Swatinem/rust-cache` — https://github.com/Swatinem/rust-cache (CI cache action pinning)
- Rust ecosystem dual-license convention — https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields (MIT/Apache-2.0 boilerplate)

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

Greenfield — no existing Rust code in the repo. Repo state at Phase 1 entry:
```
land_of_neex/
├── .git/
├── .claude/        (empty, planning tool-managed)
├── .planning/      (project plan artifacts)
└── WoX/            (developer's GOG-installed game data — never committed)
```

No pre-existing `Cargo.toml`, `.gitignore`, `README.md`, `LICENSE*`, `.github/`, or `rust-toolchain.toml`. Every file Phase 1 creates is new.

### Established Patterns

None in-repo (pre-code). Phase 1 establishes:
- Workspace layout pattern (D-01)
- Shared-deps pattern (D-02)
- Stub crate pattern (D-04)
- CI guardrail pattern (D-10) — the template future CI additions extend

### Integration Points

- `.planning/` artifacts are sibling to code, not under it. Phase 1 must not `.gitignore` `.planning/`.
- `WoX/` is developer-local ground truth for golden-file testing in Phase 2+. Phase 1 must `.gitignore` it but must NOT delete it.
- GitHub repo `scottweaver/land_of_neex` (master branch) — Phase 1 adds `.github/workflows/ci.yml`.

</code_context>

<specifics>
## Specific Ideas

- **PROVENANCE.md per-module citation table** should include rows for each of the 11 crates even at Phase 1 (with citations as "N/A — stub, no format code yet" where applicable) — establishes the pattern so Phase 2+ fills in citations against existing rows rather than inventing the table format later.
- **README's "bring your own WoX" notice** should include a bullet list of supported install locations (mirroring INST-01 paths even though install detection is Phase 2) — sets reader expectations immediately.
- **`.cargo/config.toml` mold block** should be commented with a one-liner pointing to the README section that documents `sudo dnf install mold` / `apt install mold` and how to fall back without it. Ergonomics for new-to-Rust contributors.
- **CI should cache `~/.cargo/registry`, `~/.cargo/git`, and `target/`** via `Swatinem/rust-cache` — Bevy pulls a huge transitive dep graph; without cache, CI time balloons.
- **Fixtures for Phase 2+ tests** will eventually include synthetic `.CC` files; Phase 1 establishes `/crates/wox-archive/tests/fixtures/` as the convention but does NOT populate it yet. Leave a README stub in that dir explaining the convention.

</specifics>

<deferred>
## Deferred Ideas

Items that came up in discussion that belong in other phases:

- **Commitlint CI enforcement** — deferred beyond v1.0. Single-maintainer discipline is sufficient; revisit if/when team grows or external contributors land.
- **`cargo xtask`-based guardrails** (asset-byte grep, etc.) — bash in workflow is sufficient for Phase 1. Revisit when guardrail count grows beyond ~3 checks.
- **macOS + Windows CI matrix** — v2 scope per PROJECT.md.
- **Cross-compilation CI** — v2+ scope.
- **`cargo-nextest` in CI** — post-Phase 3 reconsideration.
- **Edition 2024 / resolver 3 migration** — deferred beyond v1.
- **Pre-commit git hooks (lefthook / cargo-husky)** — not adopted in Phase 1; can be layered later if CI cycle time becomes too slow for local-feedback needs.
- **Commitlint / conventional-commits tooling** — see above.
- **IDE config sharing** (`.vscode/extensions.json` recommending rust-analyzer, Even Better TOML, etc.) — not blocking Phase 1; can be added ad-hoc without ceremony.
- **Automated Bevy version bumps via Dependabot/renovate** — contradicts "milestone boundaries only" policy; deliberately not configured.

### Reviewed Todos (not folded)

None — no todos matched Phase 1 scope in the pre-discuss todo cross-reference.

</deferred>

---

*Phase: 01-foundations*
*Context gathered: 2026-04-16*
