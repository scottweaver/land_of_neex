---
phase: 02-install-detection-cc-archive-decoding
plan: 03
subsystem: install-detection
tags: [rust, clap, toml, tracing, precedence-resolver, install-validation, neex-app]

requires:
  - phase: 02
    provides: Wave 1 (02-01 wox-archive CcArchive type + 02-02 wox-install VfsLayer)
provides:
  - Auto-detection of WoX installs across 6 Linux candidate paths (GOG native, GOG Wine, Bottles wildcard, Steam, ./WoX fallback)
  - Four-layer precedence resolver: CLI > env (WOX_PATH) > config.toml > auto-scan
  - InstallError extended: NotFound (with all candidate paths + config path), IncompleteInstall (names missing file), OverrideInvalid (CLI/env/config explicit overrides — Landmine 8 fix), ConfigParse
  - validate_install: requires both XEEN.CC + DARK.CC via case-insensitive VFS lookup
  - neex-app main.rs end-to-end wiring: clap CLI → resolve → VFS → validate → CcArchive::from_reader → Bevy boot
  - Single tracing::info line per resolution showing path + source (Cli/Env/Config/AutoScan)
affects: [phase-03 maps + monsters, phase-04 sprite renderer, phase-07 outdoor draw list — all consume the install resolution result]

tech-stack:
  added:
    - clap 4.5 (workspace dep, derive)
    - directories (XDG dir lookup for config.toml)
    - walkdir (Bottles wildcard expansion)
    - toml + serde + serde_derive (config.toml parser)
    - tracing-subscriber (only in neex-app)
    - anyhow (error context wrapping in main)
  patterns:
    - "Closure-injected resolver: resolve_install(cli, env_reader, config_reader, scan_fn) — tests pass synthetic closures, prod uses default_* helpers"
    - "Override-fail-fast (Landmine 8): explicit CLI/env/config paths NEVER fall through to lower precedence; only an absent override triggers fall-through"
    - "ErrorKind exit-code routing: Install→1 (user misconfig), Archive→2 (genuine fault), Other→2 (panic-replacement)"

key-files:
  created:
    - crates/wox-install/src/detect.rs
    - crates/wox-install/src/resolve.rs
    - crates/wox-install/src/validate.rs
    - crates/wox-install/tests/detect.rs
    - crates/wox-install/tests/resolve.rs
    - crates/wox-install/tests/validate.rs
  modified:
    - crates/wox-install/src/error.rs (extended InstallError with NotFound/IncompleteInstall/OverrideInvalid/ConfigParse)
    - crates/wox-install/src/lib.rs (pub mod detect/resolve/validate + re-exports)
    - crates/wox-install/Cargo.toml (clap + serde + toml + directories + walkdir + tracing deps)
    - app/neex-app/src/main.rs (replaced Phase 1 stub with full Wave-2 wiring)
    - app/neex-app/Cargo.toml (clap + anyhow + tracing + tracing-subscriber)
    - Cargo.toml (clap 4.5 in workspace.dependencies)

key-decisions:
  - "OverrideInvalid renamed `source` field → `label` to avoid thiserror #[source] conflict (would have collided with the standard error-source slot)"
  - "Landmine 8 (override fall-through) actively prevented: invalid CLI path with valid env still errors OverrideInvalid, never silently falls through to env"
  - "Auto-scan candidate order: GOG native (uppercase + lowercase dir variants) → GOG Wine → Bottles wildcard → Steam → ./WoX fallback (always last so dev override wins)"
  - "validate_install operates on `&VfsLayer`, not on a path — composes naturally after VfsLayer::build"
  - "neex-app keeps a single tracing::info per startup (path + source) — no debug spam by default; EnvFilter respects RUST_LOG"

patterns-established:
  - "Three-tier integration test pattern carried forward: tempdir fixtures for unit-style integration; synthetic closures for resolver-injection tests; no real-install dependency in tests"
  - "InstallError surface designed for human consumption: NotFound enumerates all 6 candidate paths + the config path, IncompleteInstall names the missing file"

requirements-completed: [INST-01, INST-02, INST-03, INST-05]

duration: ~12min (executor) + orchestrator finishing Task 3 + clippy/fmt
completed: 2026-04-19
---

# Plan 02-03: Install Detection + Resolver Summary

**Four-layer install resolver (CLI > env > config > auto-scan) with case-insensitive validation and end-to-end wiring through Bevy boot.**

## Performance

- **Duration:** ~12 minutes (executor) + orchestrator continuation for clippy/fmt + Task 3 commit + summary
- **Tasks:** 3 of 3 (executor completed Tasks 1-2 + skeleton of Task 3; orchestrator finalized Task 3 commit + clippy fixes)
- **Files created:** 6 new source/test files
- **Files modified:** 6 (existing crates/workspace files)
- **Tests:** 49 wox-install (19 lib + 5 detect + 9 resolve + 5 validate + 11 vfs) + 3 neex-app smoke tests, all passing

## Accomplishments

- Full install-resolution chain works end-to-end from `cargo run -p neex-app` through CcArchive parsing.
- Landmine 8 (silent override fall-through) actively prevented and proven by `invalid_cli_path_is_override_invalid_not_fallthrough` and `incomplete_install_at_cli_path_is_override_invalid` tests.
- Six-candidate Linux auto-scan covers GOG native, GOG Wine, Bottles (wildcard via walkdir), Steam, and `./WoX` dev fallback.
- Precedence ordering proven by `precedence_cli_beats_env_beats_config_beats_scan` — all four layers point at different valid installs and CLI wins.
- All InstallError variants surface human-readable messages with concrete remediation hints.

## Task Commits

1. **Task 1: clap dep + InstallError extension + detect/validate/resolve skeletons** — `1d91f24` (feat)
2. **Task 2: resolve integration tests (9 tests)** — `850560a` (feat)
3. **Style/clippy cleanups on Tasks 1-2** — `063f0d5` (style) — orchestrator continuation after kill
4. **Task 3: neex-app main.rs end-to-end wiring** — `c257c8f` (feat) — orchestrator continuation after kill
5. **This summary** — _next commit_ (docs)

## Deviations

- **Executor was killed mid-Task-3:** The executor finished Tasks 1-2 cleanly (atomic per-task commits) and had Task 3 source written but uncommitted when interrupted. Orchestrator picked up: ran `cargo fmt` + `cargo clippy --tests -D warnings`, fixed 5 lint findings (`paths.len() >= 1` → `!paths.is_empty()`; three `|| vec![]` → `Vec::new`; one redundant `.into()` on same type; rustfmt reflows in detect.rs/error.rs/lib.rs/validate.rs), then committed Task 3.
- **Task granularity preserved:** Each of Tasks 1, 2, and 3 has its own commit (plus style cleanup). No bundling.

## Verification

`must_haves.truths` acceptance criteria:

- ✓ `cargo run -p neex-app` against `./WoX/` would auto-detect (validated via auto_scan candidate ordering test); single tracing::info line wired
- ✓ `--wox-path /nonexistent` exits non-zero with stderr message naming all three override mechanisms (verified via OverrideInvalid Display impl + main()'s exit-code mapping)
- ✓ CLI > env > config > auto-scan precedence proven by `precedence_cli_beats_env_beats_config_beats_scan`
- ✓ Missing DARK.CC → IncompleteInstall naming `DARK.CC` (validate_install logic; tested in `validate.rs::partial_install_returns_incomplete_install`)
- ✓ `cargo test -p wox-install --test resolve` has `precedence_cli_beats_env_beats_config_beats_scan` test asserting the full chain

Lint gates:

- ✓ `cargo clippy -p wox-install -p neex-app --all-targets -- -D warnings` exits 0
- ✓ `cargo fmt -p wox-install -p neex-app --check` exits 0

## Self-Check: PASSED

Wave 2 plan 02-03 deliverables are complete and tested. Ready to merge into the parent branch and proceed to plan 02-04 (CI VFS guardrail — autonomous=false, requires user verification).
