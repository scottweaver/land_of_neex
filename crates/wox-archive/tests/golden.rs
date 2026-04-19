//! Tier-3 golden tests — byte-for-byte verification against developer's real
//! `./WoX/XEEN.CC`. Skipped on CI (where the file is absent per .gitignore) and
//! when `LON_RUN_GOLDEN` env var is unset.
//!
//! The manifest at `tests/golden/xeen_cc.json` is filled in by a one-shot local
//! run of `woxar` against the developer's XEEN.CC during Wave 1 execution; the
//! manifest commits only hashes, never bytes (PROVENANCE.md + asset-byte grep).
//!
//! NOTE: this test opens XEEN.CC via `std::fs::File::open` directly. This is
//! OUTSIDE the Phase 2 Plan 02-04 CI Step 7 VFS-bypass grep rule — the rule
//! scopes to `crates/wox-*/src/**/*.rs` only; `tests/**/*.rs` is excluded by
//! the glob. The production neex-app startup path goes through VfsLayer (Plan
//! 02-02).

use std::io::Cursor;
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use wox_archive::CcArchive;

fn should_run_golden() -> bool {
    std::env::var("LON_RUN_GOLDEN")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false)
}

fn xeen_cc_path() -> PathBuf {
    // Relative to the workspace root (where `cargo test` is typically invoked).
    PathBuf::from("./WoX/XEEN.CC")
}

#[derive(serde::Deserialize)]
struct ManifestEntry {
    name: String,
    #[serde(rename = "name_hash_u16")]
    #[allow(dead_code)]
    name_hash_u16: Option<u16>,
    decrypted_length: usize,
    sha256_decrypted_first_256: String,
}

#[derive(serde::Deserialize)]
struct GoldenManifest {
    #[allow(dead_code)]
    notes: Option<String>,
    source_archive_filename: String,
    entries: Vec<ManifestEntry>,
}

#[test]
fn golden_xeen_cc() {
    if !should_run_golden() {
        eprintln!("skipping: set LON_RUN_GOLDEN=1 with ./WoX/XEEN.CC present");
        return;
    }
    let path = xeen_cc_path();
    if !path.exists() {
        eprintln!("skipping: {} not present", path.display());
        return;
    }

    let manifest_text = include_str!("golden/xeen_cc.json");
    let manifest: GoldenManifest =
        serde_json::from_str(manifest_text).expect("parse golden manifest JSON");

    // Skip the test gracefully if the manifest is still in scaffold state
    // (has no real entries or all hashes are "TBD"). This lets the Wave 1
    // executor commit the skeleton manifest before woxar cross-check produces
    // real values.
    let has_real_entries = manifest
        .entries
        .iter()
        .any(|e| e.sha256_decrypted_first_256 != "TBD" && e.decrypted_length > 0);
    if !has_real_entries {
        eprintln!(
            "skipping: golden manifest at tests/golden/xeen_cc.json is scaffold-only. \
             Populate via one-shot woxar extraction of ./WoX/{}.",
            manifest.source_archive_filename
        );
        return;
    }

    let bytes = std::fs::read(&path).expect("read XEEN.CC");
    let archive = CcArchive::from_reader(Cursor::new(bytes)).expect("parse real XEEN.CC");

    for expected in &manifest.entries {
        if expected.sha256_decrypted_first_256 == "TBD" {
            continue;
        }
        let actual = archive
            .entry(&expected.name)
            .expect("entry call ok")
            .unwrap_or_else(|| panic!("entry {:?} missing from real XEEN.CC", expected.name));

        assert_eq!(
            actual.len(),
            expected.decrypted_length,
            "decrypted length mismatch for {:?}",
            expected.name
        );

        let mut hasher = Sha256::new();
        let slice = &actual[..256.min(actual.len())];
        hasher.update(slice);
        let actual_hex = format!("{:x}", hasher.finalize());
        assert_eq!(
            actual_hex, expected.sha256_decrypted_first_256,
            "SHA-256 of first 256 decrypted bytes mismatch for {:?}",
            expected.name
        );
    }
}
