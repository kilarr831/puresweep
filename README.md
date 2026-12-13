<div align="center">
  <img src="public/logo.svg" width="96" height="96" alt="PureSweep Logo" />
  <h1>PureSweep</h1>
  <p><strong>Blazing-fast, open-source disk cleaner & space analyzer with a human face.</strong></p>
  <p>Built with 🦀 <strong>Rust</strong> & ⚡ <strong>Tauri v2</strong> — ~10 MB binary, zero telemetry, zero ads, zero paywalls.</p>

  <p>
    <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-10b981.svg" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/built_with-Rust_%26_Tauri_v2-06b6d4.svg" alt="Built with Rust & Tauri v2" />
    <img src="https://img.shields.io/badge/platform-Windows_%7C_macOS_%7C_Linux-3b82f6.svg" alt="Cross Platform" />
    <a href="./README.ru.md"><img src="https://img.shields.io/badge/docs-Русский-f59e0b.svg" alt="Русская документация" /></a>
  </p>
</div>

---

## Why PureSweep?

Most disk utilities fall into one of two painful extremes:
1. **Bloated commercial "PC cleaners"** with aggressive subscription paywalls, background telemetry daemons, and scareware popups.
2. **1990s power-user tools** (`WinDirStat`, raw CLI tools) that terrify everyday users with cryptic system trees where one wrong click breaks the OS.

**PureSweep** brings a sleek, human-friendly **CleanMyMac-grade experience** to **Windows, macOS, and Linux** — powered by a fearless multithreaded Rust core and 100% free & open-source under the MIT License.

---

## ✨ Key Features

- **⚡ Multi-Core Smart Junk & Cache Scanner (`Rayon`)**
  - Safely detects gigabytes of browser caches (**Chrome, Edge, Brave, Firefox, Opera, Yandex** across all user profiles) *without* touching passwords, cookies, bookmarks, or open tabs.
  - Cleans messenger & media caches (**Telegram Desktop, Discord, Slack, Spotify**), GPU shader caches (**DirectX, NVIDIA**), system `%TEMP%` leftovers, crash dumps, and forgotten installers (`> 7 days old`) in `Downloads`.
  - Plain-language explanations on every single card so anyone understands what is being cleaned.
- **🔭 Space Lens & Large File Analyzer**
  - Scans hundreds of thousands of files per second across all CPU cores.
  - Visual breakdown of the heaviest subfolders + instant filtering for forgotten `.mp4` videos, `.iso` images, `.zip`/`.7z` archives, and old installers.
- **🧬 3-Stage Parallel `BLAKE3` Duplicate Finder**
  - Finds exact duplicate files at NVMe speed without reading your whole drive:
    1. **Stage 1:** Instant byte-size grouping (eliminates >95% of files with zero disk reads).
    2. **Stage 2:** Parallel 12 KB sparse sample hash (`first 4 KB + middle 4 KB + last 4 KB`).
    3. **Stage 3:** Full streaming `BLAKE3` cryptographic hash only on matching candidates.
  - **Original-Safe Lock:** Automatically keeps the original file locked/unchecked so you can never accidentally delete all copies of a photo or document.
- **🛡️ Kernel-Boundary OS Safety Shield & Recycle Bin Mode**
  - **Safe by default:** Moves items to the native OS **Recycle Bin / Trash** (`trash` crate) so anything can be restored in one click, with an optional **Permanent Delete** toggle when disk space is critically full.
  - **Hardcoded OS Shield (`safety.rs`):** Strictly blocks critical OS trees (`C:\Windows`, `Program Files`, `/System`, `/usr`, `/etc`, drive roots, and primary user library containers) at the Rust backend boundary.
  - **Graceful Lock Handling:** Running browsers or apps holding active file locks are skipped cleanly item-by-item without errors or crashes.
- **🌍 Bilingual Out of the Box (`EN` / `RU`)**
  - Instant one-click language switch between **English** and **Русский**.

---

## 🏗️ Architecture

```mermaid
flowchart LR
    UI["React + TypeScript + Tailwind UI"] <-->|"Typed Tauri v2 IPC"| CMD["Async Rust Commands (lib.rs)"]
    CMD --> DISKS["disks.rs (sysinfo)"]
    CMD --> JUNK["junk.rs (Rayon Rules)"]
    CMD --> SPACE["large_files.rs (Parallel Subtrees)"]
    CMD --> DUP["duplicates.rs (3-Stage BLAKE3)"]
    CMD --> CLEAN["cleaner.rs (Trash / FS)"]
    CLEAN --> SHIELD["safety.rs (OS Path Shield)"]
```

---

## 🚀 Getting Started (Build from Source)

### Prerequisites
- **[Rust](https://rustup.rs/)** (`1.78+`)
- **[Node.js](https://nodejs.org/)** (`18+`)
- Platform WebView prerequisites ([Tauri v2 Prerequisites](https://v2.tauri.app/start/prerequisites/))

### Run in Development Mode
```bash
git clone https://github.com/YOUR_USERNAME/puresweep.git
cd puresweep
npm install
npm run tauri dev
```

### Run Rust Core Unit Tests
```bash
cd src-tauri
cargo test
```

### Build Production Installer (`.msi` / `.exe` / `.dmg` / `.AppImage`)
```bash
npm run tauri build
```

---

## 🤝 Contributing

Contributions, new application cache rules, translations, and UI improvements are hugely welcome! Check out [CONTRIBUTING.md](./CONTRIBUTING.md) to get started.

If PureSweep helped you reclaim gigabytes of disk space, please consider giving the repo a **⭐ Star** on GitHub — it helps more people discover open-source alternatives to bloatware!

## 📄 License

100% Free & Open Source under the [MIT License](./LICENSE).
