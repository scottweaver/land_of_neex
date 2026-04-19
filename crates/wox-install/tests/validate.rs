//! Integration tests for install validation (INST-03).

use std::fs;
use tempfile::tempdir;
use wox_install::{validate::validate_install, InstallError, VfsLayer};

fn make_install(entries: &[&str]) -> tempfile::TempDir {
    let dir = tempdir().unwrap();
    for name in entries {
        fs::write(dir.path().join(name), b"").unwrap();
    }
    dir
}

#[test]
fn complete_install_validates_ok() {
    let dir = make_install(&["XEEN.CC", "DARK.CC"]);
    let vfs = VfsLayer::build(dir.path()).unwrap();
    validate_install(&vfs).expect("both files present");
}

#[test]
fn complete_install_case_variations_all_validate() {
    // Test every combination of casing on both filenames — VFS should
    // normalize case per Plan 02-02.
    let cases = [
        ("XEEN.CC", "DARK.CC"),
        ("xeen.cc", "dark.cc"),
        ("Xeen.CC", "Dark.CC"),
        ("XEEN.cc", "dark.CC"),
    ];
    for (xeen_name, dark_name) in cases {
        let dir = make_install(&[xeen_name, dark_name]);
        let vfs = VfsLayer::build(dir.path()).unwrap();
        validate_install(&vfs).unwrap_or_else(|e| {
            panic!("case {xeen_name}+{dark_name} should validate; got {e}")
        });
    }
}

#[test]
fn missing_dark_cc_is_incomplete_install() {
    // Roadmap success criterion #1: deleting DARK.CC causes a clear error.
    let dir = make_install(&["XEEN.CC"]);
    let vfs = VfsLayer::build(dir.path()).unwrap();

    let err = validate_install(&vfs).expect_err("missing DARK.CC must fail");
    match err {
        InstallError::IncompleteInstall { missing, path } => {
            assert_eq!(missing, "DARK.CC");
            assert_eq!(path, dir.path());
        }
        other => panic!("expected IncompleteInstall, got {other:?}"),
    }
}

#[test]
fn missing_xeen_cc_is_incomplete_install() {
    let dir = make_install(&["DARK.CC"]);
    let vfs = VfsLayer::build(dir.path()).unwrap();

    let err = validate_install(&vfs).expect_err("missing XEEN.CC must fail");
    match err {
        InstallError::IncompleteInstall { missing, .. } => {
            assert_eq!(missing, "XEEN.CC");
        }
        other => panic!("expected IncompleteInstall, got {other:?}"),
    }
}

#[test]
fn both_missing_reports_first() {
    // When both are missing, validate_install reports the first-in-order (XEEN.CC
    // per the REQUIRED constant). This is an implementation-detail test to prevent
    // silent reordering.
    let dir = tempdir().unwrap();
    let vfs = VfsLayer::build(dir.path()).unwrap();

    let err = validate_install(&vfs).expect_err("both missing must fail");
    match err {
        InstallError::IncompleteInstall { missing, .. } => {
            assert_eq!(
                missing, "XEEN.CC",
                "first-reported missing file must be XEEN.CC"
            );
        }
        other => panic!("expected IncompleteInstall, got {other:?}"),
    }
}
