# Bevy Version Notes — Land of Neex

**Purpose:** Record which Bevy version this project is pinned to, why, when
to bump, and what migration work is pending. Bevy ships a breaking minor
release every ~3 months; without a written policy, a multi-year passion
project churns through 8+ major versions before v1.0 Full ships.

---

## Current Pin

**Bevy version:** `0.18` (caret, in `Cargo.toml` `[workspace.dependencies]`)
**Cargo specifier:** `bevy = { version = "0.18", default-features = false, features = [...] }`
**Rust toolchain:** 1.89.0 (pinned in `rust-toolchain.toml`)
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
| 2026-04-16 | 0.18 | 1.89.0 | v1.0 (planning) | Initial pin. `default-features = false` with explicit feature list per `STACK.md` recommendations. No community Bevy-ecosystem plugins adopted yet — Phase 1 ships the workspace skeleton only. |

---

*Updated: 2026-04-16 (Phase 1 / Milestone v1.0)*
