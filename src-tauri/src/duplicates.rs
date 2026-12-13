use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::models::{DuplicateFileEntry, DuplicateGroup, DuplicateScanReport};
use crate::safety::should_skip_scan_dir;

#[derive(Clone)]
struct CandidateFile {
    path: PathBuf,
    size: u64,
    modified_unix: u64,
}

fn should_skip_duplicate_dir(path: &Path) -> bool {
    if should_skip_scan_dir(path) {
        return true;
    }
    if let Some(name) = path.file_name().map(|n| n.to_string_lossy()) {
        let skip_names = [
            ".git",
            "node_modules",
            "target",
            ".cargo",
            ".rustup",
            "__pycache__",
            ".venv",
            "venv",
            "AppData",
            "Library",
        ];
        if skip_names.contains(&name.as_ref()) {
            return true;
        }
    }
    false
}

/// Stage 2: Fast sparse sample hash (reads at most 12 KB: first 4 KB, middle 4 KB, last 4 KB).
fn compute_sparse_hash(path: &Path, size: u64) -> std::io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(&size.to_le_bytes());

    let mut buf = [0u8; 4096];

    if size <= 12 * 1024 {
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
    } else {
        let n1 = file.read(&mut buf)?;
        hasher.update(&buf[..n1]);

        file.seek(SeekFrom::Start(size / 2))?;
        let n2 = file.read(&mut buf)?;
        hasher.update(&buf[..n2]);

        file.seek(SeekFrom::Start(size.saturating_sub(4096)))?;
        let n3 = file.read(&mut buf)?;
        hasher.update(&buf[..n3]);
    }

    Ok(*hasher.finalize().as_bytes())
}

/// Stage 3: Full streaming BLAKE3 cryptographic hash across the entire file.
fn compute_full_hash(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 64 * 1024];

    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }

    Ok(hasher.finalize().to_hex().to_string())
}

fn looks_like_copy_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("copy")
        || lower.contains("копия")
        || lower.contains(" (1)")
        || lower.contains(" (2)")
        || lower.contains(" (3)")
        || lower.contains("-copy")
}

pub fn find_duplicate_files(
    root_path: &str,
    min_size_kb: u64,
) -> Result<DuplicateScanReport, String> {
    let start = Instant::now();
    let root = PathBuf::from(root_path);
    if !root.exists() {
        return Err(format!("Path does not exist: {root_path}"));
    }

    let min_bytes = min_size_kb.saturating_mul(1024).max(1);

    // Stage 1: Group files by exact byte size
    let mut by_size: HashMap<u64, Vec<CandidateFile>> = HashMap::new();
    let mut scanned_files = 0u64;

    let walker = WalkDir::new(&root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            if e.file_type().is_dir() {
                !should_skip_duplicate_dir(e.path())
            } else {
                true
            }
        });

    for entry in walker.flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        scanned_files += 1;
        let size = meta.len();
        if size < min_bytes {
            continue;
        }
        let modified_unix = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        by_size.entry(size).or_default().push(CandidateFile {
            path: entry.path().to_path_buf(),
            size,
            modified_unix,
        });
    }

    let size_candidates: Vec<CandidateFile> = by_size
        .into_values()
        .filter(|group| group.len() >= 2)
        .flatten()
        .collect();

    // Stage 2: Parallel sparse sample hashing
    let sparse_hashed: Vec<((u64, [u8; 32]), CandidateFile)> = size_candidates
        .into_par_iter()
        .filter_map(|cand| {
            let h = compute_sparse_hash(&cand.path, cand.size).ok()?;
            Some(((cand.size, h), cand))
        })
        .collect();

    let mut by_sparse: HashMap<(u64, [u8; 32]), Vec<CandidateFile>> = HashMap::new();
    for (key, cand) in sparse_hashed {
        by_sparse.entry(key).or_default().push(cand);
    }

    let full_candidates: Vec<CandidateFile> = by_sparse
        .into_values()
        .filter(|group| group.len() >= 2)
        .flatten()
        .collect();

    // Stage 3: Parallel full BLAKE3 hashing only for sparse-hash collisions
    let full_hashed: Vec<((u64, String), CandidateFile)> = full_candidates
        .into_par_iter()
        .filter_map(|cand| {
            let full_hex = compute_full_hash(&cand.path).ok()?;
            Some(((cand.size, full_hex), cand))
        })
        .collect();

    let mut by_full: HashMap<(u64, String), Vec<CandidateFile>> = HashMap::new();
    for (key, cand) in full_hashed {
        by_full.entry(key).or_default().push(cand);
    }

    let mut groups: Vec<DuplicateGroup> = Vec::new();
    for ((size_bytes, hash), mut files) in by_full {
        if files.len() < 2 {
            continue;
        }

        // Smart sort: keep original first (non-"copy" filename, older timestamp, shorter path)
        files.sort_by(|a, b| {
            let a_name = a
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let b_name = b
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();

            let a_copy = looks_like_copy_name(&a_name);
            let b_copy = looks_like_copy_name(&b_name);

            a_copy
                .cmp(&b_copy)
                .then_with(|| a.modified_unix.cmp(&b.modified_unix))
                .then_with(|| a.path.as_os_str().len().cmp(&b.path.as_os_str().len()))
        });

        let reclaimable_bytes = size_bytes.saturating_mul((files.len() - 1) as u64);
        let entries: Vec<DuplicateFileEntry> = files
            .into_iter()
            .enumerate()
            .map(|(idx, f)| {
                let name = f
                    .path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let parent_dir = f
                    .path
                    .parent()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();
                DuplicateFileEntry {
                    path: f.path.to_string_lossy().to_string(),
                    name,
                    parent_dir,
                    modified_unix: f.modified_unix,
                    keep_original: idx == 0,
                }
            })
            .collect();

        groups.push(DuplicateGroup {
            hash: hash[..16].to_string(),
            size_bytes,
            reclaimable_bytes,
            files: entries,
        });
    }

    groups.sort_by(|a, b| b.reclaimable_bytes.cmp(&a.reclaimable_bytes));
    groups.truncate(200);

    let total_reclaimable_bytes = groups.iter().map(|g| g.reclaimable_bytes).sum();
    let total_duplicate_files = groups.iter().map(|g| g.files.len() - 1).sum();

    Ok(DuplicateScanReport {
        root_path: root.to_string_lossy().to_string(),
        groups,
        total_reclaimable_bytes,
        total_duplicate_files,
        scanned_files,
        scan_duration_ms: start.elapsed().as_millis() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn finds_exact_duplicates_and_protects_original() {
        let dir = tempfile::tempdir().expect("tempdir");
        let payload = vec![42u8; 20 * 1024]; // 20 KB

        let orig = dir.path().join("photo.jpg");
        let copy1 = dir.path().join("photo (1).jpg");
        let unique = dir.path().join("other.jpg");

        File::create(&orig).unwrap().write_all(&payload).unwrap();
        File::create(&copy1).unwrap().write_all(&payload).unwrap();
        File::create(&unique)
            .unwrap()
            .write_all(&vec![99u8; 20 * 1024])
            .unwrap();

        let report = find_duplicate_files(&dir.path().to_string_lossy(), 1).expect("scan ok");
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.total_duplicate_files, 1);
        assert_eq!(report.total_reclaimable_bytes, 20 * 1024);

        let group = &report.groups[0];
        assert!(group.files[0].keep_original);
        assert_eq!(group.files[0].name, "photo.jpg");
        assert!(!group.files[1].keep_original);
        assert_eq!(group.files[1].name, "photo (1).jpg");
    }
}
