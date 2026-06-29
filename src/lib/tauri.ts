import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export interface LibraryFolderSummary {
  root: string;
  database: string;
  videos: string;
  exports: string;
  models: string;
  whisperModels: string;
  temp: string;
  logs: string;
}

export interface LibrarySettingsSummary {
  libraryFolder: string;
}

export async function chooseLibraryFolder() {
  if (!isTauriAvailable()) {
    return null;
  }

  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select library folder",
  });

  return typeof selected === "string" ? selected : null;
}

export function initializeLibraryFolder(path: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<LibraryFolderSummary>("initialize_library_folder", { path });
}

export function loadLibrarySettings() {
  if (!isTauriAvailable()) {
    return Promise.resolve(null);
  }

  return invoke<LibrarySettingsSummary | null>("load_library_settings");
}

function isTauriAvailable() {
  return "__TAURI_INTERNALS__" in window;
}
