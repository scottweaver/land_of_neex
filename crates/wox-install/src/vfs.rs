//! Case-insensitive flat-root VFS shim — implementation pending Task 2.
//! This stub exists so lib.rs compiles during Task 1 verification.

use std::path::PathBuf;

/// Case-insensitive flat-root lookup over an install directory.
/// Full implementation in Task 2.
pub struct VfsLayer {
    _install_root: PathBuf,
}
