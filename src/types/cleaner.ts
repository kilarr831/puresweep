export type Lang = "en" | "ru";

export interface DiskInfo {
  name: string;
  mountPoint: string;
  fileSystem: string;
  kind: string;
  totalBytes: number;
  availableBytes: number;
  usedBytes: number;
  usagePercent: number;
}

export interface QuickLocation {
  id: string;
  labelEn: string;
  labelRu: string;
  path: string;
}

export interface SystemOverview {
  osName: string;
  hostName: string;
  disks: DiskInfo[];
  quickLocations: QuickLocation[];
}

export interface JunkItem {
  id: string;
  category: "system_temp" | "browsers" | "messengers" | "installers" | "dev_gaming" | string;
  titleEn: string;
  titleRu: string;
  descriptionEn: string;
  descriptionRu: string;
  safetyNoteEn: string;
  safetyNoteRu: string;
  path: string;
  targetPaths: string[];
  contentsOnly: boolean;
  sizeBytes: number;
  fileCount: number;
  recommended: boolean;
}

export interface JunkScanReport {
  items: JunkItem[];
  totalBytes: number;
  recommendedBytes: number;
  totalFiles: number;
  scanDurationMs: number;
}

export interface LargeFileEntry {
  path: string;
  name: string;
  parentDir: string;
  sizeBytes: number;
  modifiedUnix: number;
  kind: "video" | "archive" | "installer" | "audio" | "image" | "document" | "other" | string;
  extension: string;
}

export interface FolderSizeEntry {
  path: string;
  name: string;
  sizeBytes: number;
  fileCount: number;
  sharePercent: number;
}

export interface SpaceScanReport {
  rootPath: string;
  largeFiles: LargeFileEntry[];
  topFolders: FolderSizeEntry[];
  totalScannedBytes: number;
  totalScannedFiles: number;
  scanDurationMs: number;
}

export interface DuplicateFileEntry {
  path: string;
  name: string;
  parentDir: string;
  modifiedUnix: number;
  keepOriginal: boolean;
}

export interface DuplicateGroup {
  hash: string;
  sizeBytes: number;
  reclaimableBytes: number;
  files: DuplicateFileEntry[];
}

export interface DuplicateScanReport {
  rootPath: string;
  groups: DuplicateGroup[];
  totalReclaimableBytes: number;
  totalDuplicateFiles: number;
  scannedFiles: number;
  scanDurationMs: number;
}

export interface CleanTarget {
  path: string;
  contentsOnly: boolean;
}

export interface CleanReport {
  freedBytes: number;
  cleanedCount: number;
  skippedLockedCount: number;
  blockedProtectedCount: number;
  permanent: boolean;
  errors: string[];
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const idx = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const val = bytes / Math.pow(1024, idx);
  return `${val >= 100 ? val.toFixed(0) : val >= 10 ? val.toFixed(1) : val.toFixed(2)} ${units[idx]}`;
}

export function formatDateShort(unixSecs: number, lang: Lang): string {
  if (!unixSecs) return "—";
  const d = new Date(unixSecs * 1000);
  return d.toLocaleDateString(lang === "ru" ? "ru-RU" : "en-US", {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}
