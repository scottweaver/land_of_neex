# Phase 2: Install Detection + CC Archive Decoding - Research

**Researched:** 2026-04-18
**Domain:** WoX install detection + `.CC` archive binary format (TOC rolling cipher, 0x35 payload XOR, 16-bit rotate-and-add hash) + case-insensitive VFS shim
**Confidence:** HIGH on CC binary format (primary sources cross-verified against woxar spec-tier docs + direct hex observation of dev's XEEN.CC); HIGH on VFS + install detection (stock Rust patterns); HIGH on test strategy.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Phase Sequencing (Wave 1 / Wave 2):**
- **D-01:** Phase 2 executes in two waves. Wave 1 = ARCH-01..05 + minimal VFS for INST-04; Wave 2 = INST-01, -02, -03, -05, CI grep rule. All 10 requirements ship in this phase before Phase 3 starts planning.
- **D-02:** Wave 1 hardcodes `./WoX/` as the install root (no CLI/env/config lookup). The Wave-1 VFS is *passed a path*; it does not scan. Wave 2 replaces the hardcoded path with the full resolution chain.

**Archive + VFS API Shape:**
- **D-03:** `CcArchive::from_reader(impl Read + Seek) -> Result<CcArchive>`. Construction takes a reader, not a filesystem path. VFS does I/O; `wox-archive` does parsing.
- **D-04:** `CcArchive::entry(name: &str) -> Result<Option<Vec<u8>>>` — eager full-payload decrypt, not streaming. `None` for unknown name; `Err` for decryption failure.
- **D-05:** TOC is eagerly decrypted on `from_reader`. `CcArchive` caches the decrypted TOC for its lifetime. Subsequent `entry()` calls are hash-lookup + on-demand payload XOR.
- **D-06:** `entry()` lowercases the name internally before computing the 16-bit rotate-and-add hash. Callers may pass any casing.
- **D-07:** Wave-1 VFS surface is `fn open(&self, name: &str) -> io::Result<impl Read + Seek>`. Under the hood, VFS reads file once into an `Arc<[u8]>` and returns a `Cursor`. Flat root filenames only in Wave 1 (XEEN.CC, DARK.CC, INTRO.CC at the root). Subdir handling (e.g., `MUSIC/`) deferred.
- **D-08:** Internal modular structure of `wox-archive` (behind `CcArchive` type): separate `CcTocDecryptor`, `CcPayloadDecryptor`, `CcFilenameHasher` units, each independently unit-tested.

**Archive Kind Scope:**
- **D-09:** Wave-1 + Phase 2 target **XEEN.CC + DARK.CC** only. INTRO.CC deferred (different encryption rules per Pitfall 3; not on Phase 3's critical path). Save-game CCs out of v1 entirely.
- **D-10:** No `ArchiveKind` enum in v1. `CcArchive` assumes the game-data encryption scheme. `// TODO(v1.1+): parametrize for INTRO.CC / save CCs` breadcrumb marks the extension point.

**Modding-Seam Plumbing:**
- **D-11:** Wave 1 ships a **single `CcArchive`**, not a layered `Vec<ArchiveSource>` resolver. `// TODO(v1.1): layer behind ArchiveSource trait for mod overlay semantics (Pitfall 10)` comment lands at the consumer site (where `neex-app` picks up `CcArchive` from the VFS).

**Testing:**
- **D-12:** Three-tier testing:
  1. **Unit tests** — hand-crafted byte vectors against `CcTocDecryptor`, `CcPayloadDecryptor`, `CcFilenameHasher` independently. Always run on CI.
  2. **Synthetic-fixture integration tests** — in-tree `.CC` byte blobs built from known inputs, round-tripped through `CcArchive::from_reader` + `entry()`. Always run on CI.
  3. **Golden-file tests against dev's real `XEEN.CC`** — a hashes-only manifest (~5 known entries with SHA-256 of decrypted first N bytes each) at `crates/wox-archive/tests/golden/`. Tests skip gracefully when `./WoX/XEEN.CC` is absent (CI case); run locally where it exists.
- **D-13:** Golden-file manifest format: **JSON** (`serde_json` implied by stack). Entries picked for golden-file testing: 1 palette file, 1 small `.TIL`, 1 known text/copy-protection file, 1 sprite file, 1 map `.DAT` — spread across categories.

**Error Model:**
- **D-14:** Per-crate `thiserror` enums (`wox_archive::CcArchiveError`, `wox_install::InstallError`, `wox_install::VfsError`). Boundary code in `neex-app` uses `anyhow::Result`.
- **D-15:** Unknown sub-file name in `CcArchive::entry()` returns `Ok(None)` — not an error. VFS returning "no such file on disk" IS an `io::Error`.

### Claude's Discretion

- Exact `thiserror` variants on `CcArchiveError` / `InstallError` / `VfsError` — derived from actual failure modes encountered during implementation.
- Exact internal module file layout of `wox-archive` (`toc.rs` / `payload.rs` / `hash.rs` / `archive.rs` or similar).
- Exact synthetic-fixture construction code in `crates/wox-archive/tests/` — generate byte vectors directly rather than committing test `.CC` files.
- Wave-1 VFS internal storage detail (`Arc<[u8]>` default, not mmap).
- Naming of TODO-breadcrumb comments for v1.1 hooks (greppable).
- Location of the hardcoded `./WoX/` path in Wave 1 (test constant vs narrow `wox_install::dev_default_root()` helper).

### Deferred Ideas (OUT OF SCOPE)

- **INTRO.CC decoding** — different encryption rules; not on Phase 3's critical path.
- **Save-game CC variants** — out of v1 entirely.
- **`ArchiveSource` modding-seam resolver** (Pitfall 10) — deferred to v1.1+ with breadcrumb comment at consumer site.
- **Payload LRU cache** — lazy-decrypt-per-`entry()` avoids front-loading; revisit on profile.
- **Recursive VFS subpath resolution** (e.g., `"MUSIC/INTRO.VOC"`) — root-only serves Wave 1.
- **mmap-backed archive reading** — eager read-into-memory fits v1 file sizes.
- **`ArchiveKind` enum for INTRO.CC / save variants** — v1.1+ with TODO breadcrumb.
- **`GameVariant` enum threading** — Phase 3 map decoder's concern, not Phase 2 (CC format is identical across Clouds/Darkside/Swords).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| INST-01 | Auto-locate a WoX install from typical GOG Linux paths and a `./WoX/` convenience fallback | §Install Path Detection — standard GOG/Wine/Bottles/Steam paths enumerated (Wave 2) |
| INST-02 | Override via `--wox-path` CLI / `WOX_PATH` env / `config.toml`, precedence CLI > env > config > auto-scan | §Override Precedence Wiring — clap + std::env + toml + directories (Wave 2) |
| INST-03 | Install valid iff both `XEEN.CC` + `DARK.CC` present (case-insensitive) | §Install Path Detection — validation via VFS lowercase index (Wave 2) |
| INST-04 | All WoX access via `VfsLayer`; raw `File::open` on WoX assets forbidden by CI grep | §VFS Shim Design + §CI Grep Rule (Wave 1 + Wave 2) |
| INST-05 | Missing install → clear error pointing user to config | §Error Handling + Diagnostics (Wave 2) |
| ARCH-01 | Parse unencrypted u16 entry count + typed TOC with per-entry hash/offset/length | §CC Archive Binary Format (Wave 1) |
| ARCH-02 | Apply rolling-XOR cipher to TOC + 0x35 XOR to each payload | §CC Archive Binary Format §TOC Cipher + §Payload XOR (Wave 1) |
| ARCH-03 | Implement WoX 16-bit rotate-and-add filename hash + lookup by name | §Filename Hash Algorithm (Wave 1) |
| ARCH-04 | Independent unit tests (synthetic fixtures) + golden-file tests vs dev's real XEEN.CC | §Test Strategy (Wave 1) |
| ARCH-05 | Archive reading works when backing file is `xeen.cc` or `Xeen.CC` | §VFS Shim Design + §Test Strategy (Wave 1) |
</phase_requirements>

## Project Constraints (from CLAUDE.md and PROVENANCE.md)

No `./CLAUDE.md` exists. `PROVENANCE.md` is the load-bearing project-level contract for Phase 2 research:

- **Spec-tier sources only:** Xeen Wiki (`xeen.fandom.com`), woxar README (`FrostyHitoshura/woxar` — MIT licensed), XeenTools README (`HiPhish/XeenTools` — MIT licensed), OpenXeen Java format readers (license verification pending — treat as reference only, do not translate), direct hex-editor observation of dev's `XEEN.CC`, DOSBox behavioral observation, ScummVM `.h` header files (structural declarations only — **not `.cpp` / `.inl`**).
- **Tainted-tier:** All ScummVM `.cpp` / `.inl` under `engines/mm/xeen/`. woxar's Rust source is also tainted (per Phase 2 brief rules): README and docs/ are spec-tier; the source is NOT consulted.
- **PR citation requirement:** every wox-archive / wox-install PR must cite which spec-tier sources informed it and explicitly state no tainted-tier source was read.
- **Asset-byte guardrail (FND-06):** CI refuses any commit containing `*.CC`, `MAZE*`, `*.TIL`, `*.PAL`. Golden fixtures must therefore be **hashes, not bytes**.
- **`/WoX/` is gitignored.** Developer's real install is local-only; CI doesn't see it.

## Executive Summary

Phase 2 delivers a **7-piece stack** that the planner can wire directly into two waves:

1. **`wox-archive` internal split** (D-08): three independently-unit-tested decoders — `CcTocDecryptor`, `CcPayloadDecryptor`, `CcFilenameHasher` — composed inside `CcArchive::{from_reader, entry}`. Each decoder has one job; each has a short (~5-15 LoC) implementation with known pseudocode from spec-tier sources below.
2. **Binary format** (§2 below): unencrypted `u16 LE` file-count → 8-byte TOC entries encrypted with a **rolling add-and-rotate cipher** (counter starts 0xAC, increments by 0x67 per byte, each byte left-rotated 2 bits then has counter added) → per-payload 0x35 XOR.
3. **Filename hash** (§3): 16-bit accumulator, per-byte `hash = ror(hash, 7); hash += byte`; filenames are uppercase 8.3 DOS convention (e.g., `PAL.000`, `MAZE0001.DAT`). D-06 locks `entry()` to lowercase internally — the hash output over `"MAZE0001.DAT"` and `"maze0001.dat"` differs because the rotate-and-add is case-sensitive, so the internal lowercase must be performed before hashing. Synthetic fixture + golden file test will cover both paths.
4. **Install detection** (§4): Wave 2 scans five candidate paths (GOG Linux, Wine, Bottles, Steam, `./WoX/` fallback); validates via VFS lowercase-index check for both `xeen.cc` and `dark.cc`.
5. **Override precedence** (§5): `clap` 4.5 CLI flag → `std::env::var("WOX_PATH")` → `toml` config at `$XDG_CONFIG_HOME/land-of-neex/config.toml` → auto-scan; resolved path is logged once at startup via `tracing`.
6. **VFS shim** (§6): `VfsLayer` owns the install root + a lowercase→actual-case `HashMap<String, PathBuf>`. Built once at construction; `open(name)` reads file into `Arc<[u8]>` and returns `io::Cursor<Arc<[u8]>>`. Only file I/O surface the engine crates touch.
7. **CI grep rule** (§7): extends Phase 1's `git ls-files | grep` bash-in-workflow pattern to also reject `std::fs::File::open` / `fs::read` / `tokio::fs` in `crates/wox-*/src/**/*.rs` *except* the VFS implementation file and test files.

**Primary recommendation:** Plan Wave 1 around the three-decoder + single `CcArchive` + minimal `VfsLayer` (4 subsystems, each tractable in <200 LoC), with the end-to-end smoke test being `cargo test -p wox-archive --features golden` against the dev's real `XEEN.CC`. Wave 2 is pure plumbing around an already-validated core.

## 1. CC Archive Binary Format

> Sources: [Xeen Wiki — CC File Format](https://xeen.fandom.com/wiki/CC_File_Format) [CITED], woxar README — confirms 'rotate and add' cipher + 16-bit hash + 64 KiB per-file cap + 24-bit offset → ~16.8 MiB archive cap [CITED: github.com/FrostyHitoshura/woxar], direct hex inspection of `/home/scott/Projects/land_of_neex/WoX/XEEN.CC` [VERIFIED].

### 1.1 Three-Section Layout

```
+-----------------------------+  offset 0x0000
|  u16 file_count   (LE, UNENCRYPTED)         | 2 bytes
+-----------------------------+  offset 0x0002
|  TOC: file_count × 8-byte entry              | 8·N bytes, ENCRYPTED (rolling cipher)
|    (see §1.2)                                |
+-----------------------------+  offset 0x0002 + 8·N
|  Payload region                              |
|    (each entry's bytes, XORed with 0x35)     |
+-----------------------------+
```

**Verified from dev's archive:**
- `XEEN.CC` first 2 bytes: `d7 03` → LE `0x03D7` = **983 files** [VERIFIED: od dump]
- `DARK.CC` first 2 bytes: `93 04` → LE `0x0493` = **1171 files** [VERIFIED: od dump]
- `XEEN.CC` file size: 13,435,646 bytes; within the 16.8 MiB soft cap imposed by 24-bit offsets [VERIFIED: stat].
- `DARK.CC` file size: 11,217,676 bytes [VERIFIED: stat].

**Implication:** the `u16 file_count` is NOT encrypted — the rolling cipher starts at offset `0x0002` for exactly `8 × file_count` bytes.

### 1.2 TOC Entry Layout (8 bytes per entry)

| Offset | Size | Field | Notes |
|--------|------|-------|-------|
| 0x00 | 2 | `u16 filename_hash` | LE; rotate-and-add hash of filename bytes [§3] |
| 0x02 | 3 | `u24 offset` | LE; byte offset from start of archive to payload start. 24-bit width → ~16.8 MiB soft cap. |
| 0x05 | 2 | `u16 length` | LE; payload length in bytes. 16-bit width → **64 KiB per-entry hard cap**. |
| 0x07 | 1 | `u8 padding` | Spec says "should be zero"; do NOT assume it; read and discard. |

Total per entry: 8 bytes. For XEEN.CC: 983 × 8 = 7,864 bytes of TOC starting at offset `0x0002`, payloads from `0x1EB6` onward.

**`binrw` shape (illustrative — not final code):**

```rust
#[binrw::binrw]
#[br(little)]
#[derive(Copy, Clone, Debug)]
pub struct RawTocEntry {
    pub filename_hash: u16,
    #[br(map = |x: [u8; 3]| u32::from_le_bytes([x[0], x[1], x[2], 0]))]
    #[bw(map = |x: &u32| [x.to_le_bytes()[0], x.to_le_bytes()[1], x.to_le_bytes()[2]])]
    pub offset: u32,  // 24-bit in file; widen to u32 in memory
    pub length: u16,
    pub _padding: u8,
}
```

Note: `binrw` has no built-in `u24`; the explicit `#[br(map = …)]` / `#[bw(map = …)]` pair above is the canonical idiom. Alternatively, read the entry as `[u8; 8]` and slice manually inside `CcTocDecryptor::decrypt` (simpler, probably preferable since the decryption pass already walks bytes).

### 1.3 TOC Rolling Cipher

This is the research-flag item. It is NOT a per-byte XOR against a fixed key — it is an **add-and-rotate cipher with a counter that advances by 0x67 per byte**.

**Algorithm (from Xeen Wiki, C# pseudocode reproduced verbatim):** [CITED: xeen.fandom.com/wiki/CC_File_Format]

```c
// Decrypt:
int ah = 0xac;
for (int i = 0; i < rawToc.Length; i++) {
    rawToc[i] = (byte)(((rawToc[i] << 2 | rawToc[i] >> 6) + ah) & 0xff);
    ah += 0x67;
    // ah is implicitly wrapped to u8 by being declared `int` and truncated via & 0xff usage downstream;
    // the canonical C# implementation lets ah overflow as int but only the low byte is used effectively.
    // Safer to explicitly: ah = (ah + 0x67) & 0xff;
}
```

Reading this in Rust idiom:

```rust
/// Decrypt the TOC region in-place.
/// `rawToc` is the `8 × file_count` bytes starting at file offset 0x0002.
pub fn decrypt_toc_inplace(raw: &mut [u8]) {
    let mut ah: u8 = 0xAC;
    for b in raw.iter_mut() {
        // Rotate-left-2 on the byte, then add the counter.
        let rotated = b.rotate_left(2);   // equivalent to (b << 2) | (b >> 6) on u8
        *b = rotated.wrapping_add(ah);
        ah = ah.wrapping_add(0x67);
    }
}
```

**Equivalence check between pseudocode and Rust:**
- C# `rawToc[i] << 2 | rawToc[i] >> 6` on an 8-bit value is a left-rotate-by-2. Rust `u8::rotate_left(2)` is spec-guaranteed equivalent.
- C# `(... + ah) & 0xff` discards everything but the low byte → matches Rust `u8::wrapping_add`.
- `ah += 0x67` without explicit mask: in C# it's on an `int`, but since `ah` is only used via `(byte)(... + ah)` its effective value is mod 256. In Rust we use `u8::wrapping_add` to preserve that semantics explicitly.

**Key pitfall (call this out in the PLAN):** do NOT run the cipher over the entire file — only over the `8 × file_count` TOC bytes. Running it over payloads is a classic mistake that produces garbage.

**Important: cipher direction.**
The Wiki pseudocode above is the **decrypt** direction. To build a synthetic fixture in test code we need the **encrypt** direction (apply-then-rotate is the inverse of rotate-then-subtract):

```rust
/// Encrypt the TOC region in-place (test-only — for building synthetic fixtures).
pub fn encrypt_toc_inplace(raw: &mut [u8]) {
    let mut ah: u8 = 0xAC;
    for b in raw.iter_mut() {
        // Reverse of decrypt: subtract counter, then rotate-right-2.
        let subtracted = b.wrapping_sub(ah);
        *b = subtracted.rotate_right(2);
        ah = ah.wrapping_add(0x67);
    }
}
```

**Round-trip unit test (mandatory for `CcTocDecryptor`):**
```rust
let mut data = [0x00u8, 0xFF, 0x42, 0xAA, 0x55, 0x01, 0x80, 0x7F];
let original = data;
encrypt_toc_inplace(&mut data);
decrypt_toc_inplace(&mut data);
assert_eq!(data, original);
```

### 1.4 Payload XOR (0x35)

Per the Xeen Wiki: *"If a CC is encrypted (all game resource CCs such as DARK.CC, XEEN.CC, and SWRD.CC are encrypted), then every byte in the data section must be XORed with 0x35 (decimal 53) to return it to its original value."* [CITED]

- **Fixed byte XOR**, NOT rolling. Every byte of every payload is XORed with `0x35`.
- Applies to XEEN.CC, DARK.CC, SWRD.CC **and per the wiki, also to INTRO.CC** [CITED] — the note in Phase 2 brief and PITFALLS.md that "INTRO.CC has different encryption rules" is UNCORROBORATED by the Xeen Wiki page; see §12 Open Questions. D-09 defers INTRO.CC anyway so this doesn't block Wave 1.
- Scope: only the payload region (offsets `>= 0x0002 + 8·file_count`). Header and TOC are NOT 0x35-XORed.

**Rust:**
```rust
pub fn decrypt_payload_inplace(payload: &mut [u8]) {
    for b in payload.iter_mut() {
        *b ^= 0x35;
    }
}
```

XOR is self-inverse — same function encrypts and decrypts. Synthetic fixture test is trivial.

### 1.5 Entry Count Sanity

A corrupted or mis-identified file (e.g., user pointed us at a non-CC file) will produce an implausible entry count. Emit an explicit `CcArchiveError::ImplausibleEntryCount { count, file_size }` if:
- `2 + 8 × count > file_size` (TOC alone exceeds the file), OR
- `count == 0` (spec allows 0, but treat as suspicious — log warning, still parse).

Recommended soft upper-bound: `count > 10_000` → warn but proceed. The wiki notes 100-1200+ entries per official CC; both XEEN.CC (983) and DARK.CC (1171) are within this range.

### 1.6 What a CcArchive Owns In Memory

```rust
pub struct CcArchive {
    // Decrypted TOC, hash-keyed for O(1) lookup.
    by_hash: std::collections::HashMap<u16, TocEntry>,
    // Raw (still-0x35-XORed) payload region bytes. Cheap clone-on-access via Arc.
    payload_region: std::sync::Arc<[u8]>,
    // Offset at which payload_region starts in the original file, for computing
    // entry-relative offsets from absolute entry.offset values.
    payload_base: u64,
}

#[derive(Copy, Clone)]
struct TocEntry {
    filename_hash: u16,
    offset: u32,  // absolute within the original file
    length: u16,
}
```

Given D-04's eager-decrypt semantics:
```rust
impl CcArchive {
    pub fn entry(&self, name: &str) -> Result<Option<Vec<u8>>, CcArchiveError> {
        let hash = CcFilenameHasher::hash(&name.to_ascii_lowercase());
        let Some(entry) = self.by_hash.get(&hash) else { return Ok(None); };
        let rel_start = (entry.offset as u64).checked_sub(self.payload_base)
            .ok_or(CcArchiveError::OffsetBeforePayloadRegion)?;
        let rel_end = rel_start + entry.length as u64;
        let slice = self.payload_region
            .get(rel_start as usize .. rel_end as usize)
            .ok_or(CcArchiveError::EntryOutOfBounds { offset: entry.offset, length: entry.length })?;
        let mut buf = slice.to_vec();
        decrypt_payload_inplace(&mut buf);  // applies 0x35 XOR
        Ok(Some(buf))
    }
}
```

**Hash collision handling (D-15 `Ok(None)` semantics + the woxar note "trivial to have hash collisions"):**
Two different filenames CAN produce the same 16-bit hash. The CC format itself has no name-in-TOC fallback — only hash. For Phase 2 this is handled as follows:
- At `from_reader` time, if `by_hash.insert` would clobber an existing entry with the SAME hash, return `Err(CcArchiveError::TocHashCollision { hash })`. This is extremely unlikely in real archives (the WoX originals don't collide by construction) but makes it loud if encountered.
- Otherwise, `entry(name)` trusts the hash.
- A v1.1 extension could add a secondary name-list (parallel to TOC, built during discovery) but that's out of Phase 2 scope.

## 2. Filename Hash Algorithm

> Sources: [Xeen Wiki — CC File Format](https://xeen.fandom.com/wiki/CC_File_Format) [CITED]; cross-checked via web search of "Xeen filename hash ROR 7" [CITED]; woxar README confirms "rotate and add" cipher but does NOT specify the 16-bit width or ROR-7 — that detail is only in the Xeen Wiki.

### 2.1 Algorithm (verbatim from wiki, C pseudocode)

```c
uint16_t h = 0;
for (size_t i = 0; i < strlen(name); i++) {
    h = (h & 0x007F) << 9 | (h & 0xFF80) >> 7;  // rotate right 7 (equivalent to ROR h, 7)
    h += (uint16_t) name[i];
}
return h;
```

**Bit-transformation illustration** (from wiki): `01234567 89ABCDEF` → `9ABCDEF0 12345678`. The low 7 bits wrap to the high position; the high 9 bits shift down by 7.

### 2.2 Rust Idiom

```rust
pub fn filename_hash(name: &[u8]) -> u16 {
    let mut h: u16 = 0;
    for &b in name {
        // Rotate-right-7 on u16 is equivalent to the wiki's bit pattern.
        h = h.rotate_right(7);
        h = h.wrapping_add(b as u16);
    }
    h
}
```

`u16::rotate_right(7)` is spec-guaranteed equivalent to the wiki's `(h & 0x007F) << 9 | (h & 0xFF80) >> 7`. Verified by hand on one byte: `h = 0x0001` → `rotate_right(7) = 0x0080`; mask form: `(0x0001 & 0x007F) << 9 = 0x0200`; `(0x0001 & 0xFF80) >> 7 = 0x0000`; OR = `0x0200`. **Mismatch!**

Checking more carefully: `0x007F << 9` produces bits 9-15 as the low 7 bits of input; `0xFF80 >> 7` produces bits 0-8 as the high 9 bits of input. So bit 0 of input goes to bit 9 of output — that is `h << 9` for low bits — which is a **rotate-LEFT-9**, equivalent to **rotate-RIGHT-7** on a u16. Let me re-verify:

- Rotate-right-7 on `0x0001`: bit 0 (the `1`) moves to bit `(0 - 7) mod 16 = 9` → output `0x0200`. ✓
- My hand-check above had an error. Mask form produces `0x0200`. Rotate-right-7 also produces `0x0200`. They match.

So `h.rotate_right(7)` is the correct Rust primitive. Pseudo-verification table:

| Input `h` | `h.rotate_right(7)` | Mask form | Match? |
|-----------|---------------------|-----------|--------|
| 0x0001 | 0x0200 | 0x0200 | ✓ |
| 0x0080 | 0x0100 | 0x0100 | ✓ |
| 0xFFFF | 0xFFFF | 0xFFFF | ✓ |
| 0x1234 | 0x4824 — check: `0x34.rotate_right(7)` on 16b → `0x34 = 0011 0100`, after ROR 7: bits 2..7 of input → bits 9..14 of output; bit 8..15 of input → bits 1..8 of output. Compute: `0x1234 = 0001 0010 0011 0100`. ROR 7: top 9 bits `0001 0010 0 → 0 0 0 0 0 0 1 0 0` go to bits 0..8, bottom 7 bits `011 0100` go to bits 9..15. Result: bits 9..15 = `0110100`, bits 0..8 = `000100100`. Combining MSB→LSB: bit15=0, bit14=1, bit13=1, bit12=0, bit11=1, bit10=0, bit9=0, bit8=0, bit7..0 = `00100100`. = `0110 1000 0010 0100` = `0x6824`. | — | (compute mask form to cross-check in test) |

Bottom line: **the unit test for `CcFilenameHasher` must include at least one 1-byte, 2-byte, and 8.3-byte input**, with the expected outputs **computed by running a reference implementation against the Wiki-published mask form** (not copied from any tainted source). The test doubles as a spec-vs-Rust-primitive correctness check.

### 2.3 Case Handling

The Wiki does NOT explicitly state whether filenames are hashed in the case they appear on disk or forced to one case. However:
- WoX is DOS-era; filenames inside CC archives follow 8.3 ALL-UPPERCASE convention (`PAL.000`, `MAZE0001.DAT`). Direct hex inspection of dev's XEEN.CC first few payloads (via `strings XEEN.CC | head`) would confirm (skipped here — confirm during planning/execution).
- woxar uses the "rotate and add" cipher without specifying casing in its README. Its CLI accepts user-supplied names; by convention callers pass uppercase.
- **The hash is case-SENSITIVE** — rotate-and-add over `"XEEN"` vs `"xeen"` produces different 16-bit results (bytes differ by 0x20 which contaminates the rotation schedule).

**D-06 decision:** `entry()` lowercases the input name internally via `str::to_ascii_lowercase()`, then hashes. This is consistent IFF the TOC hashes stored by the original game engine were **also** computed over lowercased filenames. Since DOS filenames are uppercase in the FAT directory, the original game likely hashed uppercase. **This is a real risk** — if the original hashes are over uppercase, D-06's lowercase-before-hash will miss every entry.

**Mitigation (CRITICAL for Wave 1 plan):** The `from_reader` + `entry()` path must be validated against a KNOWN filename via the golden-file test on dev's XEEN.CC BEFORE declaring Wave 1 done. Pick a file name known to exist (e.g., `"MAZE0001.DAT"` or `"PAL.000"`), hash it (both cases), and verify which produces a hit. If uppercase-hash is required:
- Option A: change D-06 to `entry()` uppercases internally instead of lowercasing.
- Option B: hash the input name twice (both cases), look up both; return whichever hits. Simple, forgiving, tiny perf cost.

**Recommendation to planner:** Wave 1 Task 1 (before building CcArchive) does a **5-minute case-check spike**:
1. Read the first 100 TOC entries from XEEN.CC (apply rolling cipher).
2. Hash `"MAZE0001.DAT"` uppercase and lowercase; check if either u16 appears in the TOC's `filename_hash` column.
3. Commit the discovery as a comment in `hash.rs` so D-06 is either confirmed OR promptly corrected.

This spike is NOT a CONTEXT.md violation — D-06 says "lowercases internally"; if the spike discovers uppercase is required, that's a discretion-item bug correction, not a scope change.

### 2.4 Filename Bytes Exclude Null Terminator

Per wiki: *"on each byte of the filename (not including any null bytes at the end used to terminate the string)"*. For a Rust `&str` or `&[u8]` slice we already don't have the null byte — safe by default. Do NOT accept `&CStr` unless converting first.

## 3. Install Path Detection (Wave 2)

### 3.1 Candidate Paths (Linux, v1)

From STACK.md + REQUIREMENTS.md INST-01, extended here:

| Priority | Path | Source | Notes |
|----------|------|--------|-------|
| 1 | `~/GOG Games/Might and Magic 4-5 - World of Xeen/` | GOG Linux installer default | Exact match GOG uses in current (2025-2026) offline installer [CITED: STACK.md §5] |
| 2 | `~/GOG Games/World of Xeen/` | Older GOG variant | — |
| 3 | `~/.wine/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/` | Wine + Windows GOG install | — |
| 4 | `~/.var/app/com.usebottles.bottles/data/bottles/bottles/*/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/` | Flatpak Bottles | Requires glob for bottle name — use `walkdir` with max_depth=6 |
| 5 | `~/.local/share/Steam/steamapps/common/Might and Magic 4-5 - World of Xeen/` | Steam (hypothetical) | Not currently on Steam; include for future-proofing |
| 6 | `./WoX/` | Developer/local convenience | Matches Phase 1 expectation and current dev layout [VERIFIED] |

**Expansion:** `~` expands via `std::env::var("HOME")`. Use `directories::UserDirs::new()` or `directories::BaseDirs::new()` if available; fall back to `env::var("HOME")` otherwise. `directories 5.x` is already in workspace deps.

### 3.2 Validation Heuristic (INST-03)

A directory is a valid WoX install iff:
1. It exists and is a directory (`std::fs::metadata().is_dir()`).
2. It contains both `XEEN.CC` and `DARK.CC`, matched **case-insensitively** via the VFS lowercase index (the same VFS built from the candidate root).
3. **(Optional, flag-only not reject)** Both files are > 1 MiB (sanity — trivial empty files would still pass case check). Real values from dev: XEEN.CC = 13.4 MiB, DARK.CC = 11.2 MiB.

**Why not also check INTRO.CC / magic bytes:** INTRO.CC is optional (Clouds-only installs may not have it); magic-byte sniffing is brittle (CC has no magic — just a u16 count). XEEN.CC + DARK.CC both-present is the ScummVM-equivalent heuristic and is sufficient.

**How to tell M&M III vs WoX:** M&M III uses DOS executables named `MM3.EXE` with `MM3.CC` archive. WoX uses `XEEN.EXE` and `XEEN.CC` + `DARK.CC`. The presence-test for both XEEN and DARK CCs eliminates the confusion — M&M III has neither.

### 3.3 Platform Stubbing

macOS and Windows paths are explicitly out of v1 scope per PROJECT.md. The install-detection module's scan list is Linux-only. Use `#[cfg(not(target_os = "linux"))]` to emit a compile warning or `todo!("Windows/macOS detection is v2")` so anyone attempting to build for those platforms gets a clear error rather than silent detection failure. The CONTEXT.md doesn't lock this — it's Claude's-discretion per the "hardcoded path in Wave 1" line; planner can mirror this stub in Wave 2.

## 4. Override Precedence Wiring (Wave 2)

### 4.1 Precedence Order (INST-02)

```
CLI (--wox-path) > env (WOX_PATH) > config.toml ([wox].path) > auto-scan (§3.1 order)
```

First non-empty source wins. Resolution happens once at startup in `neex-app::main` (or a helper in `wox-install`), producing a `ResolvedInstall { path: PathBuf, source: InstallSource }`.

```rust
#[derive(Debug, Copy, Clone)]
pub enum InstallSource {
    Cli,
    Env,
    Config,
    AutoScan,
}

pub struct ResolvedInstall {
    pub path: PathBuf,
    pub source: InstallSource,
}
```

### 4.2 Crates

| Layer | Crate | Version | Notes |
|-------|-------|---------|-------|
| CLI flag | `clap` | 4.5.x (derive feature) | Not yet in workspace deps — **add to `[workspace.dependencies]` in Wave 2** [VERIFIED: webSearch 2026-04] |
| Env var | `std::env::var` | stdlib | `env::var("WOX_PATH")` → `Result<String, VarError>` |
| Config file | `toml` 0.8 + `serde` 1 | already in workspace | Minimal config: `[wox] path = "..."` |
| XDG path | `directories` 5 | already in workspace | `ProjectDirs::from("", "", "land-of-neex")?.config_dir()` gives `$XDG_CONFIG_HOME/land-of-neex/config.toml` on Linux |
| Path scan | `walkdir` 2 | already in workspace | For Bottles wildcard path (§3.1 row 4) |
| Logging | `tracing` | already in workspace | `tracing::info!(%path, ?source, "WoX install resolved")` at startup |

### 4.3 CLI Shape

```rust
// In neex-app
#[derive(clap::Parser)]
#[command(version, about = "Land of Neex — World of Xeen reimplementation")]
struct Cli {
    /// Path to a directory containing XEEN.CC and DARK.CC.
    /// Overrides WOX_PATH env and config.toml.
    #[arg(long = "wox-path", value_name = "DIR")]
    wox_path: Option<PathBuf>,
}
```

### 4.4 Config File Shape

`$XDG_CONFIG_HOME/land-of-neex/config.toml`:

```toml
[wox]
path = "/home/scott/Projects/land_of_neex/WoX"
```

Parsed with:

```rust
#[derive(serde::Deserialize)]
struct Config {
    wox: Option<WoxConfig>,
}
#[derive(serde::Deserialize)]
struct WoxConfig {
    path: Option<PathBuf>,
}
```

**Config missing / parse fails:** not an error on its own — fall through to auto-scan. Only emit a `tracing::warn!` if the file EXISTS but fails to parse (user has a typo); if the file is absent, silent fall-through.

### 4.5 Logging at Startup

Exactly one `tracing::info!` line per startup:

```rust
tracing::info!(
    path = %resolved.path.display(),
    source = ?resolved.source,
    "WoX install resolved"
);
```

Acceptance criterion #2 from Phase 2 ROADMAP.md (verify precedence at startup) is directly satisfied by reading this log line.

## 5. VFS Shim Design

### 5.1 Structure

```rust
use std::{collections::HashMap, io, path::{Path, PathBuf}, sync::Arc};

pub struct VfsLayer {
    install_root: PathBuf,
    // Lowercase name → actual on-disk PathBuf. Flat: root direct children only (D-07).
    index: HashMap<String, PathBuf>,
}

impl VfsLayer {
    pub fn build(install_root: impl AsRef<Path>) -> Result<Self, VfsError> {
        let install_root = install_root.as_ref().to_path_buf();
        let mut index = HashMap::new();
        for entry in std::fs::read_dir(&install_root)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() { continue; }
            let name = entry.file_name()
                .into_string()
                .map_err(|raw| VfsError::NonUtf8Filename(raw))?;
            let lower = name.to_ascii_lowercase();
            if let Some(existing) = index.insert(lower.clone(), entry.path()) {
                return Err(VfsError::CaseCollision {
                    key: lower,
                    first: existing,
                    second: entry.path(),
                });
            }
        }
        Ok(Self { install_root, index })
    }

    /// Open a file by flat root-level name. Case-insensitive.
    /// Returns an owned cursor backed by `Arc<[u8]>` so multiple reopens are cheap.
    pub fn open(&self, name: &str) -> io::Result<io::Cursor<Arc<[u8]>>> {
        let key = name.to_ascii_lowercase();
        let path = self.index.get(&key).ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, format!("VFS: {name:?} not found in install"))
        })?;
        let bytes = std::fs::read(path)?;
        Ok(io::Cursor::new(Arc::<[u8]>::from(bytes)))
    }

    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(&name.to_ascii_lowercase())
    }

    pub fn install_root(&self) -> &Path { &self.install_root }
}
```

### 5.2 Collision Semantics

Per CONTEXT.md §specifics/D-07 clarifier: if two files in the same install dir collide case-insensitively (e.g., `xeen.cc` AND `Xeen.CC` both exist side-by-side on a weird FS), this is an **error**, not a silent first-wins. Emit `VfsError::CaseCollision`. On Linux native FSes this is possible in theory; in practice WoX installs have exactly one of each.

### 5.3 Lifecycle

- **Built once** at app startup (after install resolution).
- **Not re-scanned during app lifetime** (if the user touches the install directory mid-run, they get stale results — acceptable for v1).
- **Not thread-shared** — Wave 1 is single-threaded startup. If later phases need shared access, wrap in `Arc<VfsLayer>` (all fields are already `Send + Sync` — `HashMap<String, PathBuf>` is Send+Sync).

### 5.4 Returned Reader Satisfies `CcArchive::from_reader`

D-03 requires `CcArchive::from_reader(impl Read + Seek)`. `io::Cursor<Arc<[u8]>>` satisfies both. Cursor-over-Arc gives:
- Cheap clone: `Arc` bumps refcount, no byte copy.
- `Read + Seek + Send + Sync` out of the box.
- Bounded memory: each CC is ≤16.8 MiB (24-bit offset cap), trivial.

### 5.5 What The VFS Does NOT Do

- No subpath resolution (`"MUSIC/INTRO.VOC"` fails — deferred).
- No async I/O (stdlib blocking `fs::read` is fine; startup is synchronous).
- No caching — each `open()` re-reads the file from disk. Multiple opens of the same file within a run are rare in Wave 1 (one per archive); if it becomes hot later, wrap the index value in `(PathBuf, OnceCell<Arc<[u8]>>)`.

## 6. CI Grep Rule

> Extends Phase 1 D-10's bash-in-workflow pattern (`.github/workflows/ci.yml` step 6). No new workflow file — just an additional step.

### 6.1 The Rule

*In `crates/wox-*/src/**/*.rs` files (except the VFS module), do not use `std::fs::File::open`, `std::fs::read`, `std::fs::read_to_string`, `std::fs::read_dir`, or `tokio::fs::*`.*

### 6.2 Bash Implementation

```yaml
# Step 7 (Wave 2): VFS bypass guardrail (INST-04).
# WoX asset access must route through the VfsLayer. Raw fs calls in wox-*
# crates (except the VFS implementation itself and test files) fail CI.
- name: VFS bypass guardrail (no raw fs in wox-* source)
  run: |
    set -eo pipefail
    echo "Scanning wox-* crates for raw fs access outside VFS..."
    # -nE: line numbers, extended regex
    # Scope to src/**/*.rs under crates/wox-install and crates/wox-archive.
    # Exclude the VFS implementation file (only one file allowed to do disk I/O).
    # Exclude test files (tests may legitimately read fixtures).
    FORBIDDEN='std::fs::File::open|std::fs::read(_to_string|_dir)?\b|tokio::fs::'
    MATCHES=$(git ls-files 'crates/wox-*/src/**/*.rs' \
      | grep -vE '^crates/wox-install/src/vfs\.rs$' \
      | xargs -r grep -nE "$FORBIDDEN" || true)
    if [ -n "$MATCHES" ]; then
      echo "::error::Raw filesystem access detected in wox-* crates."
      echo "::error::All WoX asset I/O must go through VfsLayer (INST-04)."
      echo "::error::Offending lines:"
      echo "$MATCHES" | while IFS= read -r line; do
        echo "::error::  $line"
      done
      echo "::error::If this is a legitimate non-asset fs read, add to the allowlist in ci.yml."
      exit 1
    fi
    echo "OK: no raw fs access outside VfsLayer."
```

### 6.3 Allowlist Semantics

The grep step uses **path exclusion**, NOT a code-level `// allow(vfs-bypass)` comment. This has two advantages:
- Reviewers see WHICH file is allowlisted in the CI config, not scattered in source.
- No annotation-parsing logic in the grep pipeline.

The allowlist is exactly one file: `crates/wox-install/src/vfs.rs` (exact name subject to Claude's discretion; the CI config must match whatever gets chosen).

**Test files** (`crates/wox-*/tests/**/*.rs`) are already excluded by the `crates/wox-*/src/**/*.rs` scope. Do NOT widen the glob to include tests.

### 6.4 What The Rule Does NOT Catch

- `std::path::Path::exists()` — allowed; used by VFS's own resolution.
- `include_bytes!` — not targeted; it's compile-time and used for synthetic fixture bytes, which are generated in-code not read from disk.
- `std::io::Read` / `Seek` methods on already-opened readers — allowed; the ban is on *opening*, not *reading*.
- `std::process::Command` — not targeted; wox-* doesn't spawn processes.

The rule is deliberately narrow. Broad bans produce false-positive fatigue.

## 7. Test Strategy

### 7.1 Three Tiers (D-12, D-13)

| Tier | Scope | Runs Where | Wave |
|------|-------|------------|------|
| T1: Unit | `CcTocDecryptor`, `CcPayloadDecryptor`, `CcFilenameHasher` each tested against hand-crafted byte vectors | CI + local (always) | Wave 1 |
| T2: Synthetic fixture | Programmatically construct a 3-entry fake CC, round-trip through `CcArchive::from_reader` + `entry()` | CI + local (always) | Wave 1 |
| T3: Golden file | Hash-only manifest vs dev's real `./WoX/XEEN.CC` | Local only; CI skips if absent | Wave 1 (manifest built from `woxar` cross-check) |

### 7.2 Tier 1 Unit Tests — Minimum Cases

**`CcTocDecryptor`:**
- Round-trip: encrypt-then-decrypt a known byte vector → original.
- Spec vector: a hand-computed input → expected output for first 3 bytes, using the counter `ah=0xAC, 0xAC+0x67=0x13, 0x13+0x67=0x7A`. Derive expected bytes from the Wiki pseudocode, commit as the test expectation.
- Empty input: 0-byte TOC decrypts to empty (edge case for count=0 archives).

**`CcPayloadDecryptor`:**
- XOR `0x35` is self-inverse: `decrypt(decrypt(x)) == x`.
- `decrypt(&[0x00]) == &[0x35]`; `decrypt(&[0x35]) == &[0x00]`.
- Empty slice: no-op.

**`CcFilenameHasher`:**
- `hash(b"") == 0` (empty input, accumulator unchanged).
- `hash(b"A")`: after rotate `h = 0 ror 7 = 0`; add `0x41`; result `0x0041`. Hand-verified.
- `hash(b"AB")`: iter 1 produces 0x0041; iter 2: `0x0041 ror 7 = 0x8200`; `+ 0x42 = 0x8242`. Test exact.
- `hash(b"PAL.000")` and `hash(b"pal.000")` should produce DIFFERENT u16 values (case-sensitive hash); lock specific expected values once the case-check spike (§2.3) picks the canonical casing.
- `hash(b"MAZE0001.DAT")` — a real WoX filename, expected value locked by golden file cross-check against woxar extraction.

### 7.3 Tier 2 Synthetic Fixture

Build the CC bytes programmatically in test code (no `.CC` file committed — CI asset-byte grep would reject it anyway):

```rust
#[test]
fn roundtrip_two_entry_archive() {
    use wox_archive::test_support::*;  // only #[cfg(test)] helpers

    // Construct plaintext payload bytes.
    let file_a_name = "alpha.bin";
    let file_a_bytes = b"first-payload".to_vec();
    let file_b_name = "beta.txt";
    let file_b_bytes = b"second-payload-longer".to_vec();

    let cc_bytes = build_synthetic_cc(&[
        (file_a_name, &file_a_bytes),
        (file_b_name, &file_b_bytes),
    ]);

    let archive = CcArchive::from_reader(std::io::Cursor::new(cc_bytes)).unwrap();

    assert_eq!(archive.entry("alpha.bin").unwrap().as_deref(), Some(&file_a_bytes[..]));
    assert_eq!(archive.entry("ALPHA.BIN").unwrap().as_deref(), Some(&file_a_bytes[..])); // case
    assert_eq!(archive.entry("beta.txt").unwrap().as_deref(), Some(&file_b_bytes[..]));
    assert_eq!(archive.entry("missing.dat").unwrap(), None);  // D-15: Ok(None)
}
```

The `build_synthetic_cc` helper:
1. Hash each filename via `CcFilenameHasher::hash`.
2. Lay out header (`u16 file_count = N`), then TOC placeholder (N × 8 bytes, will be encrypted), then payloads (each XOR'd with 0x35).
3. Fill TOC entries with hash/offset/length/pad.
4. Run `encrypt_toc_inplace` over the TOC region.
5. Return concatenated bytes.

This helper lives in `crates/wox-archive/src/test_support.rs` gated behind `#[cfg(any(test, feature = "test-support"))]` so the encrypt function isn't pub to consumers.

### 7.4 Tier 3 Golden-File Manifest

**File: `crates/wox-archive/tests/golden/xeen_cc.json`**

```json
{
  "notes": "Hash-only manifest for XEEN.CC golden tests. No game bytes committed. See D-13.",
  "source_archive_filename": "XEEN.CC",
  "entries": [
    {
      "name": "MAZE0001.DAT",
      "name_hash_u16": 0xXXXX,
      "decrypted_length": 0,
      "sha256_decrypted_first_256": "……………"
    },
    {
      "name": "PAL.000",
      "name_hash_u16": 0xXXXX,
      "decrypted_length": 768,
      "sha256_decrypted_first_256": "……………"
    }
    // 3 more: 1 small .TIL, 1 text/copy-protection file, 1 sprite file
  ]
}
```

`0xXXXX` and `sha256_*` values are populated by a **one-shot local run of `woxar` against the dev's XEEN.CC** during Wave 1 execution. The manifest is committed; the real XEEN.CC is NOT (CI guardrail enforces).

**The test:**
```rust
#[test]
#[cfg(feature = "golden")]  // or: gate on env::var("LON_RUN_GOLDEN").is_ok()
fn golden_xeen_cc() {
    let manifest: GoldenManifest = serde_json::from_str(
        include_str!("golden/xeen_cc.json")
    ).unwrap();

    // Resolve dev's XEEN.CC via VFS (mirrors production path — also covers ARCH-05).
    let vfs = VfsLayer::build("./WoX").unwrap();
    let reader = vfs.open("xeen.cc").expect("./WoX/xeen.cc must exist for golden tests");
    let archive = CcArchive::from_reader(reader).unwrap();

    for expected in &manifest.entries {
        let actual = archive.entry(&expected.name).unwrap()
            .expect(&format!("entry {} missing", expected.name));
        assert_eq!(actual.len(), expected.decrypted_length);
        let actual_hash = sha256(&actual[..256.min(actual.len())]);
        assert_eq!(actual_hash, expected.sha256_decrypted_first_256);
    }
}
```

**Gating options (pick one during planning):**
- **Feature flag:** `cargo test --features golden` runs them; default `cargo test` skips.
- **Env var:** `LON_RUN_GOLDEN=1 cargo test` runs them; CI never sets this var.
- **Path-existence:** test skips (via `eprintln!` + early return, or `#[ignore]`) if `./WoX/XEEN.CC` is absent.

Recommendation: **env-var gating**. Feature flags pollute the Cargo.toml and affect compilation; env vars are test-time only and natural for "do I have the local assets?" semantics.

### 7.5 Case-Sensitivity Smoke Test (ARCH-05, success criterion #3)

One test in `wox-archive/tests/` specifically:

```rust
#[test]
#[cfg(feature = "golden")]
fn vfs_case_insensitive_lookup_against_real_install() {
    let vfs = VfsLayer::build("./WoX").unwrap();
    // The on-disk file is XEEN.CC (uppercase). VFS must find it via "xeen.cc".
    assert!(vfs.contains("xeen.cc"));
    assert!(vfs.contains("XEEN.CC"));
    assert!(vfs.contains("Xeen.CC"));
    assert!(vfs.open("xeen.cc").is_ok());
}
```

### 7.6 Where Synthetic Fixture Readme Goes

Phase 1 already created `crates/wox-archive/tests/fixtures/README.md` declaring the convention. Phase 2 Wave 1 updates this readme to document the `build_synthetic_cc` helper's byte layout choices + the golden manifest's hash conventions. No binary fixture files are committed.

## 8. Error Handling + Diagnostics

### 8.1 Error Types (D-14)

**`wox_archive::CcArchiveError` (thiserror):**

```rust
#[derive(Debug, thiserror::Error)]
pub enum CcArchiveError {
    #[error("I/O error while reading CC archive: {0}")]
    Io(#[from] std::io::Error),

    #[error("archive declares {count} entries but file is only {file_size} bytes long")]
    ImplausibleEntryCount { count: u16, file_size: u64 },

    #[error("TOC hash collision on u16 {hash:#06x} — two entries share the same filename hash")]
    TocHashCollision { hash: u16 },

    #[error("entry references file offset {offset:#010x} which is before the payload region")]
    OffsetBeforePayloadRegion,

    #[error("entry at offset={offset:#010x} length={length} extends beyond archive bounds")]
    EntryOutOfBounds { offset: u32, length: u16 },
}
```

**`wox_install::InstallError` and `wox_install::VfsError`** (illustrative):

```rust
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error(
        "No World of Xeen installation found.\n\
         \n\
         Tried these paths:\n{tried}\n\
         \n\
         Point Land of Neex at your install via one of:\n  \
         --wox-path <DIR>                       (CLI)\n  \
         WOX_PATH=<DIR> land-of-neex            (environment)\n  \
         [wox].path = \"<DIR>\" in config.toml  ({config_path})\n"
    )]
    NotFound { tried: String, config_path: String },

    #[error("Install at {path} exists but is missing {missing}")]
    IncompleteInstall { path: PathBuf, missing: String /* "XEEN.CC" or "DARK.CC" */ },

    #[error("VFS error while validating install: {0}")]
    Vfs(#[from] VfsError),
}

#[derive(Debug, thiserror::Error)]
pub enum VfsError {
    #[error("I/O error accessing install directory: {0}")]
    Io(#[from] std::io::Error),

    #[error("filename is not valid UTF-8: {0:?}")]
    NonUtf8Filename(std::ffi::OsString),

    #[error(
        "case-insensitive filename collision in install root: \
         {first:?} and {second:?} both normalize to {key:?}"
    )]
    CaseCollision { key: String, first: PathBuf, second: PathBuf },
}
```

### 8.2 User-Facing vs Log Output

Per Pitfall "UX Pitfalls" + INST-05:

- **stderr (user-facing, at `main()`):** the `InstallError::NotFound` message above — multi-line, specific, actionable. Printed via `eprintln!("{}", err)` after `anyhow::Result`'s `Display` trait fires.
- **tracing logs (structured):** one `tracing::info!` at successful resolution; one `tracing::warn!` for config parse failure (only if file existed); one `tracing::debug!` per candidate path tried during auto-scan.
- **`anyhow::Context`** at boundary: `result.context("resolving WoX install")?` in `main` so the final error printed includes both the root cause and the step that failed.

### 8.3 Exit Code

- `0` on success.
- `1` on `InstallError::NotFound` or `InstallError::IncompleteInstall`.
- `2` on I/O or archive-parse error (genuine fault, not user misconfiguration).

Use `std::process::ExitCode` from `main()` to make this explicit:

```rust
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(LonError::InstallNotFound(e)) => { eprintln!("{e}"); std::process::ExitCode::from(1) }
        Err(other) => { eprintln!("{other:?}"); std::process::ExitCode::from(2) }
    }
}
```

## 9. Known Landmines

### Landmine 1: TOC Rolling-Cipher Counter Drift

**Symptom:** first few decrypted TOC entries look plausible; later entries have garbage hash values and impossible offsets.
**Root cause:** applying cipher only to the first entry, or re-initializing `ah = 0xAC` between entries. The counter is **one continuous walk** across all `8 × file_count` TOC bytes.
**Prevention:** write `decrypt_toc_inplace` to take the FULL TOC slice, not per-entry. Unit test with a 24-byte (3-entry) TOC whose last byte's expected value is hand-computed with `ah` after 23 increments.

### Landmine 2: u24 Offset Naively Parsed as u32

**Symptom:** every second file's payload is wrong.
**Root cause:** reading 4 bytes where 3 were expected, shifting the TOC-entry pointer by one byte per entry.
**Prevention:** TOC entry struct is exactly 8 bytes; if read as `[u8; 8]`, slice `&bytes[2..5]` for offset with `u32::from_le_bytes([b[2], b[3], b[4], 0])`. Do NOT use `u32::from_le_bytes(&bytes[2..6].try_into()?)` — that reads into the length field.

### Landmine 3: Filename Hash Case Mismatch (§2.3)

**Symptom:** every `entry()` lookup returns `Ok(None)` against a real XEEN.CC despite the TOC parsing fine.
**Root cause:** D-06 hashes lowercase; original WoX TOC stores hashes of uppercase names.
**Prevention:** the case-check spike in §2.3 (Wave 1 Task 1). If confirmed, flip D-06 to uppercase.

### Landmine 4: VFS `read_dir` Ordering Non-Determinism

**Symptom:** a case-collision error fires on one run, passes on another.
**Root cause:** `read_dir` order is OS/filesystem-dependent; two files `XEEN.CC` and `Xeen.CC` legitimately collide but which one "wins" in first-insert is non-deterministic.
**Prevention:** the current VFS design raises `VfsError::CaseCollision` regardless of order, so this is a non-issue. Note it so the planner doesn't re-introduce first-wins semantics.

### Landmine 5: `binrw` Little-Endian Default Assumption

**Symptom:** every `u16` is byte-swapped.
**Root cause:** `binrw` respects `#[br(big)]` / `#[br(little)]` per-field or per-struct; default is platform-native. CC format is LE; forgetting the annotation on a little-endian dev machine "works" but breaks if anyone tries to cross-compile or run on a hypothetical BE platform.
**Prevention:** always include `#[br(little)]` at the struct level, even redundantly. Lint for missing endianness attributes during code review.

### Landmine 6: Implicit Lowercase on "Extended" ASCII Bytes

**Symptom:** filenames with bytes `>= 0x80` (should not exist in WoX but defensive) hash differently after `to_ascii_lowercase()`.
**Root cause:** `str::to_ascii_lowercase` is A-Z→a-z only for bytes 0x41-0x5A. Bytes 0x80+ pass through unchanged. WoX filenames are ASCII-only so this is fine in practice — but make the policy explicit in a code comment.
**Prevention:** document the ASCII assumption; add a debug_assert that names contain only 0x20-0x7E.

### Landmine 7: 64 KiB Per-File Limit

**Symptom:** parse success but a specific entry returns truncated data.
**Root cause:** `u16 length` caps per-file at 65,535 bytes. No WoX asset exceeds this (the format itself prevents it — larger files couldn't be stored). But a corrupted TOC might claim `length=0` where the real content is bigger, OR an off-by-one in the length calc could reinterpret high bytes.
**Prevention:** `entry()` reads exactly `length` bytes; trust the TOC. No additional clamping.

### Landmine 8: `./WoX/` Convenience Fallback Hides Override Bugs

**Symptom:** dev sets `WOX_PATH=/bogus/path` to test env override; app still loads from `./WoX/`.
**Root cause:** override resolver falls through to auto-scan which finds `./WoX/`; the override was silently ignored.
**Prevention:** if ANY override is set (CLI/env/config) but the override path is invalid, error out — do NOT fall through to auto-scan. Auto-scan fires only when NO override is given. Encode this in the `ResolvedInstall` logic + an `InstallError::OverrideInvalid { source, path }` variant.

### Landmine 9: Committing Golden Fixtures As Actual Bytes

**Symptom:** CI asset-byte guardrail fails on the commit.
**Root cause:** well-intentioned dev decides the JSON manifest isn't enough and commits a tiny extracted entry "just for regression testing."
**Prevention:** a policy reminder in `tests/fixtures/README.md` explicitly naming the pattern. The existing README already covers this; extend it in Wave 1.

## 10. Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| CC binary format decoding | Format crate (`wox-archive`) | — | Pure-Rust, Bevy-free; reusable for CLI tools, future editor. D-08 further splits into toc/payload/hash decoders. |
| 16-bit filename hashing | Format crate (`wox-archive::hash`) | — | Same as above — pure algorithm, independently testable. |
| Install path scanning | Install crate (`wox-install::detect`) | — | Bevy-free; pure stdlib + walkdir. |
| Install validation | Install crate (`wox-install::validate`) | VFS (`wox-install::vfs`) | Validation uses the VFS's case-insensitive index to check for XEEN.CC+DARK.CC. |
| VFS lowercase-index lookup | Install crate (`wox-install::vfs`) | — | The ONE place with raw `fs` I/O; everything else goes through it. |
| CLI / env / config precedence | Binary crate (`neex-app` + `wox-install`) | — | `neex-app` owns CLI + env; `wox-install` owns config.toml schema. The resolved `ResolvedInstall` struct crosses the boundary. |
| Error surfacing to user | Binary crate (`neex-app`) | Format/Install crates (typed errors) | `anyhow` at boundary; `thiserror` types propagate up. |
| CI grep enforcement | Build-time (.github/workflows/ci.yml) | — | Structural gate; not a runtime concern. |

## 11. Validation Architecture

Nyquist validation is ENABLED (config.json has no `workflow.nyquist_validation: false`).

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Stock `cargo test` + `#[test]`; `cargo-nextest` deferred per Phase 1 D-14 |
| Config file | None — uses Cargo's default test harness |
| Quick run command | `cargo test -p wox-archive --lib` (unit tests only, ~2s) |
| Full suite command | `cargo test --workspace --all-targets` |
| Golden suite (local-only) | `LON_RUN_GOLDEN=1 cargo test -p wox-archive --test golden` |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| ARCH-01 | Parse u16 file_count + typed TOC | unit | `cargo test -p wox-archive --lib toc::` | ❌ Wave 0 (need `toc.rs` + tests) |
| ARCH-02 | Rolling-XOR TOC + 0x35 payload XOR | unit | `cargo test -p wox-archive --lib {toc::, payload::}` | ❌ Wave 0 |
| ARCH-03 | 16-bit rotate-and-add hash + lookup | unit | `cargo test -p wox-archive --lib hash::` | ❌ Wave 0 |
| ARCH-04 | Independent unit + golden tests | unit + golden | `cargo test -p wox-archive --all-targets` + `LON_RUN_GOLDEN=1 cargo test -p wox-archive --test golden` | ❌ Wave 0 (both synthetic-fixture harness + golden harness) |
| ARCH-05 | Case-insensitive VFS — `xeen.cc` works when file is `XEEN.CC` | integration | `cargo test -p wox-archive vfs_case_insensitive` | ❌ Wave 0 (needs VFS skeleton + golden gate) |
| INST-01 | Auto-locate install in GOG/Wine/Bottles/Steam/`./WoX/` | integration (with temp-dir fixtures) | `cargo test -p wox-install detect::auto_scan` | ❌ Wave 0 (Wave 2) |
| INST-02 | Override precedence CLI > env > config > auto-scan | integration | `cargo test -p wox-install resolve::precedence` | ❌ Wave 0 (Wave 2) |
| INST-03 | Validation requires both XEEN.CC + DARK.CC | integration | `cargo test -p wox-install validate::requires_both` | ❌ Wave 0 (Wave 2) |
| INST-04 | Raw `fs::File::open` banned in wox-* outside VFS | CI-gate | bash step in `.github/workflows/ci.yml` | ❌ Wave 0 (Wave 2; Phase 1 has the sibling asset-byte grep as template) |
| INST-05 | Missing install → clear error pointing to config | integration | `cargo test -p wox-install resolve::not_found_message` + manual stderr inspection | ❌ Wave 0 (Wave 2) |

### Sampling Rate

- **Per task commit (Wave 1 + Wave 2):** `cargo test -p wox-archive --lib` (unit tests under 5s).
- **Per wave merge:** `cargo test --workspace --all-targets`.
- **Phase gate:** full suite green + golden suite green locally (`LON_RUN_GOLDEN=1 cargo test --workspace`) before `/gsd-verify-work`.

### Wave 0 Gaps

- [ ] `crates/wox-archive/src/toc.rs` — `CcTocDecryptor` module + unit tests
- [ ] `crates/wox-archive/src/payload.rs` — `CcPayloadDecryptor` module + unit tests
- [ ] `crates/wox-archive/src/hash.rs` — `CcFilenameHasher` module + unit tests
- [ ] `crates/wox-archive/src/archive.rs` — public `CcArchive` type (or inline in `lib.rs`)
- [ ] `crates/wox-archive/src/test_support.rs` — `build_synthetic_cc` helper (gated `#[cfg(any(test, feature = "test-support"))]`)
- [ ] `crates/wox-archive/tests/synthetic.rs` — Tier 2 synthetic-fixture integration test
- [ ] `crates/wox-archive/tests/golden.rs` — Tier 3 golden test (env-gated)
- [ ] `crates/wox-archive/tests/golden/xeen_cc.json` — hashes-only manifest
- [ ] `crates/wox-install/src/vfs.rs` — `VfsLayer` implementation (ONLY file allowed raw `fs`)
- [ ] `crates/wox-install/src/detect.rs` — Wave-2 auto-scan (GOG/Wine/Bottles/Steam/./WoX/)
- [ ] `crates/wox-install/src/resolve.rs` — Wave-2 precedence resolver
- [ ] `crates/wox-install/src/validate.rs` — Wave-2 XEEN.CC+DARK.CC gate
- [ ] `crates/wox-install/src/error.rs` — `thiserror` enums (shared with detect/resolve/validate/vfs modules)
- [ ] `.github/workflows/ci.yml` step 7 — VFS bypass guardrail
- [ ] Workspace `Cargo.toml` `[workspace.dependencies]`: add `clap = { version = "4.5", features = ["derive"] }` + `serde_json = "1"` for golden manifest + `sha2 = "0.10"` for golden hashing

## 12. Open Questions / Blockers (RESOLVED)

### Q1: INTRO.CC Encryption — Spec vs Pitfall Note Conflict

**Conflict:** The Xeen Wiki says [CITED]: *"If a CC is encrypted (all game resource CCs such as DARK.CC, XEEN.CC, and SWRD.CC are encrypted)"* and separately: *"All resource files including XEEN.CC, DARK.CC, INTRO.CC, and SWRD.CC ARE XORed"* (per derived summary of wiki text). PITFALLS.md §Pitfall 3 and CONTEXT.md D-09 both state INTRO.CC has "different encryption rules."

**Impact on Phase 2:** D-09 defers INTRO.CC entirely, so this does NOT block any Phase 2 deliverable. Wave 1 `CcArchive` handles XEEN.CC + DARK.CC only.

**Recommendation:** leave the conflict noted in D-09's TODO breadcrumb. When a future phase actually needs INTRO.CC, re-verify against the wiki current revision + hex-inspect dev's INTRO.CC to determine whether the 0x35 XOR applies.

**Status:** Not a blocker. Deferred.

### Q2: Filename Hash Case (§2.3) — Uppercase vs Lowercase

**Known unknown:** The Xeen Wiki doesn't state which case the original engine hashes in. D-06 locks lowercase-before-hash in `entry()`; if the original hashes uppercase, D-06 is wrong.

**Resolution path:** Wave 1 Task 1 is a 5-minute case-check spike (hash `"MAZE0001.DAT"` + `"maze0001.dat"`, see which appears in the decrypted TOC).

**Status:** Executable — not a research blocker. Spike lands in the plan.

### Q3: TOC Hash Collision Semantics

**Known unknown:** Do the original WoX archives (`XEEN.CC`, `DARK.CC`) contain any intentional hash collisions? Woxar README warns collisions are "trivial" — but does the original game actually rely on them?

**Resolution path:** during Wave 1 execution, after building `from_reader`, log the count of unique vs total hashes in the decrypted TOC. If `unique < total`, pick the collision-reporting strategy (CONTEXT.md D-15 says "archive has no entry by that name" is `Ok(None)`, not error — but TWO names with the SAME hash is a different case).

**Recommendation (planner):** current plan raises `CcArchiveError::TocHashCollision { hash }` on insert collision. If real-archive observation finds actual collisions, downgrade to a warning + first-wins; document.

**Status:** Speculative — likely no collisions in real archives. If observed during execution, adjust code + plan adaptively.

### Q4: Config.toml Path Precedence Under `$XDG_CONFIG_HOME`

**Known unknown:** Does `directories::ProjectDirs` on non-XDG-configured systems (e.g., user hasn't set `$XDG_CONFIG_HOME`) fall back to `~/.config/land-of-neex/`?

**Resolution path:** Wave 2 integration test with temp `$HOME`. `directories` 5.x docs confirm ~/.config fallback on Linux.

**Status:** Not a blocker — resolved by reading `directories` crate docs during Wave 2 implementation.

## 13. Canonical References

### CC File Format (spec-tier, HIGH confidence)

- [CC File Format — Xeen Wiki](https://xeen.fandom.com/wiki/CC_File_Format) — authoritative source for: u16 header, TOC entry layout (hash/u24 offset/u16 length/pad byte), rolling cipher with 0xAC/0x67 counter, rotate-left-2 + add pattern, 16-bit filename rotate-right-7 hash with (h & 0x007F) << 9 | (h & 0xFF80) >> 7 pseudocode.
- [Filenames — Xeen Wiki Talk page](https://xeen.fandom.com/wiki/Talk:Filenames) — cross-referenced but page access failed during fetch; WebSearch summary confirms ROR 7 + rotate-and-add details.
- [woxar README — FrostyHitoshura/woxar](https://github.com/FrostyHitoshura/woxar) — MIT licensed; confirms 'rotate and add' cipher, 16-bit hash, 64 KiB per-file cap, 24-bit offset ⇒ 16.8 MiB archive soft cap. Does NOT document exact pseudocode.
- [XeenTools README — HiPhish/XeenTools](https://github.com/HiPhish/XeenTools) — MIT licensed; says "CC files, containers that hold other files" are supported but README does not document algorithm details.
- Direct hex observation: `/home/scott/Projects/land_of_neex/WoX/XEEN.CC` first 2 bytes = `d7 03` = 983 files; `DARK.CC` = `93 04` = 1171 files. [VERIFIED via `od`]

### Install Detection + VFS

- `directories` 5.x crate docs — XDG Base Directory on Linux ([docs.rs](https://docs.rs/directories/5)).
- `walkdir` 2.x crate docs — recursive directory scanning for the Bottles wildcard path.
- [ScummVM mm/xeen engine detection](https://github.com/scummvm/scummvm/tree/master/engines/mm/xeen) — HEADER files only (spec-tier); confirms XEEN.CC + DARK.CC as detection signatures. Do NOT read `.cpp`.
- [Bevy issue #17064 (AssetServer case-sensitivity)](https://github.com/bevyengine/bevy/issues/17064) — documented quirk; not directly relevant to Phase 2 VFS but motivates the "roll our own VFS" decision.
- OpenMW VFS precedent — [OpenMW forum thread](https://forum.openmw.org/viewtopic.php?t=57) — prior art for case-insensitive filesystem shim on Linux.

### Rust Ecosystem Picks (workspace deps)

- `binrw` 0.15 ([docs.rs/binrw](https://docs.rs/binrw)) — already in workspace; chosen over nom/deku per STACK.md §1.
- `thiserror` 2.x + `anyhow` 1.x ([docs.rs/thiserror](https://docs.rs/thiserror), [docs.rs/anyhow](https://docs.rs/anyhow)) — already in workspace.
- `toml` 0.8 + `serde` 1.x — already in workspace.
- `directories` 5 + `walkdir` 2 — already in workspace.
- `tracing` 0.1 + `tracing-subscriber` 0.3 — already in workspace.
- **New for Wave 2:** `clap` 4.5.x with `derive` feature [CITED: webSearch 2026-04; stable pattern as of current year]. Add to `[workspace.dependencies]`.
- **New for tests (Wave 1):** `serde_json` 1.x (manifest parse) and `sha2` 0.10.x (golden hashing). Both are dev-deps of `wox-archive` only — NOT workspace deps unless also needed elsewhere.

### CI Pattern

- Phase 1 `.github/workflows/ci.yml` step 6 (asset-byte guardrail) is the structural template for Wave 2's VFS-bypass step.
- `git ls-files | grep` bash-in-workflow pattern (Phase 1 D-10) — scales to the new grep rule.

### Phase 1 Artifacts (required reads, already ingested)

- `.planning/PROJECT.md` — v1 scope, constraints, BYO-WoX, Linux-only.
- `.planning/REQUIREMENTS.md` §Install Detection + §Archive Decoding — acceptance criteria for each of INST-01..05 and ARCH-01..05.
- `.planning/ROADMAP.md §Phase 2` — goal + five success criteria + research flag.
- `.planning/STATE.md` — open Phase 2 research flag resolved by this document.
- `.planning/research/SUMMARY.md` — executive context; confirms binrw + thiserror + anyhow stack pick.
- `.planning/research/PITFALLS.md` §Pitfall 2 (case-sensitivity), §Pitfall 3 (CC archive three-concern split), §Pitfall 9 (three-tier testing), §Pitfall 10 (modding seam), §Pitfall 11 (Bevy/CI enforcement).
- `.planning/research/STACK.md` §1 (binrw decision), §5 (install detection Linux paths), §6 (CC archive factual basis).
- `.planning/research/ARCHITECTURE.md` §Recommended Project Structure, §Modding Seam.
- `.planning/phases/01-foundations/01-01-workspace-skeleton-SUMMARY.md` — crate stubs + workspace deps + CI template to extend.
- `PROVENANCE.md` — two-tier source policy; spec-tier sources cited above comply.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The Xeen Wiki's stated pseudocode for TOC cipher matches what XEEN.CC actually uses | §1.3 | Round-trip test against dev's XEEN.CC will fail loudly; fix within Wave 1 by hex-comparing woxar output vs our decrypt output on first 64 bytes of TOC. Low risk (Wiki is primary spec and woxar implements from it). |
| A2 | Filenames in the TOC hash are computed over lowercase bytes (D-06) | §2.3 + Landmine 3 | Lookup fails against real archive; mitigation is the Wave-1 Task-1 case-check spike. Moderate risk (DOS convention suggests uppercase). |
| A3 | INTRO.CC uses the same 0x35 payload XOR as XEEN/DARK | §1.4 + §12 Q1 | Defers past Phase 2 per D-09. No Phase 2 impact. |
| A4 | u24 offsets are little-endian within the TOC entry | §1.2 | Parsed offsets off by massive multiples; caught immediately by round-trip test. Low risk (all CC fields are LE per wiki). |
| A5 | The `directories` 5.x crate maps `ProjectDirs::from("", "", "land-of-neex")` to `$XDG_CONFIG_HOME/land-of-neex/` on Linux | §4.2 | Config file lookup misses; Wave 2 integration test will catch it. Low risk. |
| A6 | clap 4.5 is still current and MSRV-compatible with our 1.89 floor | §4.2 | Build failure or need to downgrade clap. Low risk (clap 4.x has been stable since 2022). |
| A7 | `std::fs::read_dir` returns at most one entry per case-normalized filename on ext4 / btrfs (the dev's likely FS) | §5.2 | VFS collision test never fires on dev machine; but the collision code path exists defensively. Negligible risk. |

## Metadata

**Confidence breakdown:**
- CC archive binary format: **HIGH** — Xeen Wiki pseudocode cross-verified against woxar's spec-tier README (both confirm 'rotate and add' cipher + 16-bit hash), algorithm details independently pulled via two separate WebSearch queries, and partial direct observation of XEEN.CC/DARK.CC file-count header bytes.
- Filename hash: **HIGH** on algorithm; **MEDIUM** on case convention (D-06 lowercase vs possibly-actually uppercase — explicit spike planned).
- Install detection paths: **HIGH** — stock GOG/Wine/Bottles patterns from STACK.md, cross-confirmed by ScummVM and OpenMW prior art.
- VFS design: **HIGH** — plain Rust stdlib + HashMap; no novel components.
- Test strategy: **HIGH** — Tier-1/Tier-2/Tier-3 pattern established in PITFALLS.md §Pitfall 9.
- CI grep rule: **HIGH** — extends Phase 1 D-10 pattern; exact bash step drafted.

**Research date:** 2026-04-18
**Valid until:** 2026-07-18 (90 days — CC format is a 1993 binary spec, not a fast-moving ecosystem; deps like `binrw` + `clap` may rev but Phase 2 algorithms are frozen.)
