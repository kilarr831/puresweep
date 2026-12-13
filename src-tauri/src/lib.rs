pub mod cleaner;
pub mod disks;
pub mod duplicates;
pub mod junk;
pub mod large_files;
pub mod models;
pub mod safety;

use std::path::Path;
use std::process::Command;

use models::{
    CleanReport, CleanTarget, DuplicateScanReport, JunkScanReport, SpaceScanReport, SystemOverview,
};

#[tauri::command]
async fn get_system_overview() -> Result<SystemOverview, String> {
    tauri::async_runtime::spawn_blocking(disks::collect_system_overview)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn scan_junk() -> Result<JunkScanReport, String> {
    tauri::async_runtime::spawn_blocking(junk::run_junk_scan)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn scan_large_files(root_path: String, min_size_mb: u64) -> Result<SpaceScanReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        large_files::scan_space_and_large_files(&root_path, min_size_mb)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn scan_duplicates(
    root_path: String,
    min_size_kb: u64,
) -> Result<DuplicateScanReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        duplicates::find_duplicate_files(&root_path, min_size_kb)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn clean_items(targets: Vec<CleanTarget>, permanent: bool) -> Result<CleanReport, String> {
    tauri::async_runtime::spawn_blocking(move || cleaner::execute_clean(&targets, permanent))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn reveal_in_folder(path: String) -> Result<(), String> {
    let target = Path::new(&path);
    if !target.exists() {
        return Err(format!("Path does not exist: {path}"));
    }

    #[cfg(target_os = "windows")]
    {
        let win_path = path.replace('/', "\\");
        if target.is_dir() {
            Command::new("explorer")
                .arg(&win_path)
                .spawn()
                .map_err(|e| e.to_string())?;
        } else {
            Command::new("explorer")
                .arg(format!("/select,{win_path}"))
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        let folder = if target.is_dir() {
            target
        } else {
            target.parent().unwrap_or(target)
        };
        Command::new("xdg-open")
            .arg(folder)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            get_system_overview,
            scan_junk,
            scan_large_files,
            scan_duplicates,
            clean_items,
            reveal_in_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PureSweep application");
}
