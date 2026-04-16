# Dev Environment Setup

This document captures everything you need to build and run Land of Neex on Linux, including the traps we've hit in practice. For project intro and usage, see [README.md](README.md). For policy rules, see [CONTRIBUTING.md](CONTRIBUTING.md).

## TL;DR

You need three things:

1. **Rust toolchain** — `rustup`. The exact version is pinned in `rust-toolchain.toml` (currently **1.89.0**) and auto-downloaded on first `cargo` call. Do not install Rust through your package manager.
2. **`mold` linker** — invoked by `.cargo/config.toml` for fast builds. Falling back to system `ld` works but is much slower; see [Opting out of mold](#opting-out-of-mold) below.
3. **System dev libraries** — Bevy links against Wayland, X11, libxkbcommon, libudev, and GL at build time. Package names differ per distro (see table below).

Once those are in place:

```bash
git clone <repo>
cd land_of_neex
cargo run -p neex-app
```

The `rust-toolchain.toml` ensures everyone is on the same compiler; the `.cargo/config.toml` selects mold.

## Why the exact Rust version matters

- Bevy 0.18.1's published MSRV is **1.89.0** — Cargo refuses to build otherwise.
- Transitive deps `wgpu 27` and `image 0.25.10` require 1.88.
- Bevy internally uses `edition = "2024"`, which requires 1.85+.

Our workspace stays on `edition = "2021"` (decision D-03), so you do **not** need a 1.85+ compiler to write code here — but you need 1.89+ to link against Bevy. Upgrade cadence is milestone boundaries only (D-11).

The `rust-toolchain.toml` at the repo root is the single source of truth. `rustup` reads it automatically on every `cargo` invocation and downloads the pinned toolchain on demand.

## Installing Rust (all distros)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
```

Then the first `cargo` command inside this repo will pull `1.89.0` automatically. No version management required beyond that.

## System dependencies by distro

| Package role | Fedora / RHEL | Debian / Ubuntu | Arch |
|---|---|---|---|
| C compiler | `gcc gcc-c++` | `build-essential` | `base-devel` |
| mold linker | `mold` | `mold` | `mold` |
| pkg-config | `pkgconf-pkg-config` | `pkg-config` | `pkgconf` |
| Wayland client | `wayland-devel` | `libwayland-dev` | `wayland` |
| Keymap (xkb) | `libxkbcommon-devel` | `libxkbcommon-dev` | `libxkbcommon` |
| X11 core | `libX11-devel` | `libx11-dev` | `libx11` |
| X11 cursor | `libXcursor-devel` | `libxcursor-dev` | `libxcursor` |
| X11 randr | `libXrandr-devel` | `libxrandr-dev` | `libxrandr` |
| X11 input | `libXi-devel` | `libxi-dev` | `libxi` |
| udev (libudev) | `systemd-devel` | `libudev-dev` | `systemd-libs` |
| OpenGL headers | `mesa-libGL-devel` | `libgl1-mesa-dev` | `mesa` |

You need both Wayland **and** X11 headers regardless of which compositor you run — Bevy/winit detects at runtime and links against both at build time.

### Fedora (mutable / Workstation)

```bash
sudo dnf install -y mold wayland-devel libxkbcommon-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel \
  systemd-devel mesa-libGL-devel gcc gcc-c++ pkgconf-pkg-config
```

### Debian / Ubuntu

```bash
sudo apt install -y build-essential mold pkg-config \
  libwayland-dev libxkbcommon-dev libx11-dev libxcursor-dev \
  libxrandr-dev libxi-dev libudev-dev libgl1-mesa-dev
```

### Arch

```bash
sudo pacman -S --needed base-devel mold pkgconf wayland libxkbcommon \
  libx11 libxcursor libxrandr libxi systemd-libs mesa
```

## Bazzite, Silverblue, Kinoite (immutable / atomic Fedora)

These images have a read-only base, so `dnf install` on the host doesn't work. There are two supported approaches:

### Recommended: develop inside a `distrobox` container

Keeps the host image pristine, gives you a normal Fedora environment with working `dnf`, and forwards your display / dbus / home directory automatically so Bevy windows still render on your host compositor.

```bash
# One-time setup
distrobox create --name neex-dev --image registry.fedoraproject.org/fedora:43
distrobox enter neex-dev

# Inside the container (sudo + dnf work normally)
sudo dnf install -y mold wayland-devel libxkbcommon-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel \
  systemd-devel mesa-libGL-devel gcc gcc-c++ pkgconf-pkg-config

# Your home dir is auto-mounted — cd straight in and build
cd ~/Projects/land_of_neex
cargo run -p neex-app
```

Re-enter any time with `distrobox enter neex-dev`. `~/.cargo` and `~/.rustup` are shared with the host, so the toolchain only needs to be installed once.

### Alternative: `rpm-ostree` package layering on the host

Persistent on the host image but requires a reboot per change, and every Bazzite image bump re-merges the layered packages.

```bash
rpm-ostree install mold wayland-devel libxkbcommon-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel \
  systemd-devel mesa-libGL-devel gcc gcc-c++ pkgconf-pkg-config
sudo systemctl reboot
```

Fine if your dev deps rarely change. Choose distrobox if you iterate on them.

## Opting out of mold

`.cargo/config.toml` sets `-fuse-ld=mold` for `x86_64-unknown-linux-gnu`. If mold isn't installed you'll see:

```
collect2: fatal error: cannot find 'ld'
```

The fix is `install mold` via your package manager (every table above includes it). If you genuinely cannot, rename the config out of the way for the session:

```bash
mv .cargo/config.toml .cargo/config.toml.off
cargo build
# ... remember to rename it back before committing
```

Cargo will fall back to whichever system linker `cc` defaults to. Builds will be noticeably slower but functional.

## `dev-fast` feature (dynamic linking)

For the fastest incremental rebuild loop, opt into Bevy's dynamic linking:

```bash
cargo run -p neex-app --features dev-fast
```

This is **developer-only** — never enable it in release builds or CI, and never set it as default (decision D-13). You can verify it's wired up correctly with:

```bash
ldd target/debug/neex-app | grep -i bevy
# Expected: libbevy_dylib.so => ...
```

## Verifying the build

Four commands from the repo root — they catch the most common setup problems:

```bash
# 1. Toolchain resolved from rust-toolchain.toml
rustc --version
# Expected: rustc 1.89.0 (<hash> <date>)

# 2. Workspace compiles, runs, and opens a window
cargo run -p neex-app
# Expected: "Land of Neex" window at 1280x800, closes cleanly

# 3. Dynamic-linking feature works
cargo run -p neex-app --features dev-fast
ldd target/debug/neex-app | grep -i bevy
# Expected: libbevy_dylib.so line

# 4. Crate count matches the workspace spec (11 crates)
cargo metadata --format-version 1 --no-deps \
  | python3 -c "import sys,json; d=json.load(sys.stdin); \
      names=sorted(p['name'] for p in d['packages']); \
      print(f'{len(names)} crates:'); [print(f'  - {n}') for n in names]"
# Expected: 11 crates listed
```

## Troubleshooting

### `feature \`edition2024\` is required`

Your installed toolchain is older than 1.85. `rust-toolchain.toml` should have auto-downloaded 1.89 — check you invoked `cargo` from inside the repo and that `rustup` is on your PATH (`. "$HOME/.cargo/env"` in your shell rc).

### `rustc X.Y.Z is not supported by the following packages: bevy@0.18.1 requires rustc 1.89.0`

Same cause as above — Rust is below the pin. Force a refresh:

```bash
rustup update
rustup show           # confirms 1.89.0 is active in this directory
```

### `cannot find 'ld'` during link

mold not installed. See [System dependencies by distro](#system-dependencies-by-distro) or [Opting out of mold](#opting-out-of-mold).

### `Package 'wayland-client' not found` (or `libxkbcommon`, `x11`, etc.)

System dev headers missing. Install the full list from the table for your distro — not just the one named in the error, because the next missing package will fail on the retry.

### Window opens black / crashes on start

Make sure graphics drivers are installed for your GPU (mesa for AMD/Intel, the NVIDIA proprietary stack for NVIDIA). Inside distrobox, the host's Vulkan ICD and DRI nodes are forwarded automatically; no extra setup needed.

### `Bring Your Own WoX install`

The game engine expects a legally-acquired Might & Magic: World of Xeen install. See the BYO-WoX section in [README.md](README.md) for where to place the files. The repo's `.gitignore` hard-blocks the original asset bytes — see [CONTRIBUTING.md](CONTRIBUTING.md#no-committed-assets) for why.

## CI parity

Our GitHub Actions CI (`.github/workflows/ci.yml`) provisions the Ubuntu equivalent of the Debian column in the dependency table, installs mold, and respects `rust-toolchain.toml` via `dtolnay/rust-toolchain@stable`. If you can build locally with the commands above, CI will build too — and vice versa. When a dep changes, update both the CI workflow and this document in the same commit.

## Provenance

This guide is a living document. Environment gotchas that surface during phase execution get folded back here so the next contributor doesn't re-hit them. See `.planning/phases/01-foundations/01-01-workspace-skeleton-SUMMARY.md` Deviations section for the original toolchain-pin incident that motivated the first version.
