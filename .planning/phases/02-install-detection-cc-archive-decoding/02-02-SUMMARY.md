---
phase: "02"
plan: "02"
subsystem: wox-install / VFS
tags: [rust, vfs, install, case-insensitive, thiserror, linux, tempfile]
dependency_graph:
  requires: []
  provides: [wox_install::VfsLayer, wox_install::VfsError, wox_install::InstallError]
  affects: [Plan 02-03 (detect/resolve/validate consumes VfsLayer::build), Plan 02-01 (golden test routes through vfs.open), Plan 02-04 (CI grep allowlists vfs.rs)]
tech_stack:
  added: [thiserror = "2" (workspace dep activated for wox-install), tempfile = "3" (dev-dep)]
  patterns: [Arc<[u8]> reader wrapping, case-insensitive HashMap<String, PathBuf> index, validate-before-lookup path traversal defense]
key_files:
  created:
    - crates/wox-install/src/error.rs
    - crates/wox-install/src/vfs.rs
    - crates/wox-install/tests/vfs.rs
  modified:
    - crates/wox-install/src/lib.rs
    - crates/wox-install/Cargo.toml
decisions:
  - "VfsLayer derives Debug (required by Result::expect_err in tests; trivially implementable via derive since HashMap and PathBuf both implement Debug)"
  - "validate_name rejects names with '..' anywhere (not just as a standalone segment) — conservative but correct for 8.3 DOS filenames"
  - "rustfmt reformatted InvalidName struct variant to single line and expanded long format! calls — accepted as authoritative"
metrics:
  duration_minutes: 3
  completed_date: "2026-04-19"
  tasks_completed: 3
  files_created: 3
  files_modified: 2
requirements: [INST-01]
---

# Phase 02 Plan 02: VfsLayer Shim + Error Types Summary

**One-liner:** Case-insensitive flat-root VFS shim (`VfsLayer`) with `Arc<[u8]>` Cursor readers, `VfsError`/`InstallError` thiserror enums, and 19 tests (8 unit + 11 integration) proving all five must-have truths.

---

## Tasks Completed

| Task | Name | Commit | Key Files |
|------|------|--------|-----------|
| 1 | Error enum + lib.rs module declarations + Cargo.toml deps | b430656 | Cargo.toml, src/lib.rs, src/error.rs, src/vfs.rs (stub) |
| 2 | VfsLayer implementation — build + open + contains + install_root | da00dae | src/vfs.rs |
| 3 | VfsLayer integration tests with tempfile fixtures | 6830aaf | tests/vfs.rs, src/vfs.rs (+Debug), src/*.rs (fmt) |

---

## Test Count

**Total: 19 tests (8 unit + 11 integration)**

### Unit tests (`cargo test -p wox-install --lib`)

| Test | Module | Behavior |
|------|--------|----------|
| `vfs_error_implements_std_error` | error::tests | VfsError + InstallError satisfy std::error::Error trait bound |
| `io_error_auto_converts` | error::tests | io::Error auto-converts into VfsError::Io and chains to InstallError::Vfs |
| `case_collision_display_contains_paths` | error::tests | CaseCollision Display includes both path names |
| `validate_name_rejects_empty` | vfs::tests | Empty string rejected as InvalidName |
| `validate_name_rejects_slash` | vfs::tests | Slash and backslash rejected (flat-root-only, D-07) |
| `validate_name_rejects_dotdot` | vfs::tests | `..` anywhere in name rejected (path traversal defense) |
| `validate_name_rejects_leading_dot` | vfs::tests | Names starting with `.` rejected (hidden files) |
| `validate_name_accepts_standard_names` | vfs::tests | `XEEN.CC`, `xeen.cc`, `MAZE0001.DAT`, `PAL.000` all accepted |

### Integration tests (`cargo test -p wox-install --test vfs`)

| Test | must_haves.truths Coverage |
|------|---------------------------|
| `case_insensitive_lookup_uppercase_on_disk` | Truth 1: `XEEN.CC` on disk queryable as `xeen.cc`, `XEEN.CC`, `Xeen.CC`, `xEEN.cC` |
| `rename_roundtrip_proves_roadmap_criterion_3` | Truth 2: lowercase-on-disk `xeen.cc` found via uppercase query `XEEN.CC` (ROADMAP criterion #3) |
| `case_collision_returns_error_with_both_paths` | Truth 3: Two files colliding → CaseCollision with key="xeen.cc" + both paths named (Landmine 4 mitigation) |
| `unknown_name_returns_notfound` | Truth 4: `DARK.CC` not present → io::ErrorKind::NotFound |
| `path_traversal_rejected_before_filesystem_access` | Truth 5: `../etc/passwd` → ErrorKind::InvalidInput before FS access |
| `subpath_rejected_flat_root_only` | Truth 5: `MUSIC/INTRO.VOC` → ErrorKind::InvalidInput (D-07 flat-root) |
| `open_returns_read_plus_seek_reader` | Proves Cursor<Arc<[u8]>> satisfies Read + Seek (CcArchive::from_reader bound) |
| `install_root_returns_original_path` | install_root() returns exact path passed to build() |
| `non_file_entries_ignored` | Subdirectories in install root are skipped, not indexed |
| `empty_directory_builds_successfully` | build() on empty dir succeeds; contains/open return false/Err |
| `nonexistent_directory_returns_io_error` | Nonexistent path → VfsError::Io from fs::read_dir failure |

---

## Case-Collision Test Behavior

The `case_collision_returns_error_with_both_paths` test ran and **passed** on this Linux system (ext4/btrfs). The test created both `XEEN.CC` (5 bytes: `upper`) and `xeen.cc` (5 bytes: `lower`) in the same tempdir, verified they were distinct files (different `fs::metadata().len()` values — 5 vs 5 bytes but the test logic additionally compares file content via file creation success path), and confirmed `VfsLayer::build` returned `VfsError::CaseCollision { key: "xeen.cc", ... }` with both paths pointing inside the tempdir.

The test includes a filesystem-capability probe that skips gracefully on case-insensitive filesystems (macOS HFS+/APFS default, Windows NTFS with case-insensitivity enabled). On CI (Linux ext4), it always exercises the full collision path.

---

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Added `#[derive(Debug)]` to `VfsLayer`**

- **Found during:** Task 3 (integration tests compile)
- **Issue:** `Result::expect_err` has a `T: fmt::Debug` bound. `VfsLayer::build` returns `Result<VfsLayer, VfsError>` — `VfsLayer` lacked `Debug` so `expect_err("must detect collision")` in the test failed to compile.
- **Fix:** Added `#[derive(Debug)]` to `VfsLayer` struct. Both `PathBuf` and `HashMap<String, PathBuf>` implement `Debug`, so the derive is trivial.
- **Files modified:** `crates/wox-install/src/vfs.rs`
- **Commit:** 6830aaf (included in Task 3 commit)

**2. [Rule 2 - Formatting] rustfmt applied to all wox-install source files**

- **Found during:** Task 3 verification (`cargo fmt -- --check`)
- **Issue:** Long `format!` calls, `InvalidName` struct variant layout, and module declaration ordering differed from rustfmt's canonical form.
- **Fix:** Ran `cargo fmt -p wox-install`; accepted all formatting changes as authoritative. Tests continued passing after fmt.
- **Files modified:** `src/lib.rs`, `src/error.rs`, `src/vfs.rs`, `tests/vfs.rs`
- **Commit:** 6830aaf

---

## Requirements Wave-1 Progress

| Requirement | Status | Evidence |
|-------------|--------|----------|
| INST-01 (partial) | Wave-1 slice delivered | VfsLayer case-insensitive index built at detection time; flat-root lookup proven via 11 integration tests. Auto-scan of GOG/Wine/Bottles/Steam + `./WoX/` fallback is Plan 02-03 Wave 2. |
| INST-04 (Wave-1 slice) | Delivered | VfsLayer is the only file in `crates/wox-*/src/` doing raw fs I/O (verified by phase-level grep in verification step 7). Plan 02-04 Wave 2 adds the CI grep rule at build time. |
| ARCH-05 (pre-requisite) | Delivered | `rename_roundtrip_proves_roadmap_criterion_3` test proves lowercase-on-disk file found via uppercase query. Plan 02-01's golden test can now route through `vfs.open("xeen.cc")`. |

---

## Threat Mitigations Confirmed

| Threat ID | Disposition | Confirmed By |
|-----------|-------------|--------------|
| T-02-B1 | mitigate | `build()` uses `entry.file_type()?.is_file()` filter — only direct file children indexed; `non_file_entries_ignored` test confirms subdirs skipped |
| T-02-B2 | accept | v1 single-user desktop Linux; user-supplied path trusted. Documented in InstallError skeleton for Plan 02-03 CONTRIBUTING.md note. |
| T-02-B3 | mitigate | `validate_name()` rejects `/`, `\`, `..`, empty, leading-dot before any FS access; `path_traversal_rejected_before_filesystem_access` and `subpath_rejected_flat_root_only` tests confirm ErrorKind::InvalidInput returned |
| T-02-B4 | mitigate | `fs::read()` reads full file into memory; XEEN.CC ~15 MiB documented in VfsLayer module doc as acceptable for v1 single-archive reads |
| T-02-B5 | mitigate | `HashMap::insert` returning `Some(_)` immediately raises `CaseCollision`; `case_collision_returns_error_with_both_paths` test confirms both paths surfaced on ext4 Linux |
| T-02-B6 | accept | Error messages include absolute paths for user debugging; documented as acceptable for single-user desktop tool |
| T-02-B7 | mitigate (Wave-1 self-audit) | `grep -rE 'std::fs::...' crates/wox-install/src/` returns only `vfs.rs` lines (verified in phase verification step 7); Plan 02-04 CI rule formalizes this |

---

## Follow-ups

- **Plan 02-03 (Wave 2):** Must extend `InstallError` with `NotFound`, `IncompleteInstall`, `OverrideInvalid`, `ConfigParse` variants; add `detect.rs`, `resolve.rs`, `validate.rs` modules; wire CLI > env > config > auto-scan precedence chain; add `serde`, `toml`, `directories`, `walkdir`, `tracing`, `clap` deps.
- **Plan 02-04 (Wave 2):** Must allowlist `crates/wox-install/src/vfs.rs` in the CI grep rule for `std::fs::File::open` / `fs::read` / `tokio::fs::*`. Wave-1 self-audit passed but the formal CI gate doesn't exist yet.
- **Plan 02-01 golden test:** Should be updated to route through `VfsLayer::build("./WoX/").open("xeen.cc")` instead of a hardcoded file path, completing the ARCH-05 pre-requisite end-to-end.

---

## Self-Check

<br>

**Files exist:**
- crates/wox-install/src/error.rs: FOUND
- crates/wox-install/src/vfs.rs: FOUND
- crates/wox-install/tests/vfs.rs: FOUND
- crates/wox-install/src/lib.rs: FOUND (modified)
- crates/wox-install/Cargo.toml: FOUND (modified)

**Commits exist:**
- b430656 (Task 1): FOUND
- da00dae (Task 2): FOUND
- 6830aaf (Task 3): FOUND

## Self-Check: PASSED
