import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  CleanReport,
  CleanTarget,
  DuplicateScanReport,
  JunkScanReport,
  SpaceScanReport,
  SystemOverview,
} from "../types/cleaner";

export async function getSystemOverview(): Promise<SystemOverview> {
  return invoke<SystemOverview>("get_system_overview");
}

export async function scanJunk(): Promise<JunkScanReport> {
  return invoke<JunkScanReport>("scan_junk");
}

export async function scanLargeFiles(
  rootPath: string,
  minSizeMb: number
): Promise<SpaceScanReport> {
  return invoke<SpaceScanReport>("scan_large_files", {
    rootPath,
    minSizeMb,
  });
}

export async function scanDuplicates(
  rootPath: string,
  minSizeKb: number
): Promise<DuplicateScanReport> {
  return invoke<DuplicateScanReport>("scan_duplicates", {
    rootPath,
    minSizeKb,
  });
}

export async function cleanItems(
  targets: CleanTarget[],
  permanent: boolean
): Promise<CleanReport> {
  return invoke<CleanReport>("clean_items", {
    targets,
    permanent,
  });
}

export async function revealInFolder(path: string): Promise<void> {
  return invoke<void>("reveal_in_folder", { path });
}

export async function pickFolderDialog(title: string): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title,
  });
  if (typeof selected === "string") {
    return selected;
  }
  return null;
}
