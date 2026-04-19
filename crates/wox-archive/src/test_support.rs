//! Synthetic fixture builders — always compiled but `#[doc(hidden)]`.
//!
//! Exposed via `wox_archive::test_support::*`. The module is registered in
//! `lib.rs` as `#[doc(hidden)] pub mod test_support;` (unconditional —
//! no Cargo feature, no `#[cfg(...)]` gating). Rationale per Task 4:
//!
//! - Integration tests in `tests/*.rs` need access without a dev-dep
//!   self-reference hack.
//! - The helper functions (`build_synthetic_cc`, `encrypt_toc_inplace`)
//!   produce synthetic CC archives, which is the advertised purpose —
//!   not a security boundary.
//! - `#[doc(hidden)]` keeps them out of published rustdoc.
//!
//! The goal is to build valid CC bytes programmatically in test code so no
//! binary `.CC` fixtures are ever committed (CI asset-byte guardrail forbids
//! that anyway — see PROVENANCE.md + .gitignore).

use crate::hash::filename_hash;
use crate::payload::decrypt_payload_inplace;
use crate::toc::encrypt_toc_inplace;

/// Build a valid encrypted CC archive in memory from a list of `(name, bytes)`
/// entries.
///
/// Layout:
/// 1. `u16 LE file_count` (unencrypted, at offset 0).
/// 2. `8 * file_count` bytes of TOC (encrypted via [`encrypt_toc_inplace`]).
/// 3. Concatenated payloads (each XOR'd with `0x35` via
///    [`decrypt_payload_inplace`] — XOR is self-inverse so the same function
///    encrypts).
///
/// Returns the full archive bytes.
///
/// # Panics
///
/// * If the total archive size would exceed the 24-bit offset cap (~16.8 MiB).
/// * If any single entry exceeds the 16-bit length cap (65535 bytes).
/// * If two names hash to the same u16 (callers should pick non-colliding names).
pub fn build_synthetic_cc(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let file_count = u16::try_from(entries.len()).expect("too many entries for u16");
    let toc_len = (entries.len() * 8) as u64;
    let header_len: u64 = 2;

    // Compute each entry's absolute offset within the final archive.
    let mut abs_offsets: Vec<u32> = Vec::with_capacity(entries.len());
    let mut payloads_total: u64 = 0;
    for (_, bytes) in entries {
        let abs = header_len + toc_len + payloads_total;
        assert!(
            abs <= 0x00FF_FFFF,
            "synthetic archive exceeds 24-bit offset cap"
        );
        abs_offsets.push(abs as u32);
        let len = u16::try_from(bytes.len()).expect("payload exceeds 16-bit length cap");
        payloads_total += len as u64;
    }

    let total_size = (header_len + toc_len + payloads_total) as usize;
    let mut out = Vec::with_capacity(total_size);

    // 1. Header: u16 LE file_count.
    out.extend_from_slice(&file_count.to_le_bytes());

    // 2. Plaintext TOC — 8 bytes per entry: hash (u16), offset (u24), length (u16), pad (u8).
    let toc_plain_start = out.len();
    for (i, (name, bytes)) in entries.iter().enumerate() {
        let hash = filename_hash(name.as_bytes());
        let off = abs_offsets[i];
        let off_bytes = off.to_le_bytes(); // little-endian; we take bytes [0..3] for u24.
        let len = bytes.len() as u16;

        out.extend_from_slice(&hash.to_le_bytes()); // 2 bytes
        out.extend_from_slice(&off_bytes[..3]); // 3 bytes (u24 LE)
        out.extend_from_slice(&len.to_le_bytes()); // 2 bytes
        out.push(0); // 1 byte padding
    }

    // Detect hash collision before encryption (easier to debug).
    let mut seen_hashes = std::collections::HashSet::new();
    for (name, _) in entries {
        let h = filename_hash(name.as_bytes());
        assert!(
            seen_hashes.insert(h),
            "synthetic entry names collide on hash {h:#06x}; pick different names"
        );
    }

    // Encrypt the TOC region in place (using the slice of `out` we just appended).
    let toc_slice = &mut out[toc_plain_start..toc_plain_start + toc_len as usize];
    encrypt_toc_inplace(toc_slice);

    // 3. Payloads, each XOR'd with 0x35.
    for (_, bytes) in entries {
        let mut pbuf = bytes.to_vec();
        decrypt_payload_inplace(&mut pbuf); // self-inverse = encrypt
        out.extend_from_slice(&pbuf);
    }

    debug_assert_eq!(out.len(), total_size);
    out
}
