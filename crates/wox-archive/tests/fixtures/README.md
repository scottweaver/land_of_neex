# wox-archive test fixtures

This directory holds synthetic `.CC` fixture files used by `wox-archive`'s
test suite (Phase 2).

## Convention

- Fixtures are hand-constructed tiny CC archives — never extracted from a
  real game install. The repo must not contain any `XEEN.CC` / `DARK.CC` /
  `MAZE*` / `*.TIL` / `*.PAL` bytes (see `.gitignore` and CI guardrail).
- Golden-file tests against the developer's real `XEEN.CC` live in
  `tests/golden.rs` and read the file from the resolved install path at
  test time. They are opt-in via `cargo test --features golden` and not
  enabled in CI.

## Phase 1 status

This directory is intentionally empty except for this README. Phase 2
will populate it with `minimal.cc`, `two-entries.cc`, and similar
synthetic fixtures.
