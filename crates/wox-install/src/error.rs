//! Typed errors for install detection + VFS operations.
//!
//! Per D-14: per-crate `thiserror` enums; boundary code in `neex-app` uses
//! `anyhow::Result` to surface these to the user via `Display`.

use std::ffi::OsString;
use std::path::PathBuf;

/// Errors raised by [`crate::VfsLayer`] operations.
#[derive(Debug, thiserror::Error)]
pub enum VfsError {
    #[error("I/O error accessing install directory: {0}")]
    Io(#[from] std::io::Error),

    #[error("filename is not valid UTF-8: {0:?}")]
    NonUtf8Filename(OsString),

    #[error(
        "case-insensitive filename collision in install root: \
         {first:?} and {second:?} both normalize to {key:?}"
    )]
    CaseCollision {
        key: String,
        first: PathBuf,
        second: PathBuf,
    },

    #[error("VFS rejected name {name:?}: {reason}")]
    InvalidName {
        name: String,
        reason: &'static str,
    },
}

/// Errors raised by install detection / resolution.
///
/// **Wave-1 skeleton:** only carries a `Vfs` pass-through variant. Plan 02-03
/// (Wave 2) extends this enum with `NotFound`, `IncompleteInstall`, and
/// `OverrideInvalid` variants once auto-scan + precedence resolver land.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("VFS error while validating install: {0}")]
    Vfs(#[from] VfsError),

    // Plan 02-03 additions (Wave 2):
    //
    // #[error(...)] NotFound { tried: String, config_path: String },
    // #[error(...)] IncompleteInstall { path: PathBuf, missing: String },
    // #[error(...)] OverrideInvalid { source: String, path: PathBuf },
    // #[error(...)] ConfigParse { path: PathBuf, source: toml::de::Error },
    //
    // Leaving them unlisted keeps Wave-1 compile surface tight while preserving
    // the enum ABI shape (Plan 02-03 only appends, never removes).
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vfs_error_implements_std_error() {
        // Compile-time proof that VfsError is a well-formed std::error::Error,
        // which thiserror guarantees but worth locking with a test.
        fn assert_is_error<E: std::error::Error>() {}
        assert_is_error::<VfsError>();
        assert_is_error::<InstallError>();
    }

    #[test]
    fn io_error_auto_converts() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "test");
        let vfs_err: VfsError = io_err.into();
        assert!(matches!(vfs_err, VfsError::Io(_)));

        let io_err2 = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "test");
        let vfs_err2: VfsError = io_err2.into();
        let install_err: InstallError = vfs_err2.into();
        assert!(matches!(install_err, InstallError::Vfs(VfsError::Io(_))));
    }

    #[test]
    fn case_collision_display_contains_paths() {
        let err = VfsError::CaseCollision {
            key: "xeen.cc".into(),
            first: PathBuf::from("/tmp/XEEN.CC"),
            second: PathBuf::from("/tmp/xeen.cc"),
        };
        let msg = format!("{err}");
        assert!(msg.contains("xeen.cc"));
        assert!(msg.contains("XEEN.CC") || msg.contains("/tmp/XEEN.CC"));
    }
}
