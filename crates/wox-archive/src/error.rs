//! Typed errors for [`CcArchive`](crate::CcArchive) operations.
//!
//! Consumers at the boundary (binary crates) use `anyhow::Result` to surface
//! these with user-facing context; library crates propagate the typed enum.

use std::io;

#[derive(Debug, thiserror::Error)]
pub enum CcArchiveError {
    #[error("I/O error while reading CC archive: {0}")]
    Io(#[from] io::Error),

    #[error(
        "archive declares {count} entries but file is only {file_size} bytes long \
         (needs at least {needed} bytes for header + TOC)"
    )]
    ImplausibleEntryCount {
        count: u16,
        file_size: u64,
        needed: u64,
    },

    #[error("TOC hash collision on u16 {hash:#06x} — two entries share the same filename hash")]
    TocHashCollision { hash: u16 },

    #[error("entry references file offset {offset:#010x} which is before the payload region")]
    OffsetBeforePayloadRegion { offset: u32 },

    #[error(
        "entry at offset={offset:#010x} length={length} extends beyond archive bounds \
         (payload region is {payload_len} bytes)"
    )]
    EntryOutOfBounds {
        offset: u32,
        length: u16,
        payload_len: usize,
    },
}
