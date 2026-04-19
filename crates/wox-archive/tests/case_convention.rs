//! Hash-case-convention spike — integration test.
//!
//! Purpose: empirically verify whether WoX TOC stores filename hashes of the
//! UPPERCASE or LOWERCASE form of each filename (CONTEXT.md D-06 locks lowercase
//! as the default; this spike either confirms or inverts that).
//!
//! Gating: requires `LON_RUN_GOLDEN=1` AND `./WoX/XEEN.CC` present. On CI both
//! are absent so the test skips gracefully.
//!
//! Location rationale: this test does `std::fs::read("./WoX/XEEN.CC")`, which
//! Plan 02-04's CI Step 7 forbids inside `crates/wox-*/src/**/*.rs`. Integration
//! tests under `tests/` are OUTSIDE that glob — same escape hatch used by
//! `tests/golden.rs`.
//!
//! This test does NOT go through the VFS (VFS lives in `wox-install`, a
//! different crate). It inlines the minimum `fs::read` + TOC decrypt required
//! to resolve the casing question so Task 3 (archive.rs) can pick the correct
//! `to_ascii_lowercase()` / `to_ascii_uppercase()` call.

use std::collections::HashSet;

use wox_archive::hash::filename_hash;

fn should_run_spike() -> bool {
    std::env::var("LON_RUN_GOLDEN")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false)
}

#[test]
fn upper_or_lower_matches_toc() {
    if !should_run_spike() {
        eprintln!(
            "skipping: set LON_RUN_GOLDEN=1 with ./WoX/XEEN.CC present to run the spike"
        );
        return;
    }
    let path = std::path::PathBuf::from("./WoX/XEEN.CC");
    if !path.exists() {
        eprintln!("skipping: {} not present", path.display());
        return;
    }

    let bytes = std::fs::read(&path).expect("read XEEN.CC");
    assert!(bytes.len() > 4, "XEEN.CC too small");

    // u16 LE file_count, UNENCRYPTED, at offset 0.
    let file_count = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    assert!(
        file_count > 0 && file_count < 10_000,
        "implausible file_count: {file_count}"
    );

    let toc_len = file_count * 8;
    assert!(2 + toc_len <= bytes.len(), "TOC exceeds file size");

    // Inline copy of decrypt_toc_inplace — Task 2 creates the real toc.rs after
    // Task 1 commits. Keeping the algorithm inline here avoids an ordering
    // coupling between the spike and toc.rs.
    let mut toc: Vec<u8> = bytes[2..2 + toc_len].to_vec();
    let mut ah: u8 = 0xAC;
    for b in toc.iter_mut() {
        *b = b.rotate_left(2).wrapping_add(ah);
        ah = ah.wrapping_add(0x67);
    }

    // Collect hashes from each TOC entry (bytes 0..2 LE of each 8-byte entry).
    let mut toc_hashes = HashSet::new();
    for chunk in toc.chunks_exact(8) {
        toc_hashes.insert(u16::from_le_bytes([chunk[0], chunk[1]]));
    }

    // Known filenames from WoX — pick one we expect to exist in Clouds of Xeen.
    // WALLXEEN.TIL is the outdoor wall-tileset file, present in every Clouds install.
    let upper = filename_hash(b"WALLXEEN.TIL");
    let lower = filename_hash(b"wallxeen.til");

    let upper_hit = toc_hashes.contains(&upper);
    let lower_hit = toc_hashes.contains(&lower);

    assert!(
        upper_hit || lower_hit,
        "Neither uppercase {upper:#06x} nor lowercase {lower:#06x} hash of WALLXEEN.TIL \
         appeared in XEEN.CC TOC. First 10 TOC hashes: {:?}. \
         Hash algorithm may be wrong, or filename may not exist in this archive.",
        toc_hashes.iter().take(10).collect::<Vec<_>>()
    );

    if upper_hit {
        eprintln!(
            "CASE CONVENTION LOCKED: UPPERCASE hashing (WoX TOC stores hashes of \
             uppercase filenames)"
        );
    } else {
        eprintln!(
            "CASE CONVENTION LOCKED: LOWERCASE hashing (matches D-06 default assumption)"
        );
    }
}
