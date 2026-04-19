//! Case-insensitive flat-root VFS shim over a WoX install directory.
//!
//! This module is **the single file in `crates/wox-*/src/**/*.rs` allowed to
//! call `std::fs::*`** — Plan 02-04's CI grep rule has `crates/wox-install/src/vfs.rs`
//! as its sole allowlist entry. Any other module in the `wox-*` family that
//! needs to read a WoX asset MUST go through `VfsLayer`.
//!
//! ## Design
//!
//! * Scope per D-07: **flat root filenames only**. Wave-1 scope is just `XEEN.CC`,
//!   `DARK.CC`, `INTRO.CC` at the install root. Subdirectories like `MUSIC/`
//!   are deferred to whatever later phase needs them.
//! * Case handling: the on-disk filename is stored verbatim (preserving
//!   casing); the HashMap key is lowercased. Both halves of a collision are
//!   reported by [`VfsError::CaseCollision`] (Landmine 4 mitigation).
//! * Storage: each `open()` call re-reads the file into an `Arc<[u8]>` and
//!   returns a `Cursor`. Chosen per Claude's Discretion (D-07 Claude choice):
//!   `Arc<[u8]>` is cheap to clone for future multi-reader scenarios, is
//!   `Send + Sync` for future async, avoids the premature optimization of
//!   mmap. XEEN.CC is ~15 MiB; a full read is trivial.
//! * Lifecycle: built once at startup; never re-scanned. Stale results on
//!   mid-run install changes are acceptable for v1 (per D-07 / §5.3).

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::error::VfsError;

/// Case-insensitive flat-root lookup over an install directory.
#[derive(Debug)]
pub struct VfsLayer {
    install_root: PathBuf,
    /// Lowercase name → actual on-disk `PathBuf`. Flat: root direct children only.
    index: HashMap<String, PathBuf>,
}

impl VfsLayer {
    /// Build a VFS by scanning the given install root directory's direct children.
    ///
    /// Returns [`VfsError::CaseCollision`] if two files in the root normalize to
    /// the same lowercase name.
    ///
    /// Returns [`VfsError::NonUtf8Filename`] if any file's name is not valid
    /// UTF-8 (WoX filenames are 8.3 ASCII — anything else is a sign the path
    /// points at the wrong directory).
    pub fn build(install_root: impl AsRef<Path>) -> Result<Self, VfsError> {
        let install_root = install_root.as_ref().to_path_buf();
        let mut index: HashMap<String, PathBuf> = HashMap::new();

        for entry in std::fs::read_dir(&install_root)? {
            let entry = entry?;
            // Skip non-files (directories, symlinks — subdir handling is deferred).
            if !entry.file_type()?.is_file() {
                continue;
            }
            let file_name_os = entry.file_name();
            let name = file_name_os
                .to_str()
                .map(|s| s.to_owned())
                .ok_or_else(|| VfsError::NonUtf8Filename(file_name_os.clone()))?;
            let lower = name.to_ascii_lowercase();
            let this_path = entry.path();
            if let Some(existing) = index.insert(lower.clone(), this_path.clone()) {
                // Report BOTH paths, not first-wins (Landmine 4).
                return Err(VfsError::CaseCollision {
                    key: lower,
                    first: existing,
                    second: this_path,
                });
            }
        }

        Ok(Self {
            install_root,
            index,
        })
    }

    /// Open a file by flat root-level name.
    ///
    /// * Case-insensitive: `"xeen.cc"`, `"XEEN.CC"`, `"Xeen.CC"` all resolve
    ///   to the same entry.
    /// * Flat-only (D-07): names containing `/`, `\\`, or `..` are rejected as
    ///   [`VfsError::InvalidName`] before any filesystem access. No subpath
    ///   traversal, no escape from the install root.
    ///
    /// The returned `Cursor<Arc<[u8]>>` satisfies `Read + Seek`, which is
    /// exactly the bound `CcArchive::from_reader` requires.
    pub fn open(&self, name: &str) -> io::Result<io::Cursor<Arc<[u8]>>> {
        validate_name(name).map_err(vfs_err_to_io)?;

        let key = name.to_ascii_lowercase();
        let path = self.index.get(&key).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "VFS: {name:?} not found in install root {:?}",
                    self.install_root
                ),
            )
        })?;
        let bytes = std::fs::read(path)?;
        Ok(io::Cursor::new(Arc::<[u8]>::from(bytes)))
    }

    /// Check whether `name` resolves to some file in the install root.
    ///
    /// Case-insensitive; used by install validation (Plan 02-03 validate.rs)
    /// to check for the required `XEEN.CC` + `DARK.CC` pair without reading them.
    pub fn contains(&self, name: &str) -> bool {
        if validate_name(name).is_err() {
            return false;
        }
        self.index.contains_key(&name.to_ascii_lowercase())
    }

    /// The install root this VFS was built from.
    pub fn install_root(&self) -> &Path {
        &self.install_root
    }
}

/// Reject flat-scope violations before touching the filesystem.
///
/// Defense-in-depth: because `open` reads via `self.index.get()` (a string-keyed
/// HashMap lookup), a name like `"../../../etc/passwd"` would never match an
/// entry anyway (it would just return NotFound). But rejecting it explicitly at
/// the VFS boundary makes the policy loud in error messages and stops any
/// future refactor that might inadvertently concatenate paths.
fn validate_name(name: &str) -> Result<(), VfsError> {
    if name.is_empty() {
        return Err(VfsError::InvalidName {
            name: name.to_owned(),
            reason: "name is empty",
        });
    }
    if name.contains('/') || name.contains('\\') {
        return Err(VfsError::InvalidName {
            name: name.to_owned(),
            reason: "name contains path separator; VFS is flat-root-only (D-07)",
        });
    }
    if name.contains("..") {
        return Err(VfsError::InvalidName {
            name: name.to_owned(),
            reason: "name contains parent-traversal segment",
        });
    }
    if name.starts_with('.') {
        return Err(VfsError::InvalidName {
            name: name.to_owned(),
            reason: "name starts with dot; hidden files not supported",
        });
    }
    Ok(())
}

fn vfs_err_to_io(err: VfsError) -> io::Error {
    match err {
        VfsError::Io(io_err) => io_err,
        other => io::Error::new(io::ErrorKind::InvalidInput, other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_name_rejects_empty() {
        assert!(validate_name("").is_err());
    }

    #[test]
    fn validate_name_rejects_slash() {
        assert!(validate_name("MUSIC/INTRO.VOC").is_err());
        assert!(validate_name("foo\\bar").is_err());
    }

    #[test]
    fn validate_name_rejects_dotdot() {
        assert!(validate_name("..").is_err());
        assert!(validate_name("..XEEN.CC").is_err());
        assert!(validate_name("XEEN..CC").is_err());
    }

    #[test]
    fn validate_name_rejects_leading_dot() {
        assert!(validate_name(".bashrc").is_err());
    }

    #[test]
    fn validate_name_accepts_standard_names() {
        assert!(validate_name("XEEN.CC").is_ok());
        assert!(validate_name("xeen.cc").is_ok());
        assert!(validate_name("MAZE0001.DAT").is_ok());
        assert!(validate_name("PAL.000").is_ok());
    }
}
