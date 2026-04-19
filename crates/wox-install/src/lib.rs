//! Detect and validate a World of Xeen install (GOG/CD/user override) — Bevy-free.
//!
//! ## Wave-1 scope (Plan 02-02)
//!
//! This plan delivers the **VFS shim** — the single allowlisted file doing raw
//! `std::fs` I/O in the `wox-*` crate family (per Plan 02-04 CI grep rule).
//! The VFS is built from a pre-resolved install root path (hardcoded as `./WoX/`
//! in Wave 1 per D-02) and exposes case-insensitive flat-root filename lookup.
//!
//! Public surface: [`VfsLayer`], [`VfsError`], [`InstallError`].
//!
//! ## Wave-2 scope (Plan 02-03, not yet implemented)
//!
//! Plan 02-03 adds `detect`, `resolve`, `validate` modules that build the
//! precedence chain (CLI > env > config > auto-scan) and feed the resolved
//! path into `VfsLayer::build`.

mod error;
pub mod vfs;

pub use error::{InstallError, VfsError};
pub use vfs::VfsLayer;
