//! Install-path precedence resolver (INST-02).
//!
//! Precedence: CLI > env > config.toml > auto-scan.
//!
//! This module is **deliberately structured around injected closures** so tests
//! can exercise precedence logic without real CLI parsing, real env access, or
//! real filesystem scanning. `neex-app::main` wires the production closures
//! (`default_env_reader`, `default_config_reader`, `default_scan`) via the
//! [`resolve_install`] entry point.
//!
//! # Landmine 8 (overrides must not fall through)
//!
//! If the CLI flag is provided with an invalid path, we raise
//! [`InstallError::OverrideInvalid`] rather than falling through to env/config/scan.
//! Same for env and config. Auto-scan only fires when NO override is set.

use std::path::{Path, PathBuf};

use crate::detect::{auto_scan_linux, first_valid_install};
use crate::error::InstallError;
use crate::validate::validate_install;
use crate::vfs::VfsLayer;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum InstallSource {
    Cli,
    Env,
    Config,
    AutoScan,
}

#[derive(Debug, Clone)]
pub struct ResolvedInstall {
    pub path: PathBuf,
    pub source: InstallSource,
}

/// Config-reader return: Ok(Some((config_file_path, declared_install_path))) when
/// `config.toml` was found and parsed and contained `[wox].path`; Ok(None) when
/// no config file was found or it had no `[wox].path` entry; Err when a file
/// was found but failed to parse.
pub type ConfigReaderResult = Result<Option<(PathBuf, PathBuf)>, InstallError>;

/// Resolve the install path using the full precedence chain.
///
/// `cli_path` is the parsed `--wox-path` value (`None` if not supplied).
/// `env_reader` returns `Some(PathBuf)` if `WOX_PATH` is set.
/// `config_reader` returns `Ok(Some(...))` if config.toml has `[wox].path`.
/// `scan_fn` performs the auto-scan fallback.
///
/// Returns the first override that RESOLVES to a valid install. An override
/// that is SET but INVALID raises `OverrideInvalid` (Landmine 8).
pub fn resolve_install<EnvReader, ConfigReader, ScanFn>(
    cli_path: Option<PathBuf>,
    env_reader: EnvReader,
    config_reader: ConfigReader,
    scan_fn: ScanFn,
) -> Result<ResolvedInstall, InstallError>
where
    EnvReader: FnOnce() -> Option<PathBuf>,
    ConfigReader: FnOnce() -> ConfigReaderResult,
    ScanFn: FnOnce() -> Vec<PathBuf>,
{
    // Layer 1: CLI
    if let Some(path) = cli_path {
        return probe_or_override_invalid(&path, "CLI").map(|p| ResolvedInstall {
            path: p,
            source: InstallSource::Cli,
        });
    }

    // Layer 2: env
    if let Some(path) = env_reader() {
        return probe_or_override_invalid(&path, "environment").map(|p| ResolvedInstall {
            path: p,
            source: InstallSource::Env,
        });
    }

    // Layer 3: config.toml
    let config_path = match config_reader()? {
        Some((cfg_path, wox_path)) => {
            return probe_or_override_invalid(&wox_path, "config")
                .map(|p| ResolvedInstall {
                    path: p,
                    source: InstallSource::Config,
                })
                .map_err(|e| attach_config_context(e, cfg_path));
        }
        None => infer_config_path(),
    };

    // Layer 4: auto-scan
    let candidates = scan_fn();
    let tried_list = format_candidates(&candidates);

    let probe = |p: &Path| -> Result<(), InstallError> {
        let vfs = VfsLayer::build(p)?;
        validate_install(&vfs)
    };
    match first_valid_install(&candidates, probe) {
        Some(path) => Ok(ResolvedInstall {
            path,
            source: InstallSource::AutoScan,
        }),
        None => Err(InstallError::NotFound {
            tried: tried_list,
            config_path: config_path.display().to_string(),
        }),
    }
}

/// Run the validate-via-VFS probe on the given path; return the path on success,
/// or [`InstallError::OverrideInvalid`] labeled with `label` on failure.
fn probe_or_override_invalid(path: &Path, label: &str) -> Result<PathBuf, InstallError> {
    let result = VfsLayer::build(path)
        .map_err(InstallError::from)
        .and_then(|vfs| validate_install(&vfs));
    match result {
        Ok(()) => Ok(path.to_path_buf()),
        Err(_) => Err(InstallError::OverrideInvalid {
            label: label.to_owned(),
            path: path.to_path_buf(),
        }),
    }
}

fn attach_config_context(err: InstallError, _config_path: PathBuf) -> InstallError {
    // For now, OverrideInvalid already names "config"; config_path stays in logs.
    // Reserved for future enrichment.
    err
}

fn infer_config_path() -> PathBuf {
    directories::ProjectDirs::from("", "", "land-of-neex")
        .map(|d| d.config_dir().join("config.toml"))
        .unwrap_or_else(|| PathBuf::from("$XDG_CONFIG_HOME/land-of-neex/config.toml"))
}

fn format_candidates(candidates: &[PathBuf]) -> String {
    if candidates.is_empty() {
        return "  (no candidates — is $HOME set?)".to_string();
    }
    candidates
        .iter()
        .map(|p| format!("  {}", p.display()))
        .collect::<Vec<_>>()
        .join("\n")
}

// === Default production readers ===

pub fn default_env_reader() -> Option<PathBuf> {
    std::env::var_os("WOX_PATH").map(PathBuf::from)
}

/// Parse `$XDG_CONFIG_HOME/land-of-neex/config.toml` if present.
///
/// * Ok(None) if the file doesn't exist, OR the file exists but has no `[wox].path`.
/// * Ok(Some((config_file_path, install_path))) if parsed successfully.
/// * Err(ConfigParse { path, source }) if the file exists but is malformed.
pub fn default_config_reader() -> ConfigReaderResult {
    let cfg_path = match directories::ProjectDirs::from("", "", "land-of-neex") {
        Some(d) => d.config_dir().join("config.toml"),
        None => return Ok(None),
    };
    let contents = match std::fs::read_to_string(&cfg_path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(InstallError::Vfs(crate::VfsError::Io(e))),
    };
    let parsed: ConfigSchema = match toml::from_str(&contents) {
        Ok(s) => s,
        Err(source) => {
            return Err(InstallError::ConfigParse {
                path: cfg_path,
                source,
            });
        }
    };
    match parsed.wox.and_then(|w| w.path) {
        Some(install_path) => Ok(Some((cfg_path, install_path))),
        None => Ok(None),
    }
}

/// Default auto-scan producer: Linux candidate list.
pub fn default_scan() -> Vec<PathBuf> {
    auto_scan_linux()
}

#[derive(serde::Deserialize, Debug)]
struct ConfigSchema {
    wox: Option<WoxConfig>,
}

#[derive(serde::Deserialize, Debug)]
struct WoxConfig {
    path: Option<PathBuf>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_source_equality() {
        assert_eq!(InstallSource::Cli, InstallSource::Cli);
        assert_ne!(InstallSource::Cli, InstallSource::Env);
    }

    #[test]
    fn format_candidates_empty() {
        assert!(format_candidates(&[]).contains("no candidates"));
    }

    #[test]
    fn format_candidates_multiple() {
        let candidates = vec![PathBuf::from("/a"), PathBuf::from("/b")];
        let s = format_candidates(&candidates);
        assert!(s.contains("/a"));
        assert!(s.contains("/b"));
    }
}
