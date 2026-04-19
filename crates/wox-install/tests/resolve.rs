//! Integration tests for install-path precedence resolution (INST-02).

use std::fs;
use std::path::PathBuf;

use tempfile::{tempdir, TempDir};
use wox_install::resolve::{resolve_install, InstallSource};
use wox_install::InstallError;

/// Build a tempdir that represents a valid WoX install (contains XEEN.CC + DARK.CC).
fn make_valid_install() -> TempDir {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("XEEN.CC"), b"").unwrap();
    fs::write(dir.path().join("DARK.CC"), b"").unwrap();
    dir
}

fn make_invalid_install() -> TempDir {
    tempdir().unwrap() // empty
}

#[test]
fn precedence_cli_beats_env_beats_config_beats_scan() {
    // All four layers set to VALID installs at DIFFERENT paths.
    let cli_install = make_valid_install();
    let env_install = make_valid_install();
    let config_install = make_valid_install();
    let scan_install = make_valid_install();

    let resolved = resolve_install(
        Some(cli_install.path().to_path_buf()),
        || Some(env_install.path().to_path_buf()),
        || {
            Ok(Some((
                PathBuf::from("/cfg"),
                config_install.path().to_path_buf(),
            )))
        },
        || vec![scan_install.path().to_path_buf()],
    )
    .expect("CLI must resolve");

    assert_eq!(resolved.source, InstallSource::Cli);
    assert_eq!(resolved.path, cli_install.path());
}

#[test]
fn env_wins_when_cli_absent() {
    let env_install = make_valid_install();
    let config_install = make_valid_install();
    let scan_install = make_valid_install();

    let resolved = resolve_install(
        None,
        || Some(env_install.path().to_path_buf()),
        || {
            Ok(Some((
                PathBuf::from("/cfg"),
                config_install.path().to_path_buf(),
            )))
        },
        || vec![scan_install.path().to_path_buf()],
    )
    .unwrap();

    assert_eq!(resolved.source, InstallSource::Env);
    assert_eq!(resolved.path, env_install.path());
}

#[test]
fn config_wins_when_cli_and_env_absent() {
    let config_install = make_valid_install();
    let scan_install = make_valid_install();

    let resolved = resolve_install(
        None,
        || None,
        || {
            Ok(Some((
                PathBuf::from("/cfg"),
                config_install.path().to_path_buf(),
            )))
        },
        || vec![scan_install.path().to_path_buf()],
    )
    .unwrap();

    assert_eq!(resolved.source, InstallSource::Config);
    assert_eq!(resolved.path, config_install.path());
}

#[test]
fn auto_scan_when_all_overrides_absent() {
    let scan_install = make_valid_install();

    let resolved = resolve_install(
        None,
        || None,
        || Ok(None),
        || vec![scan_install.path().to_path_buf()],
    )
    .unwrap();

    assert_eq!(resolved.source, InstallSource::AutoScan);
    assert_eq!(resolved.path, scan_install.path());
}

#[test]
fn invalid_cli_path_is_override_invalid_not_fallthrough() {
    // Landmine 8: invalid override must NOT fall through to env.
    let env_install = make_valid_install();

    let invalid_path = PathBuf::from("/absolutely/nonexistent/cli/path/12345");

    let err = resolve_install(
        Some(invalid_path.clone()),
        || Some(env_install.path().to_path_buf()),
        || Ok(None),
        Vec::new,
    )
    .expect_err("invalid CLI must error");

    match err {
        InstallError::OverrideInvalid { label, path } => {
            assert_eq!(label, "CLI");
            assert_eq!(path, invalid_path);
        }
        other => panic!("expected OverrideInvalid, got {other:?}"),
    }
}

#[test]
fn invalid_env_path_is_override_invalid() {
    let env_path = PathBuf::from("/absolutely/nonexistent/env/path/12345");

    let err = resolve_install(
        None,
        || Some(env_path.clone()),
        || Ok(None),
        || vec![PathBuf::from("/nope")],
    )
    .expect_err("invalid env must error");

    match err {
        InstallError::OverrideInvalid { label, path } => {
            assert_eq!(label, "environment");
            assert_eq!(path, env_path);
        }
        other => panic!("expected OverrideInvalid, got {other:?}"),
    }
}

#[test]
fn incomplete_install_at_cli_path_is_override_invalid() {
    // Directory exists but is missing DARK.CC — still an override error,
    // not a fall-through (Landmine 8).
    let partial = tempdir().unwrap();
    fs::write(partial.path().join("XEEN.CC"), b"").unwrap();

    let env_install = make_valid_install();

    let err = resolve_install(
        Some(partial.path().to_path_buf()),
        || Some(env_install.path().to_path_buf()),
        || Ok(None),
        Vec::new,
    )
    .expect_err("partial CLI install must fail, not fall through");

    assert!(matches!(err, InstallError::OverrideInvalid { .. }));
}

#[test]
fn not_found_when_no_override_and_scan_fails() {
    let invalid_scan_1 = make_invalid_install();
    let invalid_scan_2 = make_invalid_install();

    let err = resolve_install(
        None,
        || None,
        || Ok(None),
        || {
            vec![
                invalid_scan_1.path().to_path_buf(),
                invalid_scan_2.path().to_path_buf(),
            ]
        },
    )
    .expect_err("no valid install anywhere");

    match err {
        InstallError::NotFound { tried, config_path } => {
            // `tried` must contain both scan paths.
            assert!(tried.contains(&invalid_scan_1.path().display().to_string()));
            assert!(tried.contains(&invalid_scan_2.path().display().to_string()));
            // config_path must include `land-of-neex` (the XDG dir name) or the fallback.
            assert!(config_path.contains("land-of-neex") || config_path.contains("config.toml"));
        }
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[test]
fn config_parse_error_surfaces_as_config_parse() {
    // Simulate a malformed config file via the closure.
    let err = resolve_install(
        None,
        || None,
        || {
            let path = PathBuf::from("/tmp/fake-config.toml");
            let bogus: toml::de::Error =
                toml::from_str::<toml::Value>("[[[").expect_err("synthetic invalid TOML");
            Err(InstallError::ConfigParse {
                path,
                source: bogus,
            })
        },
        Vec::new,
    )
    .expect_err("malformed config");

    match err {
        InstallError::ConfigParse { path, .. } => {
            assert_eq!(path, PathBuf::from("/tmp/fake-config.toml"));
        }
        other => panic!("expected ConfigParse, got {other:?}"),
    }
}
