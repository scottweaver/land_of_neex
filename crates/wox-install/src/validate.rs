//! Install validation — both XEEN.CC + DARK.CC required per INST-03.

use crate::error::InstallError;
use crate::vfs::VfsLayer;

/// Validate that an install directory (indexed via [`VfsLayer`]) contains both
/// `XEEN.CC` and `DARK.CC` (case-insensitive via the VFS lowercase index).
///
/// Returns [`InstallError::IncompleteInstall`] naming the first missing file
/// if either is absent. Returns `Ok(())` if both are present.
///
/// Does NOT read the files or check their contents — just presence. Actual
/// parsing happens later when `CcArchive::from_reader` consumes them.
pub fn validate_install(vfs: &VfsLayer) -> Result<(), InstallError> {
    const REQUIRED: &[&str] = &["xeen.cc", "dark.cc"];
    for required in REQUIRED {
        if !vfs.contains(required) {
            return Err(InstallError::IncompleteInstall {
                path: vfs.install_root().to_path_buf(),
                missing: required.to_ascii_uppercase(),
            });
        }
    }
    Ok(())
}
