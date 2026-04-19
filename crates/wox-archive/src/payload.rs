//! Payload fixed-byte XOR decryption.
//!
//! Spec source: [Xeen Wiki CC_File_Format](https://xeen.fandom.com/wiki/CC_File_Format):
//! *"every byte in the data section must be XORed with 0x35 (decimal 53)"*.
//!
//! XOR is self-inverse, so `decrypt_payload_inplace(decrypt_payload_inplace(x)) == x`.
//! No separate encrypt function is provided — it would be the same function.
//!
//! # Scope
//!
//! Applies ONLY to the payload region of `XEEN.CC`, `DARK.CC`, `SWRD.CC`.
//! Does NOT apply to the `u16 file_count` header or the TOC region (those use
//! no encryption and the rolling cipher, respectively).
//!
//! `INTRO.CC` and save-game CC variants are out of v1 scope per D-09 / D-10.

/// The fixed XOR key for WoX game-resource `.CC` payloads.
pub const PAYLOAD_XOR_KEY: u8 = 0x35;

/// Decrypt (or equivalently, encrypt) a payload slice in place.
pub fn decrypt_payload_inplace(payload: &mut [u8]) {
    for b in payload.iter_mut() {
        *b ^= PAYLOAD_XOR_KEY;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_key_is_0x35() {
        assert_eq!(PAYLOAD_XOR_KEY, 0x35);
    }

    #[test]
    fn xor_self_inverse() {
        let mut data = vec![0u8, 1, 2, 3, 0x35, 0xFF, 0xAA, 0x55];
        let original = data.clone();
        decrypt_payload_inplace(&mut data);
        decrypt_payload_inplace(&mut data);
        assert_eq!(data, original);
    }

    #[test]
    fn decrypts_specific_bytes() {
        let mut zero = [0u8];
        decrypt_payload_inplace(&mut zero);
        assert_eq!(zero, [0x35]);

        let mut key = [0x35u8];
        decrypt_payload_inplace(&mut key);
        assert_eq!(key, [0x00]);

        let mut ff = [0xFFu8];
        decrypt_payload_inplace(&mut ff);
        assert_eq!(ff, [0xCA]); // 0xFF ^ 0x35 = 0xCA
    }

    #[test]
    fn empty_input_noop() {
        let mut data: [u8; 0] = [];
        decrypt_payload_inplace(&mut data);
    }
}
