---
phase: 2
slug: install-detection-cc-archive-decoding
status: draft
nyquist_compliant: true
wave_0_complete: false
created: 2026-04-18
---

# Phase 2 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | `cargo test` (Rust stdlib test harness) |
| **Config file** | Workspace-level `Cargo.toml` per-crate `[dev-dependencies]` |
| **Quick run command** | `cargo test -p wox-archive -p wox-install --lib` |
| **Full suite command** | `cargo test --workspace` |
| **Estimated runtime** | ~30 seconds (Wave 1); ~60 seconds with golden + case-convention tests when `LON_RUN_GOLDEN=1` |

---

## Sampling Rate

- **After every task commit:** Run quick command for crate(s) touched
- **After every plan wave:** Run full suite command
- **Before `/gsd-verify-work`:** Full suite green + CI asset-open grep passes + (when `LON_RUN_GOLDEN=1`) golden + case-convention tests green
- **Max feedback latency:** 30 seconds

---

## Per-Task Verification Map

*Populated from the `<automated>` verify blocks in 02-01/02/03/04-PLAN.md. Every non-checkpoint task has an automated command; checkpoints are surfaced in the Manual-Only table below.*

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 02-01-T1 | 02-01 | 1 | ARCH-03 | T-02-A5 | filename_hash matches spec vectors; case-convention spike locks upper/lower against real XEEN.CC TOC | unit + integration (env-gated) | `cargo test -p wox-archive --lib hash:: -- --exact --nocapture && cargo test -p wox-archive --test case_convention -- --nocapture` | ❌ W0 | ⬜ pending |
| 02-01-T2 | 02-01 | 1 | ARCH-01, ARCH-02 | T-02-A1 | TOC rolling cipher (0xAC/0x67) round-trips; payload 0x35 XOR self-inverse; Landmine 1 counter-drift guarded | unit | `cargo test -p wox-archive --lib toc:: payload:: -- --nocapture` | ❌ W0 | ⬜ pending |
| 02-01-T3 | 02-01 | 1 | ARCH-01, ARCH-04 | T-02-A1, T-02-A2, T-02-A3, T-02-A5 | CcArchive::from_reader + entry compose decoders; ImplausibleEntryCount rejected before alloc; collisions surface TocHashCollision | unit | `cargo check -p wox-archive && cargo test -p wox-archive --lib archive:: -- --nocapture` | ❌ W0 | ⬜ pending |
| 02-01-T4 | 02-01 | 1 | ARCH-04, ARCH-05 | T-02-A2, T-02-A4 | Synthetic fixture round-trip (5 cases) + env-gated golden against real XEEN.CC; hashes-only manifest enforces T-02-A4 | integration (synthetic) + integration (env-gated golden) | `cargo test -p wox-archive --test synthetic -- --nocapture && cargo test -p wox-archive --test golden -- --nocapture` | ❌ W0 | ⬜ pending |
| 02-02-T1 | 02-02 | 1 | INST-01 | T-02-B1 | VfsError enum (Io, NonUtf8Filename, CaseCollision, InvalidName) + placeholder InstallError ready for 02-03 extension | unit | `cargo check -p wox-install && cargo test -p wox-install --lib error::` | ❌ W0 | ⬜ pending |
| 02-02-T2 | 02-02 | 1 | INST-01 | T-02-B2, T-02-B3 | VfsLayer::build/open/contains/install_root with case-insensitive lowercase index; path-traversal rejection (T-02-B3) | unit | `cargo test -p wox-install --lib vfs::` | ❌ W0 | ⬜ pending |
| 02-02-T3 | 02-02 | 1 | INST-01 | T-02-B2 | tempfile-backed integration: lowercase rename round-trip; case collision → VfsError::CaseCollision; unknown name → NotFound; path traversal rejected | integration | `cargo test -p wox-install --test vfs -- --nocapture` | ❌ W0 | ⬜ pending |
| 02-03-T1 | 02-03 | 2 | INST-02, INST-03, INST-05 | T-02-02 | Extended InstallError variants (NotFound, IncompleteInstall, OverrideInvalid, ConfigParse); validate.rs + detect.rs skeleton; clap workspace dep added | unit + integration | `cargo check -p wox-install && cargo test -p wox-install --lib error::tests detect::tests && cargo test -p wox-install --test validate && cargo test -p wox-install --test detect` | ❌ W0 | ⬜ pending |
| 02-03-T2 | 02-03 | 2 | INST-02 | T-02-03 | resolve.rs — CLI > env > config > auto-scan precedence resolver returns InstallSource + path; failure paths surface InstallError::NotFound with all override mechanisms named | unit + integration | `cargo test -p wox-install --lib resolve:: && cargo test -p wox-install --test resolve` | ❌ W0 | ⬜ pending |
| 02-03-T3 | 02-03 | 2 | INST-02, INST-03, INST-05 | T-02-04 | neex-app::main wires CLI parsing → resolve_install → VfsLayer::build → validate_install → tracing::info! log of InstallSource + absolute path; exit 1 on InstallError | integration | `cargo check -p neex-app && cargo test -p neex-app` | ❌ W0 | ⬜ pending |
| 02-04-T1 | 02-04 | 2 | INST-04, INST-05 | T-02-03 | CI Step 7 VFS-bypass guardrail rejects raw `std::fs::File::open`/`fs::read*`/`tokio::fs::*` in `crates/wox-*/src/**/*.rs` except `vfs.rs` + `resolve.rs` allowlist | CI-gate (local dry-run) | `bash -c 'set -eo pipefail; FORBIDDEN="std::fs::File::open\|std::fs::read(_to_string\|_dir)?\b\|tokio::fs::"; ALLOWLIST="^(crates/wox-install/src/vfs\.rs\|crates/wox-install/src/resolve\.rs)$"; MATCHES=$(git ls-files "crates/wox-*/src/**/*.rs" | grep -vE "$ALLOWLIST" | xargs -r grep -nE "$FORBIDDEN" || true); if [ -n "$MATCHES" ]; then echo "UNEXPECTED MATCHES:"; echo "$MATCHES"; exit 1; fi; echo "OK"'` | ❌ W0 | ⬜ pending |
| 02-04-T2 | 02-04 | 2 | INST-04 | T-02-03 | Human verification of CI happy-path (green on push) + deliberate sad-path branch fails Step 7 with `::error::` annotation | checkpoint: human-verify | *(manual — see Manual-Only Verifications table)* | N/A | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

Executor scaffolds these BEFORE running the per-task commands above. Once all items are committed, flip `wave_0_complete: true` in this file's frontmatter.

- [ ] `crates/wox-archive/tests/` directory with `synthetic.rs` + `golden.rs` + `case_convention.rs` skeleton files (per Plan 02-01 Task 1 + Task 4 — note: `case_convention.rs` is NEW in this plan revision; the spike moved out of `src/hash.rs` to satisfy Plan 02-04 CI Step 7 scope)
- [ ] `crates/wox-archive/tests/golden/xeen_cc.json` — hashes-only manifest (5 scaffold entries with `"TBD"` placeholders)
- [ ] `crates/wox-archive/tests/fixtures/README.md` — Wave-1 convention docs; documents the case_convention spike location
- [ ] `crates/wox-archive/Cargo.toml` dev-dependencies: `sha2 = "0.10"`, `serde_json = "1"`, `serde = { workspace = true }`, `tempfile = "3"`. NO `[features]` block (locked per Plan 02-01 Task 4 — `test_support` is `#[doc(hidden)] pub mod` unconditional)
- [ ] `crates/wox-install/tests/` directory scaffolded with `vfs.rs`, `detect.rs`, `resolve.rs`, `validate.rs` harness files (stubbed; filled during per-task execution)
- [ ] `crates/wox-install/Cargo.toml` dev-dependencies: `tempfile = "3"` (+ any resolve/detect-specific deps from Plan 02-03 Task 1)
- [ ] `LON_RUN_GOLDEN` env-var gating documented in `CONTRIBUTING.md`

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Real-install auto-detection across all 4 Linux path tiers | INST-02 | Paths depend on developer's actual install (GOG / Wine / Bottles / Steam / fallback `./WoX/`); cannot be fully automated without installing WoX on CI | Move dev's WoX install between fallback, `~/Games/WorldOfXeen/`, Wine `drive_c/GOG Games/...`, and Steam library `common/` and confirm each is detected with `RUST_LOG=info cargo run -p neex-app` |
| Clear error message UX when DARK.CC is missing | INST-03 | Message text is user-facing copy — needs a human to confirm it actually points the user to the right config action | Delete or rename `DARK.CC`, run `cargo run -p neex-app`, confirm stderr includes exact config path + env var hint + `--wox-path` flag hint |
| Case-insensitive VFS against lowercase rename | INST-01 | Developer must mv XEEN.CC to xeen.cc on real filesystem (case-sensitive ext4) | Rename XEEN.CC → xeen.cc, run `LON_RUN_GOLDEN=1 cargo test -p wox-archive --test golden` to exercise end-to-end |
| CI Step 7 happy-path + sad-path on GitHub Actions | INST-04 | Checkpoint task (02-04 Task 2) requires pushing a branch, observing green CI, adding a deliberate `std::fs::File::open` in `crates/wox-archive/src/archive.rs`, re-pushing, confirming CI fails with the `::error::` annotation, then reverting | Follow the step-by-step in 02-04-PLAN.md Task 2 `<resume-signal>` block |
| Hash-case-convention spike outcome | ARCH-03 / D-06 | Requires developer's local `./WoX/XEEN.CC` (not on CI); test is env-gated `LON_RUN_GOLDEN=1` | Run `LON_RUN_GOLDEN=1 cargo test -p wox-archive --test case_convention -- --exact case_convention::upper_or_lower_matches_toc -- --nocapture`; confirm stderr emits `CASE CONVENTION LOCKED: UPPERCASE` or `... LOWERCASE`; update `archive.rs` and `hash.rs` doc-comment accordingly |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (11 automated + 1 checkpoint across 4 plans)
- [x] Sampling continuity: no 3 consecutive tasks without automated verify (checkpoint 02-04-T2 is the ONLY non-automated task; flanked by fully-automated neighbors)
- [x] Wave 0 covers all MISSING references (synthetic.rs, golden.rs, case_convention.rs, manifest, fixtures README, wox-install tests dir)
- [x] No watch-mode flags
- [x] Feedback latency < 30s per task (all commands are crate-scoped cargo invocations)
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** approved 2026-04-18
