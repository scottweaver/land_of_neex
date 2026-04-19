//! Integration tests for auto-detection (INST-01).

use std::path::{Path, PathBuf};

use tempfile::tempdir;
use wox_install::detect::{auto_scan_linux, first_valid_install};
use wox_install::{validate::validate_install, InstallError, VfsError, VfsLayer};

#[test]
fn auto_scan_returns_ordered_candidate_list() {
    let paths = auto_scan_linux();
    assert!(!paths.is_empty(), "must include at least ./WoX");
    // Last entry is always the local fallback, regardless of HOME presence.
    assert_eq!(paths.last().unwrap(), &PathBuf::from("./WoX"));
}

#[test]
fn first_valid_install_detects_tempdir_install() {
    // Build two tempdirs — one empty, one with XEEN.CC + DARK.CC. first_valid_install
    // should pick the second one regardless of order.
    let empty = tempdir().unwrap();
    let full = tempdir().unwrap();
    std::fs::write(full.path().join("XEEN.CC"), b"").unwrap();
    std::fs::write(full.path().join("DARK.CC"), b"").unwrap();

    let candidates = vec![empty.path().to_path_buf(), full.path().to_path_buf()];

    let probe = |path: &Path| -> Result<(), InstallError> {
        let vfs = VfsLayer::build(path)?;
        validate_install(&vfs)
    };

    let resolved = first_valid_install(&candidates, probe);
    assert_eq!(resolved.as_deref(), Some(full.path()));
}

#[test]
fn first_valid_install_skips_invalid_candidates() {
    // 3 tempdirs: empty, partial (XEEN only), full. Detection should skip the
    // first two and land on the third.
    let empty = tempdir().unwrap();
    let partial = tempdir().unwrap();
    std::fs::write(partial.path().join("XEEN.CC"), b"").unwrap();
    let full = tempdir().unwrap();
    std::fs::write(full.path().join("XEEN.CC"), b"").unwrap();
    std::fs::write(full.path().join("DARK.CC"), b"").unwrap();

    let candidates = vec![
        empty.path().to_path_buf(),
        partial.path().to_path_buf(),
        full.path().to_path_buf(),
    ];
    let probe = |path: &Path| -> Result<(), InstallError> {
        let vfs = VfsLayer::build(path)?;
        validate_install(&vfs)
    };

    let resolved = first_valid_install(&candidates, probe);
    assert_eq!(resolved.as_deref(), Some(full.path()));
}

#[test]
fn first_valid_install_returns_none_when_all_invalid() {
    let empty1 = tempdir().unwrap();
    let empty2 = tempdir().unwrap();

    let candidates = vec![empty1.path().to_path_buf(), empty2.path().to_path_buf()];
    let probe = |path: &Path| -> Result<(), InstallError> {
        let vfs = VfsLayer::build(path)?;
        validate_install(&vfs)
    };

    assert!(first_valid_install(&candidates, probe).is_none());
}

#[test]
fn nonexistent_candidate_surfaces_as_io_err_via_probe() {
    let probe = |path: &Path| -> Result<(), InstallError> {
        let vfs = VfsLayer::build(path)?;
        validate_install(&vfs)
    };
    let bogus = PathBuf::from("/nonexistent/absolutely/not/here/12345");
    let err = probe(&bogus).expect_err("must fail");
    // Either Vfs(Io(...)) or IncompleteInstall — both are valid "not a valid install".
    assert!(matches!(err, InstallError::Vfs(VfsError::Io(_))));
}
