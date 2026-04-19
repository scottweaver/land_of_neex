//! Auto-detection of WoX install directories on Linux.
//!
//! Candidate path list per RESEARCH §3.1; probing is delegated to a caller-supplied
//! `probe_fn` so tests can inject fixtures without touching the real filesystem.

use std::path::{Path, PathBuf};

/// Return the priority-ordered list of candidate install directories on Linux.
///
/// Priority (first wins during [`first_valid_install`]):
/// 1. `~/GOG Games/Might and Magic 4-5 - World of Xeen/` (current GOG Linux installer)
/// 2. `~/GOG Games/World of Xeen/` (older GOG variant)
/// 3. `~/.wine/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/`
/// 4. All `~/.var/app/com.usebottles.bottles/.../drive_c/GOG Games/Might and Magic 4-5 - World of Xeen/`
///    matches (Bottles' bottle-name wildcard — expanded via walkdir up to max_depth=6)
/// 5. `~/.local/share/Steam/steamapps/common/Might and Magic 4-5 - World of Xeen/`
/// 6. `./WoX/` (developer/local convenience fallback)
///
/// `~` is expanded from `$HOME`. If `$HOME` is unset (rare on Linux desktop),
/// home-anchored entries are silently omitted and only `./WoX/` remains.
pub fn auto_scan_linux() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(home) = home_dir() {
        out.push(home.join("GOG Games/Might and Magic 4-5 - World of Xeen"));
        out.push(home.join("GOG Games/World of Xeen"));
        out.push(
            home.join(".wine/drive_c/GOG Games/Might and Magic 4-5 - World of Xeen"),
        );
        // Bottles wildcard — bottle name is arbitrary per user; expand via walkdir.
        let bottles_root =
            home.join(".var/app/com.usebottles.bottles/data/bottles/bottles");
        out.extend(bottles_wildcard(&bottles_root));
        out.push(
            home.join(
                ".local/share/Steam/steamapps/common/Might and Magic 4-5 - World of Xeen",
            ),
        );
    }
    out.push(PathBuf::from("./WoX"));
    out
}

/// Expand the Bottles wildcard by walking the bottles root and collecting any
/// paths that contain `drive_c/GOG Games/Might and Magic 4-5 - World of Xeen`.
///
/// Uses `walkdir` with `max_depth=2` to keep the probe bounded even if a user
/// has an unusual bottle layout.
fn bottles_wildcard(bottles_root: &Path) -> Vec<PathBuf> {
    if !bottles_root.exists() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(bottles_root)
        .max_depth(2)
        .into_iter()
        .flatten()
    {
        if entry.file_type().is_dir() {
            let candidate = entry
                .path()
                .join("drive_c/GOG Games/Might and Magic 4-5 - World of Xeen");
            if candidate.exists() {
                out.push(candidate);
            }
        }
    }
    out
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Iterate `candidates` in order, return the first where `probe_fn` returns `Ok(())`.
///
/// `probe_fn` is called for its side-effect-free check only (typically:
/// build a VFS and run [`crate::validate::validate_install`]). This indirection
/// lets tests inject synthetic probes without touching real files.
pub fn first_valid_install<F>(candidates: &[PathBuf], mut probe_fn: F) -> Option<PathBuf>
where
    F: FnMut(&Path) -> Result<(), crate::InstallError>,
{
    for candidate in candidates {
        if probe_fn(candidate).is_ok() {
            return Some(candidate.clone());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_scan_returns_at_least_one_candidate() {
        let paths = auto_scan_linux();
        assert!(!paths.is_empty(), "must include at least ./WoX fallback");
    }

    #[test]
    fn auto_scan_last_entry_is_local_wox_fallback() {
        let paths = auto_scan_linux();
        assert_eq!(paths.last().unwrap(), &PathBuf::from("./WoX"));
    }

    #[test]
    fn auto_scan_first_entry_is_gog_current_when_home_set() {
        // Only assert if $HOME is set in the test env (which is true for cargo test).
        if std::env::var_os("HOME").is_some() {
            let paths = auto_scan_linux();
            let first = paths.first().unwrap();
            assert!(
                first
                    .to_string_lossy()
                    .contains("GOG Games/Might and Magic 4-5"),
                "first candidate should be current GOG path, got {first:?}"
            );
        }
    }

    #[test]
    fn first_valid_install_returns_first_ok() {
        let candidates = vec![
            PathBuf::from("/nope/1"),
            PathBuf::from("/nope/2"),
            PathBuf::from("/winner"),
            PathBuf::from("/nope/3"),
        ];
        let result = first_valid_install(&candidates, |p| {
            if p == Path::new("/winner") {
                Ok(())
            } else {
                Err(crate::InstallError::Vfs(crate::VfsError::Io(
                    std::io::Error::new(std::io::ErrorKind::NotFound, "probe fail"),
                )))
            }
        });
        assert_eq!(result, Some(PathBuf::from("/winner")));
    }

    #[test]
    fn first_valid_install_returns_none_when_all_fail() {
        let candidates = vec![PathBuf::from("/a"), PathBuf::from("/b")];
        let result = first_valid_install(&candidates, |_| {
            Err(crate::InstallError::Vfs(crate::VfsError::Io(
                std::io::Error::new(std::io::ErrorKind::NotFound, "fail"),
            )))
        });
        assert!(result.is_none());
    }

    #[test]
    fn first_valid_install_stops_at_first_ok() {
        // Probe counter should stop being called after the first Ok.
        let candidates = vec![
            PathBuf::from("/a"),
            PathBuf::from("/b"),
            PathBuf::from("/c"),
        ];
        let mut call_count = 0;
        let _ = first_valid_install(&candidates, |p| {
            call_count += 1;
            if p == Path::new("/b") {
                Ok(())
            } else {
                Err(crate::InstallError::Vfs(crate::VfsError::Io(
                    std::io::Error::new(std::io::ErrorKind::NotFound, "fail"),
                )))
            }
        });
        assert_eq!(call_count, 2, "must not probe beyond first Ok");
    }
}
