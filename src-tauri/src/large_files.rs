use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::models::{FolderSizeEntry, LargeFileEntry, SpaceScanReport};
use crate::safety::should_skip_scan_dir;

fn classify_extension(ext: &str) -> &'static str {
    match ext {
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "flv" | "m4v" => "video",
        "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "zst" => "archive",
        "exe" | "msi" | "dmg" | "pkg" | "iso" | "img" | "deb" | "rpm" | "appimage" => "installer",
        "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" => "audio",
        "jpg" | "jpeg" | "png" | "webp" | "heic" | "raw" | "psd" | "tiff" | "bmp" => "image",
        "pdf" | "docx" | "pptx" | "xlsx" | "doc" | "ppt" | "xls" | "csv" | "sqlite" | "db" => {
            "document"
        }
        _ => "other",
    }
}

struct SubtreeScanResult {
    folder_entry: Option<FolderSizeEntry>,
    large_files: Vec<LargeFileEntry>,
    total_bytes: u64,
    total_files: u64,
}

fn scan_subtree(path: &Path, min_size_bytes: u64, is_folder_child: bool) -> SubtreeScanResult {
    let mut large_files = Vec::new();
    let mut total_bytes = 0u64;
    let mut total_files = 0u64;

    if path.is_file() {
        if let Ok(meta) = path.metadata() {
            let size = meta.len();
            total_bytes = size;
            total_files = 1;
            if size >= min_size_bytes {
                if let Some(entry) = build_large_file_entry(path, &meta, size) {
                    large_files.push(entry);
                }
            }
        }
        return SubtreeScanResult {
            folder_entry: None,
            large_files,
            total_bytes,
            total_files,
        };
    }

    let walker = WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            if e.file_type().is_dir() {
                !should_skip_scan_dir(e.path())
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
        let size = meta.len();
        total_bytes = total_bytes.saturating_add(size);
        total_files += 1;

        if size >= min_size_bytes {
            if let Some(lf) = build_large_file_entry(entry.path(), &meta, size) {
                large_files.push(lf);
            }
        }
    }

    let folder_entry = if is_folder_child && total_bytes > 0 {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());
        Some(FolderSizeEntry {
            path: path.to_string_lossy().to_string(),
            name,
            size_bytes: total_bytes,
            file_count: total_files,
            share_percent: 0.0,
        })
    } else {
        None
    };

    SubtreeScanResult {
        folder_entry,
        large_files,
        total_bytes,
        total_files,
    }
}

fn build_large_file_entry(
    path: &Path,
    meta: &std::fs::Metadata,
    size_bytes: u64,
) -> Option<LargeFileEntry> {
    let name = path.file_name()?.to_string_lossy().to_string();
    let parent_dir = path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let kind = classify_extension(&extension).to_string();
    let modified_unix = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    Some(LargeFileEntry {
        path: path.to_string_lossy().to_string(),
        name,
        parent_dir,
        size_bytes,
        modified_unix,
        kind,
        extension,
    })
}

pub fn scan_space_and_large_files(
    root_path: &str,
    min_size_mb: u64,
) -> Result<SpaceScanReport, String> {
    let start = Instant::now();
    let root = PathBuf::from(root_path);
    if !root.exists() {
        return Err(format!("Path does not exist: {root_path}"));
    }

    let min_size_bytes = min_size_mb.max(1) * 1024 * 1024;

    let children: Vec<PathBuf> = std::fs::read_dir(&root)
        .map_err(|e| format!("Cannot read directory {root_path}: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| !(p.is_dir() && should_skip_scan_dir(p)))
        .collect();

    // Parallelize across top-level children via Rayon so SSDs/NVMe scan at gigabytes per second!
    let results: Vec<SubtreeScanResult> = children
        .par_iter()
        .map(|child| scan_subtree(child, min_size_bytes, child.is_dir()))
        .collect();

    let mut total_scanned_bytes = 0u64;
    let mut total_scanned_files = 0u64;
    let mut all_large_files = Vec::new();
    let mut top_folders = Vec::new();

    for res in results {
        total_scanned_bytes = total_scanned_bytes.saturating_add(res.total_bytes);
        total_scanned_files = total_scanned_files.saturating_add(res.total_files);
        all_large_files.extend(res.large_files);
        if let Some(folder) = res.folder_entry {
            top_folders.push(folder);
        }
    }

    // Sort & cap top largest files (keep top 250)
    all_large_files.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    all_large_files.truncate(250);

    // Compute folder percentage share and keep top 25 heaviest folders
    top_folders.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    for folder in &mut top_folders {
        if total_scanned_bytes > 0 {
            folder.share_percent =
                ((folder.size_bytes as f64 / total_scanned_bytes as f64) * 1000.0).round() / 10.0;
        }
    }
    top_folders.truncate(25);

    // Deduplicate paths if any symlinks/hardlinks slipped in
    let mut seen = HashMap::new();
    all_large_files.retain(|f| seen.insert(f.path.clone(), ()).is_none());

    Ok(SpaceScanReport {
        root_path: root.to_string_lossy().to_string(),
        large_files: all_large_files,
        top_folders,
        total_scanned_bytes,
        total_scanned_files,
        scan_duration_ms: start.elapsed().as_millis() as u64,
    })
}
