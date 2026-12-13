use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SafetyError {
    EmptyPath,
    NotFound(String),
    RootOrShallowPath(String),
    ProtectedSystemPath(String),
    ProtectedUserRoot(String),
}

impl std::fmt::Display for SafetyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SafetyError::EmptyPath => write!(f, "Empty path cannot be cleaned"),
            SafetyError::NotFound(p) => write!(f, "Path does not exist: {p}"),
            SafetyError::RootOrShallowPath(p) => {
                write!(f, "Drive root or top-level directory is protected: {p}")
            }
            SafetyError::ProtectedSystemPath(p) => {
                write!(f, "Critical operating system directory is protected: {p}")
            }
            SafetyError::ProtectedUserRoot(p) => {
                write!(f, "Primary user profile folder itself cannot be deleted: {p}")
            }
        }
    }
}

/// Normalizes a path string for cross-platform safety checks (strips Windows `\\?\` prefix,
/// converts separators to `/`, trims trailing slashes, and lowercases on Windows/macOS).
pub fn normalize_for_check(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let stripped = raw.strip_prefix("//?/").unwrap_or(&raw);
    let trimmed = stripped.trim_end_matches('/');
    if cfg!(target_os = "linux") {
        trimmed.to_string()
    } else {
        trimmed.to_lowercase()
    }
}

fn count_normal_components(path: &Path) -> usize {
    path.components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count()
}

/// Checks whether `normalized` equals `prefix` or lies inside `prefix/...`.
fn is_same_or_subpath(normalized: &str, prefix: &str) -> bool {
    if normalized == prefix {
        return true;
    }
    if let Some(rest) = normalized.strip_prefix(prefix) {
        return rest.starts_with('/');
    }
    false
}

/// Pure path-string check (usable on both canonicalized real paths and unit-test synthetic paths).
pub fn check_normalized_path_safety(
    normalized: &str,
    normal_depth: usize,
    protected_user_roots: &[String],
) -> Result<(), SafetyError> {
    if normalized.is_empty() {
        return Err(SafetyError::EmptyPath);
    }

    // Never allow deleting filesystem root (`/`, `c:`) or depth-1 top-level folders (`/Users`, `c:/users`, `/home`)
    if normal_depth <= 1 || normalized.ends_with(':') {
        return Err(SafetyError::RootOrShallowPath(normalized.to_string()));
    }

    // Protect critical file names anywhere at shallow locations
    if let Some(file_name) = normalized.rsplit('/').next() {
        let lower_name = file_name.to_lowercase();
        let critical_files = [
            "pagefile.sys",
            "hiberfil.sys",
            "swapfile.sys",
            "bootmgr",
            "ntldr",
            "ntoskrnl.exe",
            "hal.dll",
        ];
        if critical_files.contains(&lower_name.as_str()) {
            return Err(SafetyError::ProtectedSystemPath(normalized.to_string()));
        }
    }

    // Windows system prefixes (checked regardless of drive letter, e.g. c:/windows, d:/$recycle.bin)
    if normalized.len() >= 3 && normalized.as_bytes()[1] == b':' && normalized.as_bytes()[2] == b'/' {
        let after_drive = &normalized[2..]; // starts with '/'
        let win_protected = [
            "/windows",
            "/program files",
            "/program files (x86)",
            "/programdata/microsoft",
            "/programdata/package cache",
            "/recovery",
            "/system volume information",
            "/$recycle.bin",
            "/boot",
            "/efi",
            "/perflogs",
        ];
        for prefix in win_protected {
            if is_same_or_subpath(after_drive, prefix) {
                return Err(SafetyError::ProtectedSystemPath(normalized.to_string()));
            }
        }
    }

    // Unix / macOS / Linux protected OS trees
    let unix_protected = [
        "/system",
        "/library",
        "/applications",
        "/bin",
        "/boot",
        "/cores",
        "/dev",
        "/etc",
        "/lib",
        "/lib32",
        "/lib64",
        "/proc",
        "/root",
        "/run",
        "/sbin",
        "/snap",
        "/sys",
        "/usr",
        "/var/lib",
        "/var/db",
        "/private/etc",
        "/private/var/db",
        "/private/var/vm",
    ];
    for prefix in unix_protected {
        let cmp_prefix = if cfg!(target_os = "linux") {
            prefix.to_string()
        } else {
            prefix.to_lowercase()
        };
        if is_same_or_subpath(normalized, &cmp_prefix) {
            return Err(SafetyError::ProtectedSystemPath(normalized.to_string()));
        }
    }

    // Never allow deleting the user's own profile root or core top-level user libraries themselves
    // (files *inside* Downloads/Documents/Desktop ARE allowed, just not the container folder itself!)
    for root in protected_user_roots {
        if normalized == root.as_str() {
            return Err(SafetyError::ProtectedUserRoot(normalized.to_string()));
        }
    }

    Ok(())
}

fn collect_protected_user_roots() -> Vec<String> {
    let mut roots = Vec::new();
    let candidates = [
        dirs::home_dir(),
        dirs::desktop_dir(),
        dirs::document_dir(),
        dirs::download_dir(),
        dirs::picture_dir(),
        dirs::video_dir(),
        dirs::audio_dir(),
        dirs::config_dir(),
        dirs::data_dir(),
        dirs::data_local_dir(),
        dirs::cache_dir(),
    ];
    for dir in candidates.into_iter().flatten() {
        let canonical = std::fs::canonicalize(&dir).unwrap_or(dir);
        roots.push(normalize_for_check(&canonical));
    }
    // Also protect system %TEMP% folder container itself (its *contents* can be cleaned via `contents_only: true`)
    let temp = std::env::temp_dir();
    let canonical_temp = std::fs::canonicalize(&temp).unwrap_or(temp);
    roots.push(normalize_for_check(&canonical_temp));
    roots
}

/// Validates a real filesystem path before moving to Trash or permanently deleting it.
/// If `contents_only` is true, `path` is allowed to be `%TEMP%` or `~/.cache` container because
/// only its children will be deleted (and each child will ALSO be validated individually).
pub fn validate_path_for_cleaning(path: &Path, contents_only: bool) -> Result<PathBuf, SafetyError> {
    if path.as_os_str().is_empty() {
        return Err(SafetyError::EmptyPath);
    }

    let metadata = std::fs::symlink_metadata(path)
        .map_err(|_| SafetyError::NotFound(path.to_string_lossy().to_string()))?;

    // If it's a symlink, do NOT follow the symlink into a potentially protected target; validate parent + link path
    let resolved = if metadata.file_type().is_symlink() {
        if let Some(parent) = path.parent() {
            let canon_parent = std::fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
            if let Some(name) = path.file_name() {
                canon_parent.join(name)
            } else {
                path.to_path_buf()
            }
        } else {
            path.to_path_buf()
        }
    } else {
        std::fs::canonicalize(path)
            .map_err(|_| SafetyError::NotFound(path.to_string_lossy().to_string()))?
    };

    let normalized = normalize_for_check(&resolved);
    let depth = count_normal_components(&resolved);

    let user_roots = if contents_only {
        // Still protect Home, Desktop, Documents, Pictures, Videos, Music from `contents_only` mass wipe!
        let mut strict_roots = Vec::new();
        for dir in [
            dirs::home_dir(),
            dirs::desktop_dir(),
            dirs::document_dir(),
            dirs::picture_dir(),
            dirs::video_dir(),
            dirs::audio_dir(),
            dirs::config_dir(),
            dirs::data_dir(),
            dirs::data_local_dir(),
        ]
        .into_iter()
        .flatten()
        {
            let canonical = std::fs::canonicalize(&dir).unwrap_or(dir);
            strict_roots.push(normalize_for_check(&canonical));
        }
        strict_roots
    } else {
        collect_protected_user_roots()
    };

    check_normalized_path_safety(&normalized, depth, &user_roots)?;
    Ok(resolved)
}

/// Returns true if a directory should be skipped during recursive disk scanning
/// (e.g., virtual filesystems `/proc`, `/sys`, `/dev`, or protected OS internals).
pub fn should_skip_scan_dir(path: &Path) -> bool {
    let norm = normalize_for_check(path);
    if norm.len() >= 3 && norm.as_bytes()[1] == b':' && norm.as_bytes()[2] == b'/' {
        let after_drive = &norm[2..];
        let skip_win = [
            "/windows/winsxs",
            "/system volume information",
            "/$recycle.bin",
            "/recovery",
        ];
        if skip_win.iter().any(|p| is_same_or_subpath(after_drive, p)) {
            return true;
        }
    }
    let skip_unix = ["/proc", "/sys", "/dev", "/run", "/System/Volumes/Data"];
    for prefix in skip_unix {
        let cmp = if cfg!(target_os = "linux") {
            prefix.to_string()
        } else {
            prefix.to_lowercase()
        };
        if is_same_or_subpath(&norm, &cmp) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_windows_and_unix_system_paths() {
        let roots = vec!["c:/users/alex".to_string(), "c:/users/alex/downloads".to_string()];

        assert!(matches!(
            check_normalized_path_safety("c:", 0, &roots),
            Err(SafetyError::RootOrShallowPath(_))
        ));
        assert!(matches!(
            check_normalized_path_safety("c:/windows/system32/drivers", 3, &roots),
            Err(SafetyError::ProtectedSystemPath(_))
        ));
        assert!(matches!(
            check_normalized_path_safety("c:/program files/common files", 3, &roots),
            Err(SafetyError::ProtectedSystemPath(_))
        ));
        assert!(matches!(
            check_normalized_path_safety("/usr/bin/bash", 3, &roots),
            Err(SafetyError::ProtectedSystemPath(_))
        ));
        assert!(matches!(
            check_normalized_path_safety("c:/pagefile.sys", 2, &roots),
            Err(SafetyError::ProtectedSystemPath(_))
        ));
    }

    #[test]
    fn blocks_user_root_container_but_allows_files_inside() {
        let roots = vec![
            "c:/users/alex".to_string(),
            "c:/users/alex/downloads".to_string(),
        ];

        assert!(matches!(
            check_normalized_path_safety("c:/users/alex", 2, &roots),
            Err(SafetyError::ProtectedUserRoot(_))
        ));
        assert!(matches!(
            check_normalized_path_safety("c:/users/alex/downloads", 3, &roots),
            Err(SafetyError::ProtectedUserRoot(_))
        ));

        // Individual file inside Downloads or cache folder is safe
        assert!(check_normalized_path_safety(
            "c:/users/alex/downloads/old_installer.exe",
            4,
            &roots
        )
        .is_ok());
        assert!(check_normalized_path_safety(
            "c:/users/alex/appdata/local/temp/chunk_01.tmp",
            6,
            &roots
        )
        .is_ok());
    }
}
