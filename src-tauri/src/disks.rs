use sysinfo::{DiskKind, Disks, System};

use crate::models::{DiskInfo, QuickLocation, SystemOverview};

pub fn collect_system_overview() -> SystemOverview {
    let sys_disks = Disks::new_with_refreshed_list();
    let mut disks = Vec::new();
    let mut seen_mounts = std::collections::HashSet::new();

    for disk in &sys_disks {
        let total_bytes = disk.total_space();
        if total_bytes == 0 {
            continue;
        }
        let mount_point = disk.mount_point().to_string_lossy().to_string();
        if !seen_mounts.insert(mount_point.clone()) {
            continue;
        }

        let available_bytes = disk.available_space();
        let used_bytes = total_bytes.saturating_sub(available_bytes);
        let usage_percent = if total_bytes > 0 {
            ((used_bytes as f64 / total_bytes as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };

        let kind = if disk.is_removable() {
            "Removable".to_string()
        } else {
            match disk.kind() {
                DiskKind::SSD => "SSD".to_string(),
                DiskKind::HDD => "HDD".to_string(),
                DiskKind::Unknown(_) => "Drive".to_string(),
            }
        };

        let raw_name = disk.name().to_string_lossy().trim().to_string();
        let name = if raw_name.is_empty() {
            mount_point.clone()
        } else {
            raw_name
        };

        let file_system = disk.file_system().to_string_lossy().to_string();

        disks.push(DiskInfo {
            name,
            mount_point,
            file_system,
            kind,
            total_bytes,
            available_bytes,
            used_bytes,
            usage_percent,
        });
    }

    let mut quick_locations = Vec::new();
    let candidates = [
        ("home", "Home Folder", "Домашняя папка", dirs::home_dir()),
        ("downloads", "Downloads", "Загрузки", dirs::download_dir()),
        ("desktop", "Desktop", "Рабочий стол", dirs::desktop_dir()),
        ("documents", "Documents", "Документы", dirs::document_dir()),
        ("videos", "Videos", "Видео", dirs::video_dir()),
        ("pictures", "Pictures", "Изображения", dirs::picture_dir()),
    ];

    for (id, label_en, label_ru, maybe_dir) in candidates {
        if let Some(dir) = maybe_dir {
            if dir.exists() {
                quick_locations.push(QuickLocation {
                    id: id.to_string(),
                    label_en: label_en.to_string(),
                    label_ru: label_ru.to_string(),
                    path: dir.to_string_lossy().to_string(),
                });
            }
        }
    }

    let os_name = System::long_os_version()
        .or_else(System::name)
        .unwrap_or_else(|| std::env::consts::OS.to_string());
    let host_name = System::host_name().unwrap_or_else(|| "Local PC".to_string());

    SystemOverview {
        os_name,
        host_name,
        disks,
        quick_locations,
    }
}
