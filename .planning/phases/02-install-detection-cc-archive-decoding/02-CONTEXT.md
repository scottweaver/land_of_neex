# Phase 2: Install Detection + CC Archive Decoding - Context

**Gathered:** 2026-04-18
**Status:** Ready for research (research flag open) → planning

<domain>
## Phase Boundary

Phase 2 delivers the **asset pipeline entry point**: the app can locate a user's WoX install, validate it, and correctly read any sub-file out of `XEEN.CC` / `DARK.CC` by name — with case-insensitive filesystem access gated through a `VfsLayer` shim. Scope:

- Install detection: auto-scan GOG/wine/Steam paths + `./WoX/` fallback; override via CLI (`--wox-path`), env (`WOX_PATH`), and `config.toml` with precedence CLI > env > config > auto-scan
- Install validation: XEEN.CC + DARK.CC both present (case-insensitive); clear error when missing
- `VfsLayer`: lowercase → actual-case filename index built at detection time; the only route to WoX asset bytes; CI grep rule forbids raw `std::fs::File::open` on WoX paths
- `CcArchive` reader: TOC rolling-XOR decrypt, 0x35 payload XOR decrypt, 16-bit rotate-and-add filename hash lookup — each independently unit-tested
- Tests: in-tree synthetic CC fixtures (always on CI) + golden-file tests against dev's real XEEN.CC (skip-when-absent on CI)

**Sequencing inside the phase:** Phase 2 splits into two waves to minimize time-to-first-pixel. This is a planning ordering decision, not a scope cut — all 10 requirements (INST-01..05, ARCH-01..05) ship in this phase.

- **Wave 1 — ARCH-first (unblocks Phase 3):** Minimal VFS (narrow INST-04 slice: lowercase-index over install root, accepts a hardcoded `./WoX/` path for now) + full ARCH-01..05 (TOC XOR, payload XOR, hash, tests). This is the critical path to letting Phase 3 sprite/palette decoders start.
- **Wave 2 — Install polish:** INST-01 auto-scan, INST-02 override precedence (CLI/env/config.toml), INST-03 XEEN.CC + DARK.CC validation gate, INST-05 missing-install error message, and the CI grep rule banning raw `File::open` on WoX paths. Lands after Wave 1 proves archive reading works end-to-end against the dev's `./WoX/`.

Out of Phase 2 (downstream): map/sprite/palette decoders (Phase 3), Bevy asset pipeline (Phase 4), render canvas (Phase 5), movement (Phase 8). `INTRO.CC` and save-game CC variants are explicitly out of scope (different encryption rules; not on Phase 3 critical path).

The phase boundary is FIXED. New capabilities belong in other phases.

</domain>

<decisions>
## Implementation Decisions

### Phase Sequencing (Wave 1 / Wave 2)

- **D-01:** Phase 2 executes in two waves in the PLAN.md, ordered by how fast they unblock Phase 3's pixel-on-screen path. Wave 1 lands first (ARCH-01..05 + minimal VFS for INST-04); Wave 2 lands second (INST-01, -02, -03, -05, CI grep rule). The wave split is a **plan ordering decision**, not a scope cut — all Phase 2 requirements ship in this phase before Phase 3 starts planning. Rationale: concrete game-data reading visible to the dev ASAP; install-detection polish does not affect the developer's own machine (which has `./WoX/` at the fallback path), so it can land second without slowing the visible-progress path.
- **D-02:** Wave 1 hardcodes `./WoX/` as the install root (no CLI/env/config lookup yet). The VFS built in Wave 1 is **passed a path**; it does not scan for it. Wave 2 replaces the hardcoded path with the full resolution chain. This is the Wave-1 narrowing of INST-04.

### Archive + VFS API Shape

- **D-03:** `CcArchive::from_reader(impl Read + Seek) -> Result<CcArchive>` — construction takes a reader, not a filesystem path. The VFS does file I/O; `wox-archive` does parsing. This decouples the two crates (Bevy-free remains easy; testing CcArchive against in-memory synthetic fixtures does not touch disk). Rationale: aligns with Pitfall 8's three-layer discipline (format ↔ logic ↔ render) applied inside Phase 2's own scope (io ↔ parse).
- **D-04:** `CcArchive::entry(name: &str) -> Result<Option<Vec<u8>>>` — eager full-payload decrypt, not streaming. `None` for unknown name, `Err` for decryption failure. Rationale: Phase 3 decoders (sprite, palette, map) want the whole file anyway; payloads are small (<1MB per entry in XEEN.CC at v1 scope); eager `Vec<u8>` is the simplest golden-file test shape.
- **D-05:** TOC is eagerly decrypted on `from_reader`; `CcArchive` caches the decrypted TOC for the lifetime of the value. Subsequent `entry()` calls are hash-lookup + on-demand payload XOR. Rationale: the rolling-XOR TOC must be decrypted in one pass from byte 0 anyway (Pitfall 3 warns of rolling-XOR drift); lazy-TOC would add interior mutability for negligible startup savings.
- **D-06:** `entry()` lowercases the name internally before computing the 16-bit rotate-and-add hash. Callers may pass any casing. Rationale: Pitfall 3 explicitly warns the hash must be computed on lowercased bytes or internal references miss silently; forcing this inside `CcArchive` removes one way to get it wrong.
- **D-07:** Wave-1 VFS surface is `fn open(&self, name: &str) -> io::Result<impl Read + Seek>`. Under the hood, the VFS reads the requested file once into an `Arc<[u8]>` and returns a `Cursor`, so the archive gets the seeks it needs and multiple callers can cheaply re-open the same file. VFS owns the lowercase→actual-case index for the install root. Scope is **flat root filenames only** in Wave 1 (XEEN.CC, DARK.CC, INTRO.CC live at the root; that's all Phase 2 needs). Subdir handling (e.g., `MUSIC/`) is deferred to whatever later phase actually needs it.
- **D-08:** Internal modular structure of `wox-archive` (hidden behind the public `CcArchive` type): separate `CcTocDecryptor`, `CcPayloadDecryptor`, `CcFilenameHasher` units, each independently unit-tested against hand-crafted byte vectors before integrating into the full `from_reader`/`entry` paths. Rationale: Pitfall 3 explicitly calls this out as the anti-pattern to avoid ("conflate TOC rolling XOR with payload 0x35 XOR"). Public surface stays small; correctness surface is decomposed.

### Archive Kind Scope

- **D-09:** Wave-1 (and this phase as a whole) targets `XEEN.CC` and `DARK.CC` — the two game-data archives with 0x35 payload XOR. `INTRO.CC` is deferred (different encryption rules per Pitfall 3; not on Phase 3's critical path; title-screen rendering is not a v1 milestone beat). Save-game CC variants are out of v1 scope entirely.
- **D-10:** No `ArchiveKind` enum in v1 — `CcArchive` assumes the game-data encryption scheme. A `// TODO(v1.1+): parametrize for INTRO.CC / save CCs` comment marks the extension point. Rationale: building the enum now for one implemented variant is speculative; adding it when the second variant lands is a known-cost refactor.

### Modding-Seam Plumbing (Pitfall 10)

- **D-11:** Wave 1 ships a **single `CcArchive`**, not a layered `Vec<ArchiveSource>` resolver. A `// TODO(v1.1): layer behind ArchiveSource trait for mod overlay semantics (Pitfall 10)` comment lands at the consumer site (where `neex-app` or an asset plugin picks up `CcArchive` from the VFS). Rationale: explicit, deliberate deferral with a breadcrumb. The resolver is ~1 trait + ~1 enum + 1 migration of the call sites when v1.1 modding work starts — cheap enough to pay later; accelerating v1.0 critical path is worth the known-cost refactor.

### Testing

- **D-12:** Three-tier testing per Pitfall 9, scoped for Phase 2:
  1. **Unit tests** — hand-crafted byte vectors against `CcTocDecryptor`, `CcPayloadDecryptor`, `CcFilenameHasher` independently. Always run on CI.
  2. **Synthetic-fixture integration tests** — in-tree `.CC` byte blobs built from known inputs, round-tripped through `CcArchive::from_reader` + `entry()`. Always run on CI.
  3. **Golden-file tests against dev's real `XEEN.CC`** — a hashes-only manifest (~5 known entries with SHA-256 of decrypted first N bytes each) checked at `crates/wox-archive/tests/golden/`. Tests skip gracefully when `./WoX/XEEN.CC` is absent (CI case); run locally where it exists.
- **D-13:** Golden-file manifest format: JSON (machine-readable, diff-clean, no new dev dep — `serde_json` is already implied by the stack). Entries picked for golden-file testing: 1 palette file, 1 small `.TIL`, 1 known text/copy-protection file, 1 sprite file, 1 map `.DAT` — spread across category so coverage catches category-specific bugs (see Pitfall 3 "unit tests pass against synthetic but fail against real XEEN.CC").

### Error Model

- **D-14:** Per-crate `thiserror` enums for typed errors (`wox_archive::CcArchiveError`, `wox_install::InstallError`, `wox_install::VfsError`). Boundary code in `neex-app` uses `anyhow::Result` to surface these to the user. Rationale: locked by project STACK.md; consistent with Rust ecosystem convention.
- **D-15:** Unknown sub-file name in `CcArchive::entry()` returns `Ok(None)` — not an error. The VFS returning "no such file on disk" IS an `io::Error`. Rationale: "this archive has no entry by that name" is a **query result**, not a fault; "can't even open the archive" IS a fault.

### Claude's Discretion

- Exact `thiserror` variants on `CcArchiveError` / `InstallError` / `VfsError` — derived from the actual failure modes encountered during implementation (corrupted TOC, hash collision, payload decrypt failure, install path missing, install path not a directory, etc.).
- Exact internal module file layout of `wox-archive` (`toc.rs` / `payload.rs` / `hash.rs` / `archive.rs` or similar) — Claude picks the cleanest structure consistent with D-08.
- Exact synthetic-fixture construction code in `crates/wox-archive/tests/` — Claude generates byte vectors directly rather than committing test `.CC` files (consistent with D-16 from Phase 1 — no asset patterns in the repo).
- Wave-1 VFS internal storage detail (`Arc<[u8]>` vs `Rc<[u8]>` vs mmap) — Claude picks `Arc<[u8]>` by default (cheap cloning, Send-friendly for future async; XEEN.CC is ~15MB so read-into-memory is trivial; mmap is premature optimization).
- Naming of the TODO-breadcrumb comments (D-10 `ArchiveKind` and D-11 `ArchiveSource`) — Claude writes them to be greppable for the v1.1 roadmap planner (e.g., `// TODO(v1.1): ...`).
- Where the hardcoded `./WoX/` path lives in Wave 1 — test constant vs a narrow `wox_install::dev_default_root()` helper. Claude picks the one easiest to ungrade in Wave 2.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents (researcher, planner, executor) MUST read these before acting.**

### Project-level contracts (mandatory)

- `.planning/PROJECT.md` — Vision, Core Value, Constraints (user-provided assets, Linux-only v1, clean-room legal), Key Decisions table.
- `.planning/REQUIREMENTS.md §Install Detection` (INST-01..05) and `§Archive Decoding` (ARCH-01..05) — authoritative acceptance criteria for this phase.
- `.planning/ROADMAP.md §Phase 2: Install Detection + CC Archive Decoding` — goal statement, 5 success criteria, research flag, dependencies (Phase 1).
- `.planning/STATE.md` — current project state, open Phase 2 research flag (CC TOC rolling-XOR + rotate-and-add hash cross-check against `woxar`).

### Phase-specific research (mandatory)

- `.planning/research/SUMMARY.md` — consolidated research findings; Phase 2 install detection + archive decoding sections.
- `.planning/research/PITFALLS.md` — particularly Pitfall 2 (Linux case-sensitivity → VFS), Pitfall 3 (CC archive decoding — TOC rolling XOR + 0x35 payload XOR + 16-bit hash, the three concerns to keep separate), Pitfall 9 (three-tier testing, golden-file strategy), Pitfall 10 (modding seam — single vs layered archive resolver), Pitfall 11 (no git-dep Bevy / CI enforcement — applies to any new deps).
- `.planning/research/ARCHITECTURE.md` §Recommended Project Structure (crate boundaries — `wox-install` and `wox-archive` are Bevy-free), §Modding Seam (why format crates stay Bevy-free).
- `.planning/research/STACK.md` — thiserror/anyhow error stack, `toml` / `directories` / `walkdir` / `bytes` / `binrw` crate picks relevant to Phase 2.
- `.planning/research/FEATURES.md` — feature list confirming archive + install are v1 core.

### Phase 1 context (mandatory — prior decisions constrain this phase)

- `.planning/phases/01-foundations/01-CONTEXT.md` — particularly D-01 (workspace layout), D-02 (workspace deps), D-04 (stub pattern for crates that land here), D-10 (CI bash-in-workflow grep pattern — the Wave-2 `File::open` rule extends this), D-16 (`.gitignore` asset globs — defense-in-depth for golden fixtures).

### External references (link-only; researcher fetches at `/gsd-research-phase 2`)

- [CC File Format — Xeen Wiki](https://xeen.fandom.com/wiki/CC_File_Format) — authoritative spec for archive structure, TOC rolling XOR, payload 0x35 XOR, 16-bit rotate-and-add hash. HIGH confidence per PITFALLS.md.
- [OpenXeen — busyDuckman/OpenXeen](https://github.com/busyDuckman/OpenXeen) — Java reference implementation; spec-tier (verify license at research phase).
- [XeenTools — HiPhish/XeenTools](https://github.com/HiPhish/XeenTools) — open-source tooling; spec-tier (verify license at research phase).
- [woxar — FrostyHitoshura/woxar](https://github.com/FrostyHitoshura/woxar) — CC extraction tool; research phase MUST cross-check TOC rolling-XOR schedule and rotate-and-add hash implementation against this (open research flag from STATE.md).
- Bevy `AssetServer` case-sensitivity issue #17064 — https://github.com/bevyengine/bevy/issues/17064 — confirms why Phase 2 rolls its own VFS rather than routing through Bevy's asset system.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

- `crates/wox-install/` and `crates/wox-archive/` crate stubs already exist from Phase 1 (D-04): empty `placeholder()` fn + one passing `#[test]`. Phase 2 fills these with real code; no crate creation needed.
- `Cargo.toml` workspace deps already pin `binrw = "0.15"` (ideal for byte-level parsing of the CC TOC structure), `bytes`, `thiserror`, `anyhow`, `serde`, `toml`, `directories`, `walkdir` — most of Phase 2's dep list is already pre-approved at the workspace level.
- `.github/workflows/ci.yml` already has a bash-step asset-byte grep pattern (Phase 1 D-10). Wave 2's `File::open` grep rule extends the same pattern — no new workflow file, just additional grep.
- `./WoX/` directory present on dev machine with `XEEN.CC`, `DARK.CC`, `INTRO.CC`, `MUSIC/` subdir, DOSBox configs, and manual PDF — this IS the golden-fixture source for D-12 tier 3 tests.

### Established Patterns

- **Crate Bevy-freeness:** `wox-*` crates are verified Bevy-free (Phase 1 D-01 constraint; Phase 2 must preserve this — no `bevy = {workspace = true}` in either `wox-install` or `wox-archive`). Downstream modding relies on this (Pitfall 10).
- **Workspace deps:** Any new dep Phase 2 needs beyond the pre-approved set goes through `[workspace.dependencies]` at root, not crate-local (Phase 1 D-02). Adds a single touch-point for future upgrades.
- **Stub → real transition:** Phase 1's stub pattern (placeholder fn + trivial test) is the "before" state; Phase 2 replaces the placeholder body with real code but preserves the crate-level `#[test]` discipline.
- **CI asset grep:** Bash-in-workflow over `git ls-files`, not working tree (Phase 1 D-10). Wave-2 `File::open` rule follows the same approach — `git ls-files | xargs grep -nE 'std::fs::File::open\|fs::read' -- 'crates/wox-*/src/**/*.rs'` with allowlist for the VFS implementation file itself.

### Integration Points

- `neex-app::main()` at Phase 2 exit will: (1) construct a VFS from a hardcoded `./WoX/` in Wave 1 (or resolved path in Wave 2); (2) `vfs.open("xeen.cc")?` → `CcArchive::from_reader(...)?`; (3) no rendering yet — Phase 2 doesn't draw anything, it just proves the stack works end-to-end via a `cargo test` that asserts `entry()` round-trips known hashes.
- Phase 3 will consume `CcArchive::entry(name) -> Result<Option<Vec<u8>>>` for sprite and palette files. D-04 locks this signature so Phase 3 can plan against it immediately.
- `config.toml` schema in Wave 2: `[wox] path = "..."` top-level table (per REQUIREMENTS.md INST-02). No other keys in Phase 2; future phases extend the same file. Location: `$XDG_CONFIG_HOME/land-of-neex/config.toml` (use `directories` crate) with CWD `./config.toml` as secondary fallback — final path-picking defer to research phase.

</code_context>

<specifics>
## Specific Ideas

- **Wave 1's "end-to-end smoke test"** should be a `cargo test -p wox-archive` (or a tiny binary the dev runs manually) that opens `./WoX/xeen.cc` through the VFS, parses the archive, looks up one known entry by lowercase name, decrypts it, and asserts SHA-256 matches the golden manifest. This single test IS the Wave-1 completion signal — if it passes, Phase 3 can start planning. The test MUST exercise the case-insensitive path (the on-disk file is probably `XEEN.CC`; the test looks it up as `xeen.cc`).

- **Golden manifest seeded from `woxar` extraction:** The research phase cross-checks against `woxar`. Once cross-check passes, use `woxar` locally (one-shot, not committed) to extract 5 specific entries from dev's `XEEN.CC`, SHA-256 each, commit the hashes-only manifest. Gives us a third-party-validated ground truth without committing assets.

- **Synthetic CC fixture** for the unit-test layer: programmatically construct a 3-entry fake CC in test code, apply rolling-XOR-to-TOC and 0x35-to-payloads, then round-trip through `CcArchive::from_reader`. Validates the decrypt logic end-to-end without depending on dev's install.

- **INST-04's "raw `std::fs::File::open` is forbidden" CI grep rule (Wave 2)** needs an allowlist for the VFS implementation file itself — otherwise the grep forbids its own implementation. Simplest allowlist form: exclude `crates/wox-install/src/vfs.rs` (or whatever the VFS file is named) from the grep. Tests are also allowlisted.

- **`MUSIC/` subdir** is visible in `./WoX/` but Phase 2 does NOT touch it. Wave-1 VFS is root-only. The phase surfacing MUSIC/ (probably audio, which is post-v1.0 or a late-milestone phase) will extend the VFS scope at that time.

- **Case-sensitivity fixture for INST-04 success criterion #3:** The ROADMAP success criterion #3 says "developer can rename real `XEEN.CC` to `xeen.cc` on disk and the app still loads it through the VFS shim." Wave-1 test MUST exercise this — either by making the test point at a symlinked lowercase copy, or by documenting a manual-verification step. The VFS's lowercase-index-at-detection-time design makes this automatic.

</specifics>

<deferred>
## Deferred Ideas

Items that came up during discussion or analysis that belong in other phases:

- **`INTRO.CC` decoding** — different encryption rules per Pitfall 3; not on Phase 3's pixel-on-screen path; title-screen rendering is a post-v1.0 milestone beat. Revisit when/if a phase needs intro-screen bytes.
- **Save-game CC variants** — different encryption rules; save/load is explicitly out of v1 per PROJECT.md "Out of Scope".
- **`ArchiveSource` modding-seam resolver** (Pitfall 10) — deferred to v1.1+ with a `// TODO(v1.1): layer behind ArchiveSource trait ...` breadcrumb at the `neex-app` consumer site. Cost of retrofit is known (~1 trait + ~1 enum + migration of call sites); acceleration of v1.0 critical path is worth it.
- **Payload LRU cache** (Pitfall "Performance Traps" row "re-decoding same CC file on every asset lookup") — not needed at v1 single-map scope; lazy-decrypt-per-`entry()` call already avoids front-loading. Revisit if/when multi-map traversal shows decrypt cost on a profile.
- **Recursive VFS subpath resolution** (e.g., `"MUSIC/INTRO.VOC"`) — root-only serves Wave 1. Extend when a phase actually reads subdir content.
- **mmap-backed archive reading** — eager read-into-memory fits v1 file sizes (XEEN.CC ~15MB). mmap is premature optimization; revisit if/when full WoX (Clouds + Darkside + World combined, post-v1.0) shows startup cost.
- **`ArchiveKind` enum for INTRO.CC / save encryption variants** — flagged in D-10 as v1.1+ with a TODO breadcrumb. Parametrize when the second variant actually lands.
- **`GameVariant` enum threading through format crates** (Pitfall 4) — Phase 2 doesn't need it (CC archive format is identical across Clouds / Darkside / Swords). Phase 3 map decoder is where `GameVariant` enters the type system.

### Reviewed Todos (not folded)

None — no todos matched Phase 2 scope at cross-reference time (todo list is empty).

</deferred>

---

*Phase: 02-install-detection-cc-archive-decoding*
*Context gathered: 2026-04-18*
