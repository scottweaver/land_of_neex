//! TOC rolling add-and-rotate cipher.
//!
//! Spec source: [Xeen Wiki CC_File_Format](https://xeen.fandom.com/wiki/CC_File_Format).
//!
//! # Algorithm
//!
//! The TOC region (bytes at offset `0x0002` through `0x0002 + 8 * file_count - 1`
//! of a `.CC` archive) is encrypted byte-by-byte with a counter-based cipher:
//!
//! ```text
//! ah := 0xAC
//! for each byte b:
//!     plaintext = rotate_left(b, 2) + ah      // decrypt
//!     ciphertext = rotate_right(b - ah, 2)    // encrypt (inverse)
//!     ah := ah + 0x67  (wrapping u8)
//! ```
//!
//! **Critical (Landmine 1):** the counter `ah` is a SINGLE CONTINUOUS WALK across
//! the full TOC — do NOT reset it per-entry. Call [`decrypt_toc_inplace`] once on
//! the entire TOC slice.

/// Decrypt a TOC region in-place.
///
/// `raw` must be exactly `8 * file_count` bytes (the TOC payload, header byte
/// `u16 file_count` NOT included). After this call, each 8-byte chunk is a
/// plaintext [`TocEntry`]-shaped record.
pub fn decrypt_toc_inplace(raw: &mut [u8]) {
    let mut ah: u8 = 0xAC;
    for b in raw.iter_mut() {
        // rotate_left(2) on u8 == (b << 2) | (b >> 6). Spec-guaranteed equivalent.
        *b = b.rotate_left(2).wrapping_add(ah);
        ah = ah.wrapping_add(0x67);
    }
}

/// Encrypt a TOC region in-place — inverse of [`decrypt_toc_inplace`].
///
/// Unconditional `pub` (not feature-gated) because
/// `wox_archive::test_support::build_synthetic_cc` consumes it and
/// `test_support` is an unconditional `#[doc(hidden)] pub mod` (see lib.rs).
/// In practice this function is only meaningful for building synthetic
/// fixtures in test code.
pub fn encrypt_toc_inplace(raw: &mut [u8]) {
    let mut ah: u8 = 0xAC;
    for b in raw.iter_mut() {
        *b = b.wrapping_sub(ah).rotate_right(2);
        ah = ah.wrapping_add(0x67);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_eight_bytes() {
        let mut data = [0x00u8, 0xFF, 0x42, 0xAA, 0x55, 0x01, 0x80, 0x7F];
        let original = data;
        encrypt_toc_inplace(&mut data);
        decrypt_toc_inplace(&mut data);
        assert_eq!(data, original);
    }

    #[test]
    fn round_trip_24_bytes_three_entries() {
        // Landmine 1 guard: counter must survive 24 bytes (3 TOC entries).
        let mut data = [0u8; 24];
        for (i, b) in data.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(13).wrapping_add(7);
        }
        let original = data;
        encrypt_toc_inplace(&mut data);
        decrypt_toc_inplace(&mut data);
        assert_eq!(data, original, "counter drift across 3 TOC entries");
    }

    #[test]
    fn decrypt_three_zeros_spec_vector() {
        // Plain zeros encrypted with the cipher:
        // Actually: we decrypt three zero bytes and record the result (since the
        // cipher is deterministic, this locks the pseudocode in place).
        //
        //   b=0, ah=0xAC → 0.rotate_left(2) = 0; 0 + 0xAC = 0xAC; ah → 0x13
        //   b=0, ah=0x13 → 0; 0 + 0x13 = 0x13; ah → 0x7A
        //   b=0, ah=0x7A → 0; 0 + 0x7A = 0x7A
        let mut data = [0u8, 0, 0];
        decrypt_toc_inplace(&mut data);
        assert_eq!(data, [0xAC, 0x13, 0x7A]);
    }

    #[test]
    fn empty_input_noop() {
        let mut data: [u8; 0] = [];
        decrypt_toc_inplace(&mut data);
        encrypt_toc_inplace(&mut data);
        // Success = no panic.
    }

    #[test]
    fn encrypt_decrypt_inverses_on_ff() {
        let mut data = [0xFFu8; 16];
        let original = data;
        encrypt_toc_inplace(&mut data);
        decrypt_toc_inplace(&mut data);
        assert_eq!(data, original);
    }
}
