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

- **Rust 1.89.0** (pinned in `rust-toolchain.toml` — `rustup` will
  auto-install on first `cargo` invocation). Driven by Bevy 0.18.1's
  published MSRV; see [DEV_ENVIRONMENT_SETUP.md](DEV_ENVIRONMENT_SETUP.md)
  for full rationale.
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
