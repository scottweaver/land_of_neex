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
- **Rust** — `rustup` installs 1.89.0 automatically on first `cargo`
  invocation via the pinned `rust-toolchain.toml`.
- **mold linker** (recommended, see below).
- **System dev headers** — Wayland, X11, libxkbcommon, libudev, and GL
  need to be present at build time. Package names differ per distro;
  full per-distro commands (including Bazzite / atomic Fedora via
  distrobox) live in [DEV_ENVIRONMENT_SETUP.md](DEV_ENVIRONMENT_SETUP.md).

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
├── rust-toolchain.toml           # Rust 1.89.0 pin
├── .cargo/config.toml            # mold linker config
├── crates/
│   ├── wox-install/              # locate the user's WoX install (Bevy-free)
│   ├── wox-archive/              # parse .CC archives (Bevy-free)
│   ├── wox-map/                  # decode MAZE/MOB/EVT/HED (Bevy-free)
│   ├── wox-sprite/               # decode sprites + palettes (Bevy-free)
│   ├── wox-text/                 # decode text tables (Bevy-free)
│   ├── neex-assets/              # Bevy AssetLoaders bridging wox-* crates
│   ├── neex-world/               # ECS: map, player, tile movement
│   ├── neex-render/              # 320x200 pixel-perfect render canvas
│   ├── neex-input/               # keyboard to intent events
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
- [`.planning/REQUIREMENTS.md`](.planning/REQUIREMENTS.md) — v1.0
  requirements across 10 categories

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

*Land of Neex — built on Linux. No game data shipped.*
