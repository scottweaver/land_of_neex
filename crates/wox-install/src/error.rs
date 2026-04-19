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

/// Errors raised by install detection / resolution / validation.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("VFS error while validating install: {0}")]
    Vfs(#[from] VfsError),

    #[error(
        "No World of Xeen installation found.\n\n\
         Tried these paths:\n{tried}\n\n\
         Point Land of Neex at your install via one of:\n  \
         --wox-path <DIR>                       (CLI flag)\n  \
         WOX_PATH=<DIR> land-of-neex            (environment variable)\n  \
         [wox].path = \"<DIR>\" in config.toml  ({config_path})\n"
    )]
    NotFound {
        tried: String,
        config_path: String,
    },

    #[error(
        "Install at {path:?} exists but is missing {missing}.\n\
         Both XEEN.CC and DARK.CC must be present (case-insensitive)."
    )]
    IncompleteInstall {
        path: PathBuf,
        /// The missing filename, e.g. "DARK.CC".
        missing: String,
    },

    #[error(
        "Override path (from {label}) is invalid: {path:?}.\n\
         Check the path exists and points at a directory containing XEEN.CC + DARK.CC."
    )]
    OverrideInvalid {
        /// One of "CLI", "environment", "config".
        label: String,
        path: PathBuf,
    },

    #[error("Failed to parse config file {path:?}: {source}")]
    ConfigParse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vfs_error_implements_std_error() {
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
        assert!(msg.contains("/tmp/XEEN.CC") || msg.contains("XEEN.CC"));
    }

    #[test]
    fn not_found_message_mentions_all_three_overrides() {
        let err = InstallError::NotFound {
            tried: "  /tmp/a\n  /tmp/b".into(),
            config_path: "/home/user/.config/land-of-neex/config.toml".into(),
        };
        let msg = format!("{err}");
        assert!(msg.contains("--wox-path"), "missing CLI hint: {msg}");
        assert!(msg.contains("WOX_PATH"), "missing env hint: {msg}");
        assert!(msg.contains("config.toml"), "missing config hint: {msg}");
        assert!(msg.contains("/home/user/.config/land-of-neex/config.toml"));
    }

    #[test]
    fn incomplete_install_message_names_missing_file() {
        let err = InstallError::IncompleteInstall {
            path: PathBuf::from("/home/u/Games/WoX"),
            missing: "DARK.CC".into(),
        };
        let msg = format!("{err}");
        assert!(msg.contains("DARK.CC"));
        assert!(msg.contains("/home/u/Games/WoX"));
    }
}
