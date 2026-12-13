use std::collections::HashSet;
use std::path::Path;

use walkdir::WalkDir;

use crate::models::{CleanReport, CleanTarget};
use crate::safety::{validate_path_for_cleaning, SafetyError};

enum SingleCleanOutcome {
    Cleaned(u64),
    SkippedNotFound,
    BlockedProtected(String),
    LockedOrBusy(String),
}

fn measure_entry_bytes(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    let mut total = 0u64;
    for entry in WalkDir::new(path).follow_links(false).into_iter().flatten() {
        if entry.file_type().is_file() {
            if let Ok(m) = entry.metadata() {
                total = total.saturating_add(m.len());
            }
        }
    }
    total
}

fn remove_permanently(path: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        std::fs::remove_file(path).or_else(|_| std::fs::remove_dir(path))
    } else if meta.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

fn clean_single_item(path: &Path, permanent: bool) -> SingleCleanOutcome {
    let resolved = match validate_path_for_cleaning(path, false) {
        Ok(p) => p,
        Err(SafetyError::NotFound(_)) => return SingleCleanOutcome::SkippedNotFound,
        Err(err) => return SingleCleanOutcome::BlockedProtected(err.to_string()),
    };

    let bytes = measure_entry_bytes(&resolved);

    let res = if permanent {
        remove_permanently(&resolved).map_err(|e| e.to_string())
    } else {
        trash::delete(&resolved).map_err(|e| e.to_string())
    };

    match res {
        Ok(()) => SingleCleanOutcome::Cleaned(bytes),
        Err(err_msg) => SingleCleanOutcome::LockedOrBusy(format!(
            "{}: {}",
            resolved.to_string_lossy(),
            err_msg
        )),
    }
}

pub fn execute_clean(targets: &[CleanTarget], permanent: bool) -> CleanReport {
    let mut freed_bytes = 0u64;
    let mut cleaned_count = 0usize;
    let mut skipped_locked_count = 0usize;
    let mut blocked_protected_count = 0usize;
    let mut errors = Vec::new();
    let mut seen = HashSet::new();

    for target in targets {
        if !seen.insert((target.path.clone(), target.contents_only)) {
            continue;
        }

        let raw_path = Path::new(&target.path);
        let validated_container = match validate_path_for_cleaning(raw_path, target.contents_only) {
            Ok(p) => p,
            Err(SafetyError::NotFound(_)) => continue,
            Err(err) => {
                blocked_protected_count += 1;
                if errors.len() < 15 {
                    errors.push(err.to_string());
                }
                continue;
            }
        };

        if target.contents_only && validated_container.is_dir() {
            let Ok(entries) = std::fs::read_dir(&validated_container) else {
                skipped_locked_count += 1;
                continue;
            };

            for entry in entries.flatten() {
                match clean_single_item(&entry.path(), permanent) {
                    SingleCleanOutcome::Cleaned(b) => {
                        freed_bytes = freed_bytes.saturating_add(b);
                        cleaned_count += 1;
                    }
                    SingleCleanOutcome::SkippedNotFound => {}
                    SingleCleanOutcome::BlockedProtected(msg) => {
                        blocked_protected_count += 1;
                        if errors.len() < 15 {
                            errors.push(msg);
                        }
                    }
                    SingleCleanOutcome::LockedOrBusy(_) => {
                        // Active browser/OS temporary files locked by running apps are normal
                        skipped_locked_count += 1;
                    }
                }
            }
        } else {
            match clean_single_item(&validated_container, permanent) {
                SingleCleanOutcome::Cleaned(b) => {
                    freed_bytes = freed_bytes.saturating_add(b);
                    cleaned_count += 1;
                }
                SingleCleanOutcome::SkippedNotFound => {}
                SingleCleanOutcome::BlockedProtected(msg) => {
                    blocked_protected_count += 1;
                    if errors.len() < 15 {
                        errors.push(msg);
                    }
                }
                SingleCleanOutcome::LockedOrBusy(msg) => {
                    skipped_locked_count += 1;
                    if errors.len() < 15 {
                        errors.push(msg);
                    }
                }
            }
        }
    }

    CleanReport {
        freed_bytes,
        cleaned_count,
        skipped_locked_count,
        blocked_protected_count,
        permanent,
        errors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;

    #[test]
    fn cleans_contents_only_without_removing_parent_cache_dir() {
        let temp_cache = tempfile::tempdir().expect("tempdir");
        let f1 = temp_cache.path().join("chunk1.tmp");
        let sub = temp_cache.path().join("nested");
        fs::create_dir_all(&sub).unwrap();
        let f2 = sub.join("chunk2.tmp");

        File::create(&f1).unwrap().write_all(&vec![1u8; 4096]).unwrap();
        File::create(&f2).unwrap().write_all(&vec![2u8; 8192]).unwrap();

        let report = execute_clean(
            &[CleanTarget {
                path: temp_cache.path().to_string_lossy().to_string(),
                contents_only: true,
            }],
            true,
        );

        assert_eq!(report.blocked_protected_count, 0);
        assert_eq!(report.cleaned_count, 2);
        assert_eq!(report.freed_bytes, 4096 + 8192);
        // Parent folder still exists, children are gone!
        assert!(temp_cache.path().exists());
        assert!(!f1.exists());
        assert!(!sub.exists());
    }
}
