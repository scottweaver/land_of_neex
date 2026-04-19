//! Land of Neex — binary entry point.
//!
//! Phase 2 wiring:
//! 1. Initialize `tracing_subscriber` for structured logs.
//! 2. Parse CLI (`--wox-path <DIR>`).
//! 3. Resolve the install path via CLI > env (`WOX_PATH`) > config.toml > auto-scan.
//! 4. Build a VFS over the install root; validate XEEN.CC + DARK.CC presence.
//! 5. Open XEEN.CC through the VFS; parse the CcArchive (end-to-end smoke).
//! 6. Hand off to Bevy: `App::new().add_plugins(DefaultPlugins.set(WindowPlugin { ... })).run()`.
//!
//! On any `InstallError` step 3 or 4 fails → exit code 1 with user-facing message.
//! On `CcArchiveError` step 5 → exit code 2 (genuine fault, not user misconfig).

use std::path::PathBuf;
use std::process::ExitCode;

use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin};
use clap::Parser;

use wox_archive::CcArchive;
use wox_install::resolve::{
    default_config_reader, default_env_reader, default_scan, resolve_install,
};
use wox_install::{InstallError, VfsLayer};

#[derive(Parser, Debug)]
#[command(version, about = "Land of Neex — World of Xeen reimplementation")]
struct Cli {
    /// Path to a directory containing XEEN.CC and DARK.CC.
    /// Overrides WOX_PATH env var and config.toml.
    #[arg(long = "wox-path", value_name = "DIR")]
    wox_path: Option<PathBuf>,
}

fn main() -> ExitCode {
    init_tracing();

    let cli = Cli::parse();

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(ErrorKind::Install(err)) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
        Err(ErrorKind::Archive(err)) => {
            eprintln!("Failed to parse archive: {err}");
            ExitCode::from(2)
        }
        Err(ErrorKind::Other(err)) => {
            eprintln!("{err:?}");
            ExitCode::from(2)
        }
    }
}

/// Error-kind enum matched at the `main` boundary to drive exit codes.
#[derive(Debug)]
enum ErrorKind {
    Install(InstallError),
    Archive(wox_archive::CcArchiveError),
    Other(anyhow::Error),
}

impl From<InstallError> for ErrorKind {
    fn from(e: InstallError) -> Self {
        Self::Install(e)
    }
}
impl From<wox_archive::CcArchiveError> for ErrorKind {
    fn from(e: wox_archive::CcArchiveError) -> Self {
        Self::Archive(e)
    }
}
impl From<anyhow::Error> for ErrorKind {
    fn from(e: anyhow::Error) -> Self {
        Self::Other(e)
    }
}
impl From<std::io::Error> for ErrorKind {
    fn from(e: std::io::Error) -> Self {
        Self::Other(anyhow::Error::from(e))
    }
}

fn run(cli: Cli) -> Result<(), ErrorKind> {
    // Step 1-2: CLI already parsed.

    // Step 3: resolve install with CLI > env > config > auto-scan precedence.
    let resolved = resolve_install(
        cli.wox_path,
        default_env_reader,
        default_config_reader,
        default_scan,
    )?;

    tracing::info!(
        path = %resolved.path.display(),
        source = ?resolved.source,
        "WoX install resolved"
    );

    // Step 4: build VFS + validate XEEN.CC + DARK.CC presence.
    let vfs = VfsLayer::build(&resolved.path).map_err(InstallError::from)?;
    wox_install::validate::validate_install(&vfs)?;

    // Step 5: open XEEN.CC and parse the CC archive.
    // This is the Wave-1 + Wave-2 end-to-end smoke: if it reaches this log line,
    // Plan 02-01 (wox-archive) + Plan 02-02 (VFS) + Plan 02-03 (resolve+validate)
    // all work together on the developer's real install.
    let reader = vfs
        .open("xeen.cc")
        .map_err(|e| anyhow::Error::from(e).context("open XEEN.CC via VFS"))?;
    let archive = CcArchive::from_reader(reader)?;

    tracing::info!(
        entry_count = archive.entry_count(),
        "XEEN.CC parsed successfully"
    );

    // Step 6: hand off to Bevy. This is Phase 1's window-boot call; Phases 3+
    // replace it with NeexEnginePlugins + AppState::LoadingArchives.
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Land of Neex".to_string(),
                resolution: (1280u32, 800u32).into(),
                ..default()
            }),
            ..default()
        }))
        .run();

    Ok(())
}

fn init_tracing() {
    use tracing_subscriber::{fmt, EnvFilter};
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_level(true)
        .init();
}

#[cfg(test)]
mod tests {
    //! Binary-crate smoke test. Keeps Phase 1's "one trivial test per crate"
    //! invariant (D-04) consistent; `run()` cannot be called directly because
    //! Bevy's App::run() takes over the main thread.

    #[test]
    fn main_symbol_reachable() {
        let _ = super::main as fn() -> std::process::ExitCode;
    }

    #[test]
    fn cli_parses_wox_path() {
        use clap::Parser;
        let cli = super::Cli::try_parse_from(["neex-app", "--wox-path", "/tmp/test"]).unwrap();
        assert_eq!(cli.wox_path, Some(std::path::PathBuf::from("/tmp/test")));
    }

    #[test]
    fn cli_parses_no_args() {
        use clap::Parser;
        let cli = super::Cli::try_parse_from(["neex-app"]).unwrap();
        assert!(cli.wox_path.is_none());
    }
}
