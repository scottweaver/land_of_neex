//! WoX 16-bit rotate-right-7 + add filename hash.
//!
//! Algorithm per [Xeen Wiki CC_File_Format](https://xeen.fandom.com/wiki/CC_File_Format):
//!
//! ```text
//! h = (h & 0x007F) << 9 | (h & 0xFF80) >> 7   // rotate right 7 on u16
//! h += byte
//! ```
//!
//! `u16::rotate_right(7)` is spec-guaranteed equivalent to the bit pattern above.
//! Case convention is locked by the hash-case spike at
//! `crates/wox-archive/tests/case_convention.rs` (env-gated on `LON_RUN_GOLDEN=1`).
//!
//! ## Case convention (spike result)
//!
//! Empirically verified by `tests/case_convention.rs::upper_or_lower_matches_toc`:
//! WoX XEEN.CC stores filename hashes of <unverified-pending-golden-env> filenames.
//! `CcArchive::entry()` applies `str::to_ascii_lowercase()` before calling
//! `filename_hash` (D-06 default; spike will confirm or flip to uppercase).

/// Hash a filename's raw bytes to a u16 via WoX's rotate-right-7 + add scheme.
///
/// Case-sensitive: hashing `"XEEN"` and `"xeen"` produce different values.
/// Callers needing case-insensitive lookup should pre-process the input
/// (see `CcArchive::entry` — uses whichever case convention the spike confirms).
pub fn filename_hash(name: &[u8]) -> u16 {
    let mut h: u16 = 0;
    for &b in name {
        h = h.rotate_right(7);
        h = h.wrapping_add(b as u16);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        assert_eq!(filename_hash(b""), 0);
    }

    #[test]
    fn single_byte_uppercase_a() {
        // h = 0; rotate_right(7) = 0; + 0x41 = 0x0041
        assert_eq!(filename_hash(b"A"), 0x0041);
    }

    #[test]
    fn two_bytes_ab() {
        // iter 1: 0x0041; iter 2: 0x0041.rotate_right(7) = 0x8200; + 0x42 = 0x8242
        assert_eq!(filename_hash(b"AB"), 0x8242);
    }

    #[test]
    fn case_sensitive() {
        assert_ne!(
            filename_hash(b"PAL.000"),
            filename_hash(b"pal.000"),
            "rotate-and-add hash is case-sensitive (DOS-era bytes differ by 0x20)"
        );
    }
}
