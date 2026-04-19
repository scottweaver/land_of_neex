//! Parse .CC archive files (TOC decryption, payload XOR, 16-bit filename hash) — Bevy-free.
//!
//! Public surface: [`CcArchive`], [`CcArchiveError`]. Internal decoder modules
//! (`hash`, `toc`, `payload`) are independently unit-tested per Phase 2 D-08.

pub mod hash;
pub mod toc;
pub mod payload;
mod archive;
mod error;

pub use archive::CcArchive;
pub use error::CcArchiveError;

/// Synthetic-fixture builders for integration tests. Hidden from public rustdoc
/// but always compiled — this removes the need for a `test-support` Cargo
/// feature or a dev-dep self-reference hack to make it visible to
/// `tests/*.rs` files.
#[doc(hidden)]
pub mod test_support;
