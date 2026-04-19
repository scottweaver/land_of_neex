//! Detect and validate a World of Xeen install (GOG/CD/user override) — Bevy-free.
//!
//! Public surface:
//! * [`VfsLayer`] + [`VfsError`] — case-insensitive flat-root VFS shim (Plan 02-02).
//! * [`auto_scan_linux`] + [`first_valid_install`] — Linux install path auto-detection.
//! * [`resolve_install`] + [`ResolvedInstall`] + [`InstallSource`] — CLI/env/config/scan
//!   precedence resolver (INST-02).
//! * [`validate_install`] — XEEN.CC + DARK.CC presence gate (INST-03).
//! * [`InstallError`] — typed errors spanning detection, resolution, validation.
//!
//! [`auto_scan_linux`]: detect::auto_scan_linux
//! [`first_valid_install`]: detect::first_valid_install
//! [`resolve_install`]: resolve::resolve_install
//! [`ResolvedInstall`]: resolve::ResolvedInstall
//! [`InstallSource`]: resolve::InstallSource
//! [`validate_install`]: validate::validate_install

pub mod detect;
mod error;
pub mod resolve;
pub mod validate;
pub mod vfs;

pub use error::{InstallError, VfsError};
pub use resolve::{InstallSource, ResolvedInstall};
pub use vfs::VfsLayer;
