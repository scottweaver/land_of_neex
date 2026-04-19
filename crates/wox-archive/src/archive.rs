//! Public `CcArchive` type — parses a WoX `.CC` archive into a hash-indexed
//! directory plus a lazy-decrypted payload region.
//!
//! Decision log: D-03 (from_reader), D-04 (Vec<u8> eager-decrypt), D-05 (TOC
//! eagerly decrypted on construction), D-06 (entry lowercases before hashing —
//! see tests/case_convention.rs for empirical verification), D-15
//! (unknown name → Ok(None), not Err).
//!
//! TODO(v1.1+): parametrize for INTRO.CC / save-game CC encryption variants
//! (`ArchiveKind` enum). Wave 1 targets XEEN.CC + DARK.CC only per D-09.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

use crate::error::CcArchiveError;
use crate::hash::filename_hash;
use crate::payload::decrypt_payload_inplace;
use crate::toc::decrypt_toc_inplace;

/// Size in bytes of a single raw TOC entry on disk.
pub(crate) const TOC_ENTRY_LEN: usize = 8;

/// Size in bytes of the unencrypted u16 file_count header.
pub(crate) const HEADER_LEN: u64 = 2;

#[derive(Copy, Clone, Debug)]
pub(crate) struct TocEntry {
    pub filename_hash: u16,
    /// Absolute byte offset within the original archive (u24 widened to u32).
    pub offset: u32,
    /// Payload length in bytes. u16 → per-file 64 KiB hard cap.
    pub length: u16,
}

/// A parsed `.CC` archive.
///
/// Construction eagerly decrypts the TOC and buffers the payload region (still
/// 0x35-XORed) into a shared [`Arc<[u8]>`]. Individual entries are decrypted
/// on demand via [`CcArchive::entry`].
#[derive(Debug)]
pub struct CcArchive {
    /// Decrypted TOC, hash-keyed for O(1) lookup.
    by_hash: HashMap<u16, TocEntry>,
    /// Raw (still-XORed) payload region bytes. Cheap to share via Arc.
    payload_region: Arc<[u8]>,
    /// Offset at which `payload_region` begins in the original archive.
    payload_base: u64,
}

impl CcArchive {
    /// Parse a `.CC` archive from any reader supporting [`Read`] + [`Seek`].
    ///
    /// The reader is consumed to EOF. For large archives (~15 MiB max per
    /// 24-bit offset cap) this is a single ~15 MiB read into a buffer.
    pub fn from_reader<R: Read + Seek>(mut reader: R) -> Result<Self, CcArchiveError> {
        // Measure file size by seeking to end.
        let file_size = reader.seek(SeekFrom::End(0))?;
        reader.seek(SeekFrom::Start(0))?;

        // Read unencrypted u16 LE file_count header.
        let mut header_buf = [0u8; 2];
        reader.read_exact(&mut header_buf)?;
        let file_count = u16::from_le_bytes(header_buf);

        // Sanity-check: TOC alone must not exceed file size.
        let toc_len = (file_count as u64) * (TOC_ENTRY_LEN as u64);
        let needed = HEADER_LEN + toc_len;
        if needed > file_size {
            return Err(CcArchiveError::ImplausibleEntryCount {
                count: file_count,
                file_size,
                needed,
            });
        }

        // Read + decrypt the TOC region.
        let mut toc_bytes = vec![0u8; toc_len as usize];
        reader.read_exact(&mut toc_bytes)?;
        decrypt_toc_inplace(&mut toc_bytes);

        // Parse TOC entries + build hash → entry map, detecting collisions.
        let mut by_hash: HashMap<u16, TocEntry> = HashMap::with_capacity(file_count as usize);
        for chunk in toc_bytes.chunks_exact(TOC_ENTRY_LEN) {
            let entry = TocEntry {
                filename_hash: u16::from_le_bytes([chunk[0], chunk[1]]),
                // u24 LE offset: read 3 bytes, pad high byte with 0.
                offset: u32::from_le_bytes([chunk[2], chunk[3], chunk[4], 0]),
                length: u16::from_le_bytes([chunk[5], chunk[6]]),
                // chunk[7] is the padding byte; spec says "should be zero" but
                // we do NOT rely on it — just discard.
            };
            if by_hash.insert(entry.filename_hash, entry).is_some() {
                return Err(CcArchiveError::TocHashCollision {
                    hash: entry.filename_hash,
                });
            }
        }

        // Read the remaining bytes (payload region) into an Arc<[u8]>.
        let payload_base = HEADER_LEN + toc_len;
        let mut payload_bytes: Vec<u8> = Vec::with_capacity((file_size - payload_base) as usize);
        reader.read_to_end(&mut payload_bytes)?;

        Ok(Self {
            by_hash,
            payload_region: Arc::<[u8]>::from(payload_bytes),
            payload_base,
        })
    }

    /// Look up an entry by filename and return its decrypted payload.
    ///
    /// Returns `Ok(None)` if no entry with the given name (case-insensitive)
    /// exists in this archive. Returns `Err(...)` if the entry is present but
    /// its TOC offset/length reference invalid archive bytes.
    ///
    /// Case handling: the name is normalized before hashing using the convention
    /// locked by `tests/case_convention.rs::upper_or_lower_matches_toc`. D-06
    /// default is lowercase; if the spike proves uppercase required, flip the
    /// two `to_ascii_lowercase()` call sites to `to_ascii_uppercase()` below.
    pub fn entry(&self, name: &str) -> Result<Option<Vec<u8>>, CcArchiveError> {
        // D-06: canonicalize casing before hashing. Adjust to_ascii_uppercase()
        // instead if Task 1 spike verified uppercase convention.
        let canonical = name.to_ascii_lowercase();
        let hash = filename_hash(canonical.as_bytes());
        let Some(entry) = self.by_hash.get(&hash) else {
            return Ok(None);
        };

        // Convert absolute offset to payload-region-relative offset.
        let rel_start = (entry.offset as u64)
            .checked_sub(self.payload_base)
            .ok_or(CcArchiveError::OffsetBeforePayloadRegion {
                offset: entry.offset,
            })? as usize;
        let rel_end = rel_start + entry.length as usize;

        let slice = self
            .payload_region
            .get(rel_start..rel_end)
            .ok_or(CcArchiveError::EntryOutOfBounds {
                offset: entry.offset,
                length: entry.length,
                payload_len: self.payload_region.len(),
            })?;

        // Decrypt into a fresh Vec (D-04: Vec<u8> eager-decrypt).
        let mut buf = slice.to_vec();
        decrypt_payload_inplace(&mut buf);
        Ok(Some(buf))
    }

    /// Number of entries declared by this archive's TOC.
    pub fn entry_count(&self) -> usize {
        self.by_hash.len()
    }
}

// TODO(v1.1): layer behind ArchiveSource trait for mod overlay semantics
// (Pitfall 10 — consumer-site breadcrumb; v1 ships single CcArchive).

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implausible_count_errors() {
        // A 3-byte "file" claiming 1000 entries is nonsense.
        let bogus: &[u8] = &[0xE8, 0x03, 0x00]; // u16 1000 + 1 stray byte
        let err = CcArchive::from_reader(std::io::Cursor::new(bogus)).unwrap_err();
        assert!(matches!(
            err,
            CcArchiveError::ImplausibleEntryCount { count: 1000, .. }
        ));
    }
}
