//! Integration tests: build a synthetic CC archive in memory, round-trip through
//! `CcArchive::from_reader`, and assert entry lookups return the original bytes.
//!
//! This is the Tier-2 testing layer (D-12): exercises the full decoder stack
//! against programmatically-generated fixtures. No binary fixture files are
//! committed; `build_synthetic_cc` produces the bytes at test time.

use wox_archive::test_support::build_synthetic_cc;
use wox_archive::{CcArchive, CcArchiveError};

#[test]
fn round_trip_two_entries() {
    let file_a_name = "alpha.bin";
    let file_a_bytes: &[u8] = b"first-payload";
    let file_b_name = "beta.txt";
    let file_b_bytes: &[u8] = b"second-payload-longer-than-the-first";

    let cc_bytes = build_synthetic_cc(&[(file_a_name, file_a_bytes), (file_b_name, file_b_bytes)]);

    let archive =
        CcArchive::from_reader(std::io::Cursor::new(cc_bytes)).expect("parse synthetic archive");

    assert_eq!(archive.entry_count(), 2);

    let got_a = archive
        .entry("alpha.bin")
        .expect("entry lookup ok")
        .expect("alpha.bin present");
    assert_eq!(got_a, file_a_bytes, "alpha.bin payload matches original");

    let got_b = archive
        .entry("beta.txt")
        .expect("entry lookup ok")
        .expect("beta.txt present");
    assert_eq!(got_b, file_b_bytes, "beta.txt payload matches original");
}

#[test]
fn case_insensitive_lookup() {
    let cc_bytes = build_synthetic_cc(&[("alpha.bin", b"content")]);
    let archive = CcArchive::from_reader(std::io::Cursor::new(cc_bytes)).unwrap();

    // All three castings resolve to the same entry (D-06 internal normalization).
    // NOTE: this test assumes the case-convention spike in tests/case_convention.rs
    // confirmed lowercase-before-hash. If the spike flipped to uppercase, change
    // archive.rs to to_ascii_uppercase() and this test still passes because the
    // synthetic fixture uses lowercase "alpha.bin".
    let lower = archive.entry("alpha.bin").unwrap();
    let upper = archive.entry("ALPHA.BIN").unwrap();
    let mixed = archive.entry("Alpha.Bin").unwrap();
    assert_eq!(lower, upper);
    assert_eq!(lower, mixed);
    assert!(lower.is_some());
}

#[test]
fn unknown_name_returns_ok_none() {
    // D-15: "archive has no entry by that name" is a query result, not an error.
    let cc_bytes = build_synthetic_cc(&[("present.bin", b"xyz")]);
    let archive = CcArchive::from_reader(std::io::Cursor::new(cc_bytes)).unwrap();

    let got = archive
        .entry("absent.bin")
        .expect("entry call itself succeeds");
    assert!(got.is_none(), "unknown name must be Ok(None), not Err");
}

#[test]
fn empty_archive_parses() {
    // file_count = 0: valid per spec, should parse to an empty archive.
    let cc_bytes = build_synthetic_cc(&[]);
    let archive = CcArchive::from_reader(std::io::Cursor::new(cc_bytes)).unwrap();
    assert_eq!(archive.entry_count(), 0);
    assert!(archive.entry("anything.bin").unwrap().is_none());
}

#[test]
fn implausible_entry_count_is_rejected() {
    // Hand-craft a 4-byte "archive" claiming 100 entries (would need 2 + 800 bytes).
    let bogus = vec![0x64u8, 0x00, 0xDE, 0xAD]; // u16 LE 100 + 2 stray bytes
    let err = CcArchive::from_reader(std::io::Cursor::new(bogus)).unwrap_err();
    assert!(
        matches!(
            err,
            CcArchiveError::ImplausibleEntryCount { count: 100, .. }
        ),
        "expected ImplausibleEntryCount, got {err:?}"
    );
}
