pub mod db;
pub mod settings;
pub mod storage;

use std::path::PathBuf;

use serde::Serialize;
use settings::library::{
    load_library_settings as load_settings_file, save_library_settings, LibrarySettings,
};
use storage::library::{initialize_library_folder as prepare_library_folder, LibraryFolders};
use tauri::Manager;

pub const APP_DISPLAY_NAME: &str = "Personal Video Knowledge Library";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFolderSummary {
    pub root: String,
    pub database: String,
    pub videos: String,
    pub exports: String,
    pub models: String,
    pub whisper_models: String,
    pub temp: String,
    pub logs: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySettingsSummary {
    pub library_folder: String,
}

#[tauri::command]
fn initialize_library_folder(
    app: tauri::AppHandle,
    path: String,
) -> Result<LibraryFolderSummary, String> {
    let library_path = PathBuf::from(path);
    let folders = prepare_library_folder(&library_path).map_err(|error| error.to_string())?;
    let settings = LibrarySettings {
        library_folder: library_path,
    };

    save_library_settings(settings_file_path(&app)?, &settings)
        .map_err(|error| error.to_string())?;

    Ok(folders.into())
}

#[tauri::command]
fn load_library_settings(app: tauri::AppHandle) -> Result<Option<LibrarySettingsSummary>, String> {
    load_settings_file(settings_file_path(&app)?)
        .map(|settings| settings.map(Into::into))
        .map_err(|error| error.to_string())
}

fn settings_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|config_dir| config_dir.join("settings.json"))
        .map_err(|error| error.to_string())
}

impl From<LibraryFolders> for LibraryFolderSummary {
    fn from(folders: LibraryFolders) -> Self {
        Self {
            root: display_path(folders.root),
            database: display_path(folders.database),
            videos: display_path(folders.videos),
            exports: display_path(folders.exports),
            models: display_path(folders.models),
            whisper_models: display_path(folders.whisper_models),
            temp: display_path(folders.temp),
            logs: display_path(folders.logs),
        }
    }
}

impl From<LibrarySettings> for LibrarySettingsSummary {
    fn from(settings: LibrarySettings) -> Self {
        Self {
            library_folder: display_path(settings.library_folder),
        }
    }
}

fn display_path(path: PathBuf) -> String {
    path.display().to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            initialize_library_folder,
            load_library_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_display_name_matches_desktop_product() {
        assert_eq!(APP_DISPLAY_NAME, "Personal Video Knowledge Library");
    }
}
