# wox-archive test fixtures

This directory holds documentation for `wox-archive`'s test fixture strategy.
No binary fixture files are committed here; all fixtures are built in code.

## Tier-2 synthetic fixtures

Synthetic `.CC` archives are constructed programmatically in test code via
`wox_archive::test_support::build_synthetic_cc(&[(name, bytes), ...])`.
The helper:

1. Hashes each filename via `hash::filename_hash`.
2. Lays out the u16 file_count header + 8-byte-per-entry TOC + concatenated
   payloads.
3. Encrypts the TOC via `toc::encrypt_toc_inplace` (rolling add-and-rotate
   cipher, counter 0xAC stepping by 0x67).
4. XOR-encrypts each payload byte with 0x35 via `payload::decrypt_payload_inplace`
   (self-inverse).

Integration tests live in `crates/wox-archive/tests/synthetic.rs`.

## Tier-3 golden fixtures

Golden tests against the developer's real `./WoX/XEEN.CC` live in
`crates/wox-archive/tests/golden.rs`. The manifest at
`crates/wox-archive/tests/golden/xeen_cc.json` stores:

- `source_archive_filename`: which `.CC` the manifest describes.
- `entries[]`: name + 16-bit name-hash + decrypted length + SHA-256 of the
  first 256 decrypted bytes. **Hashes only — no game bytes committed.**

Populate the manifest by running `woxar` locally against your own `XEEN.CC`:

```bash
woxar extract ./WoX/XEEN.CC PAL.000 | head -c 256 | sha256sum
```

Golden tests are gated by the `LON_RUN_GOLDEN` environment variable:

```bash
LON_RUN_GOLDEN=1 cargo test -p wox-archive --test golden
```

CI does not set this variable and the `./WoX/` directory is `.gitignore`d, so
golden tests never run in CI.

## Hash-case-convention spike

`crates/wox-archive/tests/case_convention.rs` is a third env-gated integration
test that resolves whether WoX TOC hashes are computed on uppercase or
lowercase filenames. Same `LON_RUN_GOLDEN=1` gate; skips cleanly on CI. Lives
under `tests/` (not `src/`) so its `std::fs::read` does not trip Plan 02-04's
CI Step 7 VFS-bypass grep, which scopes to `crates/wox-*/src/**/*.rs`.

## No binary fixtures policy

Do NOT commit any of:

- `.CC`, `.cc` — archive files (matched by CI grep `*.CC`)
- `MAZE*.DAT`, `MAZE*.MOB`, `MAZE*.EVT`, `MAZE*.HED` — map files (CI grep `MAZE*`)
- `*.TIL` — tileset files (CI grep)
- `*.PAL` — palette files (CI grep)

See `.gitignore` and Phase 1 CI Step 6 (asset-byte guardrail). Committing a
binary fixture "just for regression" is Landmine 9 in the Phase 2 research —
the synthetic-fixture builder + hash-only manifest cover the same territory
legally.
