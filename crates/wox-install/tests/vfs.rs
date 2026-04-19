//! Integration tests for `VfsLayer` using `tempfile` fixtures.
//!
//! Each test builds an isolated tempdir (cleaned up automatically on Drop) with
//! empty-byte sentinel files simulating a WoX install layout, then exercises
//! `VfsLayer::build`, `::open`, `::contains`, and `::install_root`.
//!
//! These tests do NOT touch the developer's real `./WoX/` directory — they are
//! fully self-contained and run on CI without any WoX asset present.

use std::fs;
use std::io::{Read, Seek, SeekFrom};

use tempfile::TempDir;
use wox_install::{VfsError, VfsLayer};

/// Build a tempdir containing the given (name, bytes) entries.
fn make_fixture(entries: &[(&str, &[u8])]) -> TempDir {
    let dir = tempfile::tempdir().expect("create tempdir");
    for (name, bytes) in entries {
        fs::write(dir.path().join(name), bytes).expect("write fixture file");
    }
    dir
}

#[test]
fn case_insensitive_lookup_uppercase_on_disk() {
    let fixture = make_fixture(&[("XEEN.CC", b"stub-contents")]);
    let vfs = VfsLayer::build(fixture.path()).expect("build vfs");

    // contains is case-insensitive.
    assert!(vfs.contains("xeen.cc"));
    assert!(vfs.contains("XEEN.CC"));
    assert!(vfs.contains("Xeen.CC"));
    assert!(vfs.contains("xEEN.cC"));

    // open works regardless of query casing.
    assert!(vfs.open("xeen.cc").is_ok());
    assert!(vfs.open("XEEN.CC").is_ok());
    assert!(vfs.open("Xeen.CC").is_ok());
}

#[test]
fn rename_roundtrip_proves_roadmap_criterion_3() {
    // ROADMAP.md Phase 2 success criterion #3:
    //   "Developer can rename the real XEEN.CC to xeen.cc on disk and the app
    //    still loads it through the VfsLayer shim"
    //
    // Simulate the renamed state: file on disk is LOWERCASE; query is UPPERCASE.
    let fixture = make_fixture(&[("xeen.cc", b"stub-contents-lowercase")]);
    let vfs = VfsLayer::build(fixture.path()).expect("build vfs");

    // Uppercase query finds the lowercase file.
    let mut reader = vfs.open("XEEN.CC").expect("open via uppercase query");
    let mut buf = Vec::new();
    reader.read_to_end(&mut buf).unwrap();
    assert_eq!(buf.as_slice(), b"stub-contents-lowercase");
}

#[test]
fn case_collision_returns_error_with_both_paths() {
    // Linux ext4 / btrfs permit XEEN.CC and xeen.cc side-by-side.
    // Skip on case-insensitive filesystems (macOS default, Windows).
    // Detect by attempting to create both files; if only one exists afterward,
    // the FS collapsed them.
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("XEEN.CC"), b"upper").unwrap();
    let created_lower = fs::write(dir.path().join("xeen.cc"), b"lower").is_ok();
    let upper_still_exists = dir.path().join("XEEN.CC").exists();
    let lower_exists = dir.path().join("xeen.cc").exists();
    if !(created_lower && upper_still_exists && lower_exists) {
        eprintln!(
            "skipping: filesystem at {:?} is case-insensitive",
            dir.path()
        );
        return;
    }
    // On ext4/btrfs, check their distinct inode to really prove they're separate.
    let upper_meta = fs::metadata(dir.path().join("XEEN.CC")).unwrap();
    let lower_meta = fs::metadata(dir.path().join("xeen.cc")).unwrap();
    if upper_meta.len() == lower_meta.len() && upper_meta.len() != 5 {
        // Both files ended up at the same length but not what we wrote — FS coalesced.
        eprintln!("skipping: filesystem coalesced the two cases");
        return;
    }

    let err = VfsLayer::build(dir.path()).expect_err("must detect collision");
    match err {
        VfsError::CaseCollision { key, first, second } => {
            assert_eq!(key, "xeen.cc");
            // Both paths must point inside the tempdir.
            assert!(first.starts_with(dir.path()));
            assert!(second.starts_with(dir.path()));
            assert_ne!(first, second);
        }
        other => panic!("expected CaseCollision, got {other:?}"),
    }
}

#[test]
fn unknown_name_returns_notfound() {
    let fixture = make_fixture(&[("XEEN.CC", b"data")]);
    let vfs = VfsLayer::build(fixture.path()).unwrap();

    let err = vfs.open("DARK.CC").expect_err("DARK.CC not in fixture");
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn path_traversal_rejected_before_filesystem_access() {
    let fixture = make_fixture(&[("XEEN.CC", b"data")]);
    let vfs = VfsLayer::build(fixture.path()).unwrap();

    let err = vfs
        .open("../etc/passwd")
        .expect_err("traversal must reject");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);

    let err2 = vfs.open("..").expect_err("bare .. must reject");
    assert_eq!(err2.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn subpath_rejected_flat_root_only() {
    let fixture = make_fixture(&[("XEEN.CC", b"data")]);
    let vfs = VfsLayer::build(fixture.path()).unwrap();

    let err = vfs
        .open("MUSIC/INTRO.VOC")
        .expect_err("subpath must reject");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);

    assert!(!vfs.contains("MUSIC/INTRO.VOC"));
}

#[test]
fn open_returns_read_plus_seek_reader() {
    // Proves the returned Cursor<Arc<[u8]>> satisfies CcArchive::from_reader's
    // Read + Seek bound without actually depending on wox-archive.
    let fixture = make_fixture(&[("XEEN.CC", b"0123456789abcdef")]);
    let vfs = VfsLayer::build(fixture.path()).unwrap();

    let mut reader = vfs.open("xeen.cc").unwrap();

    // Read.
    let mut buf = [0u8; 4];
    reader.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"0123");

    // Seek.
    let pos = reader.seek(SeekFrom::End(-4)).unwrap();
    assert_eq!(pos, 12);
    reader.read_exact(&mut buf).unwrap();
    assert_eq!(&buf, b"cdef");
}

#[test]
fn install_root_returns_original_path() {
    let fixture = make_fixture(&[("XEEN.CC", b"data")]);
    let vfs = VfsLayer::build(fixture.path()).unwrap();
    assert_eq!(vfs.install_root(), fixture.path());
}

#[test]
fn non_file_entries_ignored() {
    let fixture = make_fixture(&[("XEEN.CC", b"data")]);
    fs::create_dir(fixture.path().join("MUSIC")).unwrap();
    let vfs = VfsLayer::build(fixture.path()).expect("must tolerate subdirs");

    assert!(vfs.contains("XEEN.CC"));
    // The `MUSIC` subdir is not a file, so it's not indexed.
    assert!(!vfs.contains("MUSIC"));
}

#[test]
fn empty_directory_builds_successfully() {
    let dir = tempfile::tempdir().unwrap();
    let vfs = VfsLayer::build(dir.path()).expect("empty dir is valid");
    assert!(!vfs.contains("xeen.cc"));
    assert!(vfs.open("xeen.cc").is_err());
}

#[test]
fn nonexistent_directory_returns_io_error() {
    // The caller passes a path that doesn't exist — we surface it as VfsError::Io.
    let bogus = std::path::PathBuf::from("/nonexistent/path/that/should/not/exist/12345");
    let err = VfsLayer::build(&bogus).expect_err("must error");
    assert!(
        matches!(err, VfsError::Io(_)),
        "expected Io variant, got {err:?}"
    );
}
