pub mod db;
pub mod secrets;
pub mod settings;
pub mod storage;

use std::path::{Path, PathBuf};

use db::jobs::{
    list_processing_jobs as list_database_processing_jobs,
    transition_processing_job as transition_database_processing_job, JobStatus, ProcessingJob,
};
use db::videos::{
    discover_video_folder as discover_database_video_folder,
    import_copied_video as insert_copied_video, import_linked_video as insert_linked_video,
    import_video_folder as import_database_video_folder, list_videos as list_database_videos,
    FolderDiscovery, FolderImportSummary, VideoRecord,
};
use secrets::{ApiKeyStatus, ApiKeyUpdate, SecretProvider, SecretStore, StubSecretStore};
use serde::{Deserialize, Serialize};
use settings::app::{
    load_app_settings as load_settings_file, save_app_settings as save_settings_file,
    validate_processing_settings_with_resources, AppSettings, DefaultProvider, SettingsValidation,
    StorageMode, ToolSetupMode,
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsSummary {
    pub library_folder: Option<String>,
    pub ffmpeg_path: Option<String>,
    pub ffmpeg_setup_mode: ToolSetupMode,
    pub whisper_cpp_path: Option<String>,
    pub model_path: Option<String>,
    pub whisper_cpp_setup_mode: ToolSetupMode,
    pub model_setup_mode: ToolSetupMode,
    pub default_provider: DefaultProvider,
    pub allow_cloud_summarization: bool,
    pub storage_mode: StorageMode,
    pub cleanup_temp_files: bool,
    pub chunk_length_seconds: u32,
    pub chunk_overlap_seconds: u32,
    pub api_keys: ApiKeyStatusSummary,
    pub validation: SettingsValidation,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyStatusSummary {
    pub openai_configured: bool,
    pub gemini_configured: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsInput {
    pub library_folder: Option<String>,
    pub ffmpeg_path: Option<String>,
    pub ffmpeg_setup_mode: ToolSetupMode,
    pub whisper_cpp_path: Option<String>,
    pub model_path: Option<String>,
    pub whisper_cpp_setup_mode: ToolSetupMode,
    pub model_setup_mode: ToolSetupMode,
    pub default_provider: DefaultProvider,
    pub allow_cloud_summarization: bool,
    pub storage_mode: StorageMode,
    pub cleanup_temp_files: bool,
    pub chunk_length_seconds: u32,
    pub chunk_overlap_seconds: u32,
    pub api_keys: Option<ApiKeyInput>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyInput {
    pub openai: Option<String>,
    pub gemini: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ImportStorageMode {
    Linked,
    Copied,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueTransitionInput {
    job_id: String,
    next_status: JobStatus,
    error_message: Option<String>,
}

#[tauri::command]
fn initialize_library_folder(
    app: tauri::AppHandle,
    path: String,
) -> Result<LibraryFolderSummary, String> {
    let library_path = PathBuf::from(path);
    let folders = prepare_library_folder(&library_path).map_err(|error| error.to_string())?;
    let settings_path = settings_file_path(&app)?;
    let mut settings = load_settings_file(&settings_path).map_err(|error| error.to_string())?;
    settings.library_folder = Some(library_path);

    save_settings_file(&settings_path, &settings).map_err(|error| error.to_string())?;

    Ok(folders.into())
}

#[tauri::command]
fn load_library_settings(app: tauri::AppHandle) -> Result<Option<LibrarySettingsSummary>, String> {
    load_settings_file(settings_file_path(&app)?)
        .map(|settings| settings.library_folder.map(LibrarySettingsSummary::from))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn load_app_settings(app: tauri::AppHandle) -> Result<AppSettingsSummary, String> {
    let resource_dir = bundled_resource_dir(&app).ok();

    load_settings_file(settings_file_path(&app)?)
        .map(|settings| {
            AppSettingsSummary::from_settings(
                settings,
                ApiKeyStatus::default(),
                resource_dir.as_deref(),
            )
        })
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn save_app_settings(
    app: tauri::AppHandle,
    input: AppSettingsInput,
) -> Result<AppSettingsSummary, String> {
    let settings_path = settings_file_path(&app)?;
    let mut existing = load_settings_file(&settings_path).map_err(|error| error.to_string())?;

    existing.library_folder =
        normalize_optional_path(input.library_folder).or(existing.library_folder);
    existing.ffmpeg_path = normalize_optional_path(input.ffmpeg_path);
    existing.ffmpeg_setup_mode = input.ffmpeg_setup_mode;
    existing.whisper_cpp_path = normalize_optional_path(input.whisper_cpp_path);
    existing.model_path = normalize_optional_path(input.model_path);
    existing.whisper_cpp_setup_mode = input.whisper_cpp_setup_mode;
    existing.model_setup_mode = input.model_setup_mode;
    existing.default_provider = input.default_provider;
    existing.allow_cloud_summarization = input.allow_cloud_summarization;
    existing.storage_mode = input.storage_mode;
    existing.cleanup_temp_files = input.cleanup_temp_files;
    existing.chunk_length_seconds = input.chunk_length_seconds;
    existing.chunk_overlap_seconds = input.chunk_overlap_seconds;

    let key_status = save_api_key_inputs(input.api_keys);
    save_settings_file(&settings_path, &existing).map_err(|error| error.to_string())?;

    let resource_dir = bundled_resource_dir(&app).ok();

    Ok(AppSettingsSummary::from_settings(
        existing,
        key_status,
        resource_dir.as_deref(),
    ))
}

#[tauri::command]
fn import_linked_video(app: tauri::AppHandle, path: String) -> Result<VideoRecord, String> {
    insert_linked_video(library_database_path(&app)?, PathBuf::from(path))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn import_video(
    app: tauri::AppHandle,
    path: String,
    storage_mode: ImportStorageMode,
) -> Result<VideoRecord, String> {
    let source_path = PathBuf::from(path);

    match storage_mode {
        ImportStorageMode::Linked => insert_linked_video(library_database_path(&app)?, source_path)
            .map_err(|error| error.to_string()),
        ImportStorageMode::Copied => {
            let library_root = library_root_path(&app)?;
            insert_copied_video(
                library_root.join("database.sqlite"),
                library_root,
                source_path,
            )
            .map_err(|error| error.to_string())
        }
    }
}

#[tauri::command]
fn discover_video_folder(path: String) -> Result<FolderDiscovery, String> {
    discover_database_video_folder(PathBuf::from(path)).map_err(|error| error.to_string())
}

#[tauri::command]
fn import_video_folder(
    app: tauri::AppHandle,
    path: String,
    storage_mode: ImportStorageMode,
) -> Result<FolderImportSummary, String> {
    let library_root = library_root_path(&app)?;
    let storage_mode = match storage_mode {
        ImportStorageMode::Linked => db::videos::LINKED_STORAGE_MODE,
        ImportStorageMode::Copied => db::videos::COPIED_STORAGE_MODE,
    };

    import_database_video_folder(
        library_root.join("database.sqlite"),
        &library_root,
        PathBuf::from(path),
        storage_mode,
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn list_library_videos(app: tauri::AppHandle) -> Result<Vec<VideoRecord>, String> {
    list_database_videos(library_database_path(&app)?).map_err(|error| error.to_string())
}

#[tauri::command]
fn list_processing_jobs(app: tauri::AppHandle) -> Result<Vec<ProcessingJob>, String> {
    list_database_processing_jobs(library_database_path(&app)?).map_err(|error| error.to_string())
}

#[tauri::command]
fn transition_processing_job(
    app: tauri::AppHandle,
    input: QueueTransitionInput,
) -> Result<ProcessingJob, String> {
    transition_database_processing_job(
        library_database_path(&app)?,
        &input.job_id,
        input.next_status,
        input.error_message,
    )
    .map_err(|error| error.to_string())
}

fn settings_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|config_dir| config_dir.join("settings.json"))
        .map_err(|error| error.to_string())
}

fn library_database_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(library_root_path(app)?.join("database.sqlite"))
}

fn library_root_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let settings =
        load_settings_file(settings_file_path(app)?).map_err(|error| error.to_string())?;
    settings
        .library_folder
        .ok_or_else(|| "Choose a library folder before importing videos".to_string())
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

impl From<PathBuf> for LibrarySettingsSummary {
    fn from(library_folder: PathBuf) -> Self {
        Self {
            library_folder: display_path(library_folder),
        }
    }
}

fn display_path(path: PathBuf) -> String {
    path.display().to_string()
}

impl AppSettingsSummary {
    fn from_settings(
        settings: AppSettings,
        api_key_status: ApiKeyStatus,
        resource_dir: Option<&Path>,
    ) -> Self {
        Self {
            library_folder: settings.library_folder.clone().map(display_path),
            ffmpeg_path: settings.ffmpeg_path.clone().map(display_path),
            ffmpeg_setup_mode: settings.ffmpeg_setup_mode,
            whisper_cpp_path: settings.whisper_cpp_path.clone().map(display_path),
            model_path: settings.model_path.clone().map(display_path),
            whisper_cpp_setup_mode: settings.whisper_cpp_setup_mode,
            model_setup_mode: settings.model_setup_mode,
            default_provider: settings.default_provider,
            allow_cloud_summarization: settings.allow_cloud_summarization,
            storage_mode: settings.storage_mode,
            cleanup_temp_files: settings.cleanup_temp_files,
            chunk_length_seconds: settings.chunk_length_seconds,
            chunk_overlap_seconds: settings.chunk_overlap_seconds,
            api_keys: api_key_status.into(),
            validation: validate_processing_settings_with_resources(&settings, resource_dir),
        }
    }
}

fn bundled_resource_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path().resource_dir().map_err(|error| error.to_string())
}

impl From<ApiKeyStatus> for ApiKeyStatusSummary {
    fn from(status: ApiKeyStatus) -> Self {
        Self {
            openai_configured: status.openai_configured,
            gemini_configured: status.gemini_configured,
        }
    }
}

fn normalize_optional_path(path: Option<String>) -> Option<PathBuf> {
    path.and_then(|path| {
        let trimmed = path.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(PathBuf::from(trimmed))
        }
    })
}

fn save_api_key_inputs(input: Option<ApiKeyInput>) -> ApiKeyStatus {
    let mut store = StubSecretStore::default();

    if let Some(input) = input {
        if let Some(secret) = input.openai {
            store.save_api_key(ApiKeyUpdate {
                provider: SecretProvider::Openai,
                secret,
            });
        }

        if let Some(secret) = input.gemini {
            store.save_api_key(ApiKeyUpdate {
                provider: SecretProvider::Gemini,
                secret,
            });
        }
    }

    store.status()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            initialize_library_folder,
            load_library_settings,
            load_app_settings,
            save_app_settings,
            import_linked_video,
            import_video,
            discover_video_folder,
            import_video_folder,
            list_library_videos,
            list_processing_jobs,
            transition_processing_job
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
