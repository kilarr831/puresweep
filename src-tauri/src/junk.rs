use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::models::{JunkItem, JunkScanReport};

struct JunkRule {
    id: &'static str,
    category: &'static str,
    title_en: &'static str,
    title_ru: &'static str,
    description_en: &'static str,
    description_ru: &'static str,
    safety_note_en: &'static str,
    safety_note_ru: &'static str,
    paths: Vec<PathBuf>,
    contents_only: bool,
    recommended: bool,
}

fn measure_paths(paths: &[PathBuf]) -> (u64, u64, Vec<String>) {
    let mut total_bytes = 0u64;
    let mut file_count = 0u64;
    let mut existing = Vec::new();

    for p in paths {
        if !p.exists() {
            continue;
        }
        if p.is_file() {
            if let Ok(meta) = p.metadata() {
                total_bytes = total_bytes.saturating_add(meta.len());
                file_count += 1;
                existing.push(p.to_string_lossy().to_string());
            }
        } else if p.is_dir() {
            let mut dir_bytes = 0u64;
            let mut dir_files = 0u64;
            for entry in WalkDir::new(p).follow_links(false).into_iter().flatten() {
                if entry.file_type().is_file() {
                    if let Ok(meta) = entry.metadata() {
                        dir_bytes = dir_bytes.saturating_add(meta.len());
                        dir_files += 1;
                    }
                }
            }
            if dir_bytes > 0 {
                total_bytes = total_bytes.saturating_add(dir_bytes);
                file_count = file_count.saturating_add(dir_files);
                existing.push(p.to_string_lossy().to_string());
            }
        }
    }

    (total_bytes, file_count, existing)
}

/// Expands Chromium browser profile cache directories (`Default`, `Profile 1`, `Profile 2`, ...).
fn chromium_cache_dirs(user_data_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if !user_data_dir.is_dir() {
        return dirs;
    }

    let sub_caches = ["Cache", "Code Cache", "GPUCache", "Service Worker/CacheStorage"];

    if let Ok(entries) = std::fs::read_dir(user_data_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "Default" || name.starts_with("Profile ") || name == "System Profile" {
                let profile_path = entry.path();
                for sub in sub_caches {
                    let candidate = profile_path.join(sub);
                    if candidate.exists() {
                        dirs.push(candidate);
                    }
                }
            }
        }
    }

    let shader_cache = user_data_dir.join("ShaderCache");
    if shader_cache.exists() {
        dirs.push(shader_cache);
    }
    let gr_shader_cache = user_data_dir.join("GrShaderCache");
    if gr_shader_cache.exists() {
        dirs.push(gr_shader_cache);
    }

    dirs
}

fn firefox_cache_dirs(profiles_root: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if !profiles_root.is_dir() {
        return dirs;
    }
    if let Ok(entries) = std::fs::read_dir(profiles_root) {
        for entry in entries.flatten() {
            let c2 = entry.path().join("cache2");
            if c2.exists() {
                dirs.push(c2);
            }
        }
    }
    dirs
}

fn build_junk_rules() -> Vec<JunkRule> {
    let mut rules = Vec::new();

    let local_data = dirs::data_local_dir();
    let roaming_data = dirs::config_dir();
    let cache_root = dirs::cache_dir();
    let home = dirs::home_dir();

    // 1. System Temporary Files
    let temp_dir = std::env::temp_dir();
    rules.push(JunkRule {
        id: "system_temp",
        category: "system_temp",
        title_en: "System & App Temporary Files",
        title_ru: "Временные файлы системы и программ",
        description_en: "Leftover temporary files created during app runs, updates, and extractions.",
        description_ru: "Временные файлы, оставшиеся после работы программ, обновлений и распаковки.",
        safety_note_en: "100% safe. Active locked files are automatically skipped.",
        safety_note_ru: "100% безопасно. Занятые открытыми программами файлы аккуратно пропускаются.",
        paths: vec![temp_dir],
        contents_only: true,
        recommended: true,
    });

    // Crash dumps & shader caches
    if let Some(ref local) = local_data {
        let crash_dumps = local.join("CrashDumps");
        if crash_dumps.exists() {
            rules.push(JunkRule {
                id: "crash_dumps",
                category: "system_temp",
                title_en: "Application Crash Dumps",
                title_ru: "Дампы падений программ (CrashDumps)",
                description_en: "Memory dump files saved when applications crashed in the past.",
                description_ru: "Тяжёлые отчёты памяти, сохранённые при прошлых вылетах приложений.",
                safety_note_en: "Safe to clean unless you are debugging a recent crash.",
                safety_note_ru: "Безопасно для удаления, не влияет на работу программ.",
                paths: vec![crash_dumps],
                contents_only: true,
                recommended: true,
            });
        }

        let d3d_cache = local.join("D3DSCache");
        let mut gpu_paths = Vec::new();
        if d3d_cache.exists() {
            gpu_paths.push(d3d_cache);
        }
        let nv_dx = local.join("NVIDIA").join("DXCache");
        let nv_gl = local.join("NVIDIA").join("GLCache");
        if nv_dx.exists() {
            gpu_paths.push(nv_dx);
        }
        if nv_gl.exists() {
            gpu_paths.push(nv_gl);
        }
        if !gpu_paths.is_empty() {
            rules.push(JunkRule {
                id: "gpu_shader_cache",
                category: "dev_gaming",
                title_en: "DirectX & GPU Shader Cache",
                title_ru: "Кэш шейдеров DirectX и видеокарты",
                description_en: "Compiled graphics shaders from old games and 3D apps.",
                description_ru: "Скомпилированные графические шейдеры старых игр и 3D-программ.",
                safety_note_en: "Safe to clean; active games rebuild needed shaders automatically.",
                safety_note_ru: "Безопасно: нужные шейдеры пересоздаются играми автоматически.",
                paths: gpu_paths,
                contents_only: true,
                recommended: true,
            });
        }

        let inet_cache = local
            .join("Microsoft")
            .join("Windows")
            .join("INetCache")
            .join("IE");
        if inet_cache.exists() {
            rules.push(JunkRule {
                id: "win_inet_cache",
                category: "system_temp",
                title_en: "Windows Web & Thumbnail Cache",
                title_ru: "Системный веб-кэш Windows",
                description_en: "Temporary network files cached by Windows desktop widgets and apps.",
                description_ru: "Временные сетевые файлы системных компонентов и виджетов Windows.",
                safety_note_en: "Safe to clean.",
                safety_note_ru: "Безопасно для удаления.",
                paths: vec![inet_cache],
                contents_only: true,
                recommended: true,
            });
        }
    }

    // 2. Browsers (Chrome, Edge, Brave, Opera, Yandex, Firefox)
    let mut browser_candidates: Vec<(
        &'static str,
        &'static str,
        &'static str,
        Vec<PathBuf>,
    )> = Vec::new();

    if let Some(ref local) = local_data {
        browser_candidates.push((
            "chrome_cache",
            "Google Chrome Cache",
            "Кэш Google Chrome",
            chromium_cache_dirs(&local.join("Google").join("Chrome").join("User Data")),
        ));
        browser_candidates.push((
            "edge_cache",
            "Microsoft Edge Cache",
            "Кэш Microsoft Edge",
            chromium_cache_dirs(&local.join("Microsoft").join("Edge").join("User Data")),
        ));
        browser_candidates.push((
            "brave_cache",
            "Brave Browser Cache",
            "Кэш браузера Brave",
            chromium_cache_dirs(
                &local
                    .join("BraveSoftware")
                    .join("Brave-Browser")
                    .join("User Data"),
            ),
        ));
        browser_candidates.push((
            "yandex_cache",
            "Yandex Browser Cache",
            "Кэш Яндекс Браузера",
            chromium_cache_dirs(
                &local
                    .join("Yandex")
                    .join("YandexBrowser")
                    .join("User Data"),
            ),
        ));
        browser_candidates.push((
            "firefox_cache",
            "Mozilla Firefox Cache",
            "Кэш Mozilla Firefox",
            firefox_cache_dirs(&local.join("Mozilla").join("Firefox").join("Profiles")),
        ));
    }

    if let Some(ref cache) = cache_root {
        // macOS & Linux browser cache locations
        if cfg!(not(target_os = "windows")) {
            browser_candidates.push((
                "chrome_cache_unix",
                "Google Chrome Cache",
                "Кэш Google Chrome",
                vec![
                    cache.join("google-chrome"),
                    cache.join("Google").join("Chrome"),
                ],
            ));
            browser_candidates.push((
                "firefox_cache_unix",
                "Mozilla Firefox Cache",
                "Кэш Mozilla Firefox",
                vec![cache.join("mozilla").join("firefox"), cache.join("Firefox")],
            ));
        }
    }

    if let Some(ref local) = local_data {
        let opera_dirs = vec![
            local.join("Opera Software").join("Opera Stable").join("Cache"),
            local.join("Opera Software").join("Opera GX Stable").join("Cache"),
        ];
        browser_candidates.push(("opera_cache", "Opera / Opera GX Cache", "Кэш Opera / Opera GX", opera_dirs));
    }

    for (id, title_en, title_ru, paths) in browser_candidates {
        if !paths.is_empty() {
            rules.push(JunkRule {
                id,
                category: "browsers",
                title_en,
                title_ru,
                description_en: "Cached images, scripts, and media chunks from visited websites.",
                description_ru: "Кэшированные картинки, скрипты и медиафайлы с посещённых сайтов.",
                safety_note_en: "Logins, passwords, cookies, bookmarks & open tabs stay 100% untouched.",
                safety_note_ru: "Пароли, аккаунты, куки, закладки и открытые вкладки НЕ затрагиваются.",
                paths,
                contents_only: true,
                recommended: true,
            });
        }
    }

    // 3. Messengers & Media Apps (Telegram, Discord, Slack, Spotify, VS Code)
    if let Some(ref roaming) = roaming_data {
        // Telegram Desktop
        let tg_roots = [
            roaming.join("Telegram Desktop").join("tdata").join("user_data").join("cache"),
            roaming.join("Telegram Desktop").join("tdata").join("user_data").join("media_cache"),
        ];
        let existing_tg: Vec<PathBuf> = tg_roots.into_iter().filter(|p| p.exists()).collect();
        if !existing_tg.is_empty() {
            rules.push(JunkRule {
                id: "telegram_cache",
                category: "messengers",
                title_en: "Telegram Desktop Media Cache",
                title_ru: "Медиа-кэш Telegram Desktop",
                description_en: "Downloaded photos, videos, and voice previews from Telegram chats.",
                description_ru: "Скачанные фото, видео и кружочки из чатов и каналов Telegram.",
                safety_note_en: "Chats stay in Telegram Cloud and re-download on demand.",
                safety_note_ru: "Чаты и файлы остаются в облаке Telegram и подгружаются при открытии.",
                paths: existing_tg,
                contents_only: true,
                recommended: true,
            });
        }

        // Discord
        let discord_dirs: Vec<PathBuf> = ["Cache", "Code Cache", "GPUCache"]
            .iter()
            .map(|s| roaming.join("discord").join(s))
            .filter(|p| p.exists())
            .collect();
        if !discord_dirs.is_empty() {
            rules.push(JunkRule {
                id: "discord_cache",
                category: "messengers",
                title_en: "Discord Media & App Cache",
                title_ru: "Кэш медиа и интерфейса Discord",
                description_en: "Cached avatars, GIFs, video previews, and web assets in Discord.",
                description_ru: "Кэшированные аватарки, гифки, превью и медиа из серверов Discord.",
                safety_note_en: "Account session and settings remain completely intact.",
                safety_note_ru: "Аккаунт и все настройки Discord остаются на месте.",
                paths: discord_dirs,
                contents_only: true,
                recommended: true,
            });
        }

        // Slack
        let slack_dirs: Vec<PathBuf> = ["Cache", "Code Cache", "GPUCache"]
            .iter()
            .map(|s| roaming.join("Slack").join(s))
            .filter(|p| p.exists())
            .collect();
        if !slack_dirs.is_empty() {
            rules.push(JunkRule {
                id: "slack_cache",
                category: "messengers",
                title_en: "Slack Workspace Cache",
                title_ru: "Кэш мессенджера Slack",
                description_en: "Temporary workspace media and webview cache files.",
                description_ru: "Временные файлы рабочих пространств и медиа Slack.",
                safety_note_en: "Logins and workspace messages stay intact.",
                safety_note_ru: "Вход в аккаунт и переписки сохраняются.",
                paths: slack_dirs,
                contents_only: true,
                recommended: true,
            });
        }

        // VS Code caches
        let vscode_dirs: Vec<PathBuf> = ["Cache", "CachedData", "CachedExtensionVSIXs", "Code Cache", "GPUCache"]
            .iter()
            .map(|s| roaming.join("Code").join(s))
            .filter(|p| p.exists())
            .collect();
        if !vscode_dirs.is_empty() {
            rules.push(JunkRule {
                id: "vscode_cache",
                category: "dev_gaming",
                title_en: "VS Code Old Update & Extension Cache",
                title_ru: "Кэш обновлений и расширений VS Code",
                description_en: "Old VSIX extension installers and bytecode cache.",
                description_ru: "Старые пакеты установки расширений и кэш редактора VS Code.",
                safety_note_en: "Your extensions, settings, and projects are untouched.",
                safety_note_ru: "Ваши проекты, настройки и расширения не затрагиваются.",
                paths: vscode_dirs,
                contents_only: true,
                recommended: true,
            });
        }
    }

    if let Some(ref local) = local_data {
        let spotify_dirs: Vec<PathBuf> = ["Storage", "Data"]
            .iter()
            .map(|s| local.join("Spotify").join(s))
            .filter(|p| p.exists())
            .collect();
        if !spotify_dirs.is_empty() {
            rules.push(JunkRule {
                id: "spotify_cache",
                category: "messengers",
                title_en: "Spotify Streaming Cache",
                title_ru: "Аудио-кэш Spotify",
                description_en: "Cached song chunks stored locally while streaming music.",
                description_ru: "Локальный кэш прослушанных треков и обложек Spotify.",
                safety_note_en: "Playlists and account stay untouched.",
                safety_note_ru: "Плейлисты и аккаунт остаются в целости.",
                paths: spotify_dirs,
                contents_only: true,
                recommended: true,
            });
        }

        // Optional Dev Package Caches (unchecked by default so devs opt in intentionally)
        let npm_cache = local.join("npm-cache").join("_cacache");
        if npm_cache.exists() {
            rules.push(JunkRule {
                id: "npm_cache",
                category: "dev_gaming",
                title_en: "Node.js (npm) Downloaded Tarball Cache",
                title_ru: "Кэш скачанных пакетов Node.js (npm)",
                description_en: "Archived npm package tarballs stored for offline reinstall.",
                description_ru: "Архивы ранее скачанных npm-пакетов на диске.",
                safety_note_en: "Safe to clean; node_modules in projects are NOT touched.",
                safety_note_ru: "Безопасно: папки node_modules в проектах НЕ удаляются.",
                paths: vec![npm_cache],
                contents_only: true,
                recommended: false,
            });
        }

        let pip_cache = local.join("pip").join("Cache");
        if pip_cache.exists() {
            rules.push(JunkRule {
                id: "pip_cache",
                category: "dev_gaming",
                title_en: "Python (pip) Wheel Cache",
                title_ru: "Кэш пакетов Python (pip)",
                description_en: "Cached wheel archives from past `pip install` commands.",
                description_ru: "Сохранённые архивы пакетов после запусков `pip install`.",
                safety_note_en: "Installed Python libraries are untouched.",
                safety_note_ru: "Установленные библиотеки Python не затрагиваются.",
                paths: vec![pip_cache],
                contents_only: true,
                recommended: false,
            });
        }
    }

    if let Some(ref home_dir) = home {
        let cargo_cache = home_dir.join(".cargo").join("registry").join("cache");
        if cargo_cache.exists() {
            rules.push(JunkRule {
                id: "cargo_cache",
                category: "dev_gaming",
                title_en: "Rust Cargo Crate Tarball Cache",
                title_ru: "Кэш скачанных крейтов Rust (Cargo)",
                description_en: "Compressed `.crate` archives from previous Rust builds.",
                description_ru: "Сжатые архивы `.crate` от прошлых сборок на Rust.",
                safety_note_en: "Toolchains and projects remain completely intact.",
                safety_note_ru: "Сам компилятор и ваши проекты остаются нетронутыми.",
                paths: vec![cargo_cache],
                contents_only: true,
                recommended: false,
            });
        }
    }

    rules
}

fn scan_downloads_installers() -> Vec<JunkItem> {
    let mut result = Vec::new();
    let Some(downloads) = dirs::download_dir() else {
        return result;
    };
    if !downloads.is_dir() {
        return result;
    }

    let now = SystemTime::now();
    let seven_days_secs = 7 * 24 * 3600;
    let installer_exts = ["exe", "msi", "dmg", "pkg", "deb", "rpm", "appimage"];

    let mut old_installers = Vec::new();
    let mut old_bytes = 0u64;

    let mut recent_installers = Vec::new();
    let mut recent_bytes = 0u64;

    for entry in WalkDir::new(&downloads)
        .max_depth(2)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        if !installer_exts.contains(&ext.as_str()) {
            continue;
        }

        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let size = meta.len();
        if size < 512 * 1024 {
            continue;
        }

        let age_secs = meta
            .modified()
            .ok()
            .and_then(|m| now.duration_since(m).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        if age_secs >= seven_days_secs {
            old_bytes = old_bytes.saturating_add(size);
            old_installers.push(path.to_string_lossy().to_string());
        } else {
            recent_bytes = recent_bytes.saturating_add(size);
            recent_installers.push(path.to_string_lossy().to_string());
        }
    }

    if !old_installers.is_empty() {
        result.push(JunkItem {
            id: "downloads_old_installers".to_string(),
            category: "installers".to_string(),
            title_en: "Forgotten Installers in Downloads (> 7 days)".to_string(),
            title_ru: "Забытые установщики в «Загрузках» (старше 7 дней)".to_string(),
            description_en: "Setup files (.exe, .msi, .dmg) left behind in Downloads after installing apps.".to_string(),
            description_ru: "Установочные файлы (.exe, .msi, .dmg), оставшиеся в Загрузках после установки программ.".to_string(),
            safety_note_en: "Moves setup installers to Recycle Bin; installed apps keep working normally.".to_string(),
            safety_note_ru: "Переносит только установщики в Корзину — сами установленные программы работают как обычно.".to_string(),
            path: downloads.to_string_lossy().to_string(),
            file_count: old_installers.len() as u64,
            target_paths: old_installers,
            contents_only: false,
            size_bytes: old_bytes,
            recommended: true,
        });
    }

    if !recent_installers.is_empty() {
        result.push(JunkItem {
            id: "downloads_recent_installers".to_string(),
            category: "installers".to_string(),
            title_en: "Recent Installers in Downloads (< 7 days)".to_string(),
            title_ru: "Недавние установщики в «Загрузках» (младше 7 дней)".to_string(),
            description_en: "Recently downloaded setup files (unchecked by default just in case you still need them).".to_string(),
            description_ru: "Недавно скачанные установщики (по умолчанию галочка снята, вдруг вы ещё не установили их).".to_string(),
            safety_note_en: "Unchecked by default for safety. Check only if already installed.".to_string(),
            safety_note_ru: "Галочка снята для безопасности. Отметьте, если программа уже установлена.".to_string(),
            path: downloads.to_string_lossy().to_string(),
            file_count: recent_installers.len() as u64,
            target_paths: recent_installers,
            contents_only: false,
            size_bytes: recent_bytes,
            recommended: false,
        });
    }

    result
}

pub fn run_junk_scan() -> JunkScanReport {
    let start = Instant::now();
    let rules = build_junk_rules();

    let mut items: Vec<JunkItem> = rules
        .into_par_iter()
        .filter_map(|rule| {
            let (size_bytes, file_count, existing_paths) = measure_paths(&rule.paths);
            if size_bytes == 0 || existing_paths.is_empty() {
                return None;
            }
            let display_path = existing_paths[0].clone();
            Some(JunkItem {
                id: rule.id.to_string(),
                category: rule.category.to_string(),
                title_en: rule.title_en.to_string(),
                title_ru: rule.title_ru.to_string(),
                description_en: rule.description_en.to_string(),
                description_ru: rule.description_ru.to_string(),
                safety_note_en: rule.safety_note_en.to_string(),
                safety_note_ru: rule.safety_note_ru.to_string(),
                path: display_path,
                target_paths: existing_paths,
                contents_only: rule.contents_only,
                size_bytes,
                file_count,
                recommended: rule.recommended,
            })
        })
        .collect();

    items.extend(scan_downloads_installers());
    items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));

    let total_bytes = items.iter().map(|i| i.size_bytes).sum();
    let recommended_bytes = items
        .iter()
        .filter(|i| i.recommended)
        .map(|i| i.size_bytes)
        .sum();
    let total_files = items.iter().map(|i| i.file_count).sum();

    JunkScanReport {
        items,
        total_bytes,
        recommended_bytes,
        total_files,
        scan_duration_ms: start.elapsed().as_millis() as u64,
    }
}
