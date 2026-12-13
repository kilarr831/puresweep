use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub kind: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub usage_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickLocation {
    pub id: String,
    pub label_en: String,
    pub label_ru: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemOverview {
    pub os_name: String,
    pub host_name: String,
    pub disks: Vec<DiskInfo>,
    pub quick_locations: Vec<QuickLocation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JunkItem {
    pub id: String,
    pub category: String,
    pub title_en: String,
    pub title_ru: String,
    pub description_en: String,
    pub description_ru: String,
    pub safety_note_en: String,
    pub safety_note_ru: String,
    pub path: String,
    pub target_paths: Vec<String>,
    pub contents_only: bool,
    pub size_bytes: u64,
    pub file_count: u64,
    pub recommended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JunkScanReport {
    pub items: Vec<JunkItem>,
    pub total_bytes: u64,
    pub recommended_bytes: u64,
    pub total_files: u64,
    pub scan_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LargeFileEntry {
    pub path: String,
    pub name: String,
    pub parent_dir: String,
    pub size_bytes: u64,
    pub modified_unix: u64,
    pub kind: String,
    pub extension: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderSizeEntry {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub share_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceScanReport {
    pub root_path: String,
    pub large_files: Vec<LargeFileEntry>,
    pub top_folders: Vec<FolderSizeEntry>,
    pub total_scanned_bytes: u64,
    pub total_scanned_files: u64,
    pub scan_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateFileEntry {
    pub path: String,
    pub name: String,
    pub parent_dir: String,
    pub modified_unix: u64,
    pub keep_original: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateGroup {
    pub hash: String,
    pub size_bytes: u64,
    pub reclaimable_bytes: u64,
    pub files: Vec<DuplicateFileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateScanReport {
    pub root_path: String,
    pub groups: Vec<DuplicateGroup>,
    pub total_reclaimable_bytes: u64,
    pub total_duplicate_files: usize,
    pub scanned_files: u64,
    pub scan_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanTarget {
    pub path: String,
    pub contents_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanReport {
    pub freed_bytes: u64,
    pub cleaned_count: usize,
    pub skipped_locked_count: usize,
    pub blocked_protected_count: usize,
    pub permanent: bool,
    pub errors: Vec<String>,
}
