# Phase 2: Install Detection + CC Archive Decoding - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-04-18
**Phase:** 02-install-detection-cc-archive-decoding
**Areas discussed:** Phase framing (strategic), Archive + VFS API shape

---

## Strategic framing — speed-to-first-pixel

Before gray-area selection, user flagged the overarching goal: **"find a path to getting something small and game relevant rendering in a window as quickly as possible."**

Claude's response identified that none of the 4 originally-proposed gray areas directly accelerate speed-to-render — Phase 2 is infrastructure. The actual lever is **re-sequencing inside Phase 2** so archive-reading (the critical path to Phase 3) lands before install-detection polish (dev machine already has `./WoX/` at the fallback path).

| Option | Description | Selected |
|--------|-------------|----------|
| Framing A | Ship Phase 2 full-spec, quick defaults on all gray areas. Spec-clean, slower to first pixel. | |
| Framing B | Wave 1 (ARCH-first) + Wave 2 (INST polish) inside Phase 2. Narrows discuss scope to ARCH-unblocking work; all 10 requirements still ship in phase. | ✓ |

**User's choice:** Framing B — Wave 1 (ARCH-first) + Wave 2 (INST polish) inside same Phase 2, no structural `/gsd-insert-phase` needed.

---

## Gray area selection

Under Framing B, Claude re-framed the 4 original gray areas, pre-answering three with fast defaults and offering them as multi-select for the user to pick only the ones worth actively debating.

| Option | Description | Selected |
|--------|-------------|----------|
| Archive + VFS API shape | Fast default: Vec<u8> eager-decrypt + from_reader construction. Drives Phase 3 consumer shape. | ✓ |
| INTRO.CC in or out of Wave 1 | Fast default: OUT. XEEN+DARK only, 0x35 payload XOR. Different encryption for INTRO (Pitfall 3). | (pre-answered) |
| Modding-seam resolver now or later | Fast default: single `CcArchive` now with `// TODO(v1.1): ArchiveSource trait`. Pitfall 10 mitigation deferred. | (pre-answered) |
| Golden-file test strategy | Fast default: hashes-only manifest + skip-when-absent on CI + synthetic-always. Pitfall 9 pattern. | (pre-answered) |

**User's choice:** Only "Archive + VFS API shape" selected for deep discussion. Other three accepted as fast defaults.

---

## Archive + VFS API Shape

### Q1: What does `CcArchive::entry("PAL.000")` return?

| Option | Description | Selected |
|--------|-------------|----------|
| `Vec<u8>` eager-decrypt (Recommended) | Simplest. Phase 3 decoders want whole files; payloads <1MB; easiest to golden-file test. | ✓ |
| `impl Read + Seek` streaming | Zero-copy. Adds lifetime complexity Phase 3 doesn't need. | |
| Both sibling methods | `entry_bytes` + `entry_reader`. 2× API surface for no Wave-1 benefit. | |

**User's choice:** `Vec<u8>` eager-decrypt (recommended default accepted).

### Q2: How is `CcArchive` constructed?

| Option | Description | Selected |
|--------|-------------|----------|
| `from_reader(impl Read + Seek)` (Recommended) | Decoupled from filesystem. VFS does I/O, CcArchive parses. Testable against in-memory synthetic fixtures. | ✓ |
| `CcArchive::open(&Path)` does own file I/O | Simpler call site; couples CcArchive to filesystem. | |
| Both constructors | Convenience `open()` + `from_reader`. Small surface cost. | |

**User's choice:** `from_reader(impl Read + Seek)` (recommended default accepted).

### Q3: Wave-1 VFS subpath scope?

| Option | Description | Selected |
|--------|-------------|----------|
| Root-only, flat filenames (Recommended) | Indexes direct children of install root (XEEN.CC, DARK.CC, INTRO.CC). Exactly Wave-1 need. | ✓ |
| Root + immediate subdirs (MUSIC/) | Handles MUSIC/INTRO.VOC-style paths. Used later for audio. | |
| Arbitrary subpath resolution | Full recursive lowercase-index over whole install tree. Most future-proof, invisible in Wave 1 deliverable. | |

**User's choice:** Root-only, flat filenames (recommended default accepted).

### Q4: TOC decryption timing?

| Option | Description | Selected |
|--------|-------------|----------|
| Eager on construction (Recommended) | `from_reader` decrypts and caches full TOC upfront. Rolling-XOR TOC is one-pass from byte 0 anyway (Pitfall 3). | ✓ |
| Lazy on first `entry()` call | Defers TOC decrypt. Adds interior mutability for negligible startup savings. | |

**User's choice:** Eager on construction (recommended default accepted).

---

## Claude's Discretion

Areas where the user deferred to Claude (see CONTEXT.md §Claude's Discretion):

- Exact `thiserror` enum variants on `CcArchiveError` / `InstallError` / `VfsError`
- Internal module file layout of `wox-archive`
- Synthetic-fixture construction code
- Wave-1 VFS internal storage detail (`Arc<[u8]>` default, not mmap)
- TODO-breadcrumb comment phrasing for v1.1 hooks (`ArchiveKind`, `ArchiveSource`)
- Hardcoded `./WoX/` path location in Wave 1 (test constant vs helper fn)

## Deferred Ideas

Captured in CONTEXT.md §Deferred Ideas. Headline items: INTRO.CC decoding, save-game CC variants, ArchiveSource resolver (v1.1+), payload LRU cache, recursive VFS paths, mmap-backed reads, `ArchiveKind` enum, `GameVariant` threading (Phase 3 entry point).
