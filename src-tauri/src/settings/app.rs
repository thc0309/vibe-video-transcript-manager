use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub library_folder: Option<PathBuf>,
    pub ffmpeg_path: Option<PathBuf>,
    pub whisper_cpp_path: Option<PathBuf>,
    pub model_path: Option<PathBuf>,
    pub whisper_cpp_setup_mode: ToolSetupMode,
    pub model_setup_mode: ToolSetupMode,
    pub default_provider: DefaultProvider,
    pub allow_cloud_summarization: bool,
    pub storage_mode: StorageMode,
    pub cleanup_temp_files: bool,
    pub chunk_length_seconds: u32,
    pub chunk_overlap_seconds: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            library_folder: None,
            ffmpeg_path: None,
            whisper_cpp_path: None,
            model_path: None,
            whisper_cpp_setup_mode: ToolSetupMode::Choose,
            model_setup_mode: ToolSetupMode::Choose,
            default_provider: DefaultProvider::Unset,
            allow_cloud_summarization: false,
            storage_mode: StorageMode::Link,
            cleanup_temp_files: true,
            chunk_length_seconds: 600,
            chunk_overlap_seconds: 10,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DefaultProvider {
    Unset,
    Openai,
    Gemini,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageMode {
    Link,
    Copy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolSetupMode {
    Choose,
    Download,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsValidation {
    pub ffmpeg_path_valid: bool,
    pub whisper_cpp_path_valid: bool,
    pub model_path_valid: bool,
    pub can_process: bool,
    pub errors: Vec<String>,
}

#[derive(Debug)]
pub enum SettingsError {
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "settings file operation failed: {error}"),
            Self::Json(error) => write!(formatter, "settings file format is invalid: {error}"),
        }
    }
}

impl std::error::Error for SettingsError {}

impl From<std::io::Error> for SettingsError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for SettingsError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub type SettingsResult<T> = Result<T, SettingsError>;

pub fn load_app_settings(path: impl AsRef<Path>) -> SettingsResult<AppSettings> {
    let path = path.as_ref();

    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let raw_settings = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw_settings)?)
}

pub fn save_app_settings(path: impl AsRef<Path>, settings: &AppSettings) -> SettingsResult<()> {
    let path = path.as_ref();

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let raw_settings = serde_json::to_string_pretty(settings)?;
    fs::write(path, raw_settings)?;

    Ok(())
}

pub fn validate_processing_settings(settings: &AppSettings) -> SettingsValidation {
    let ffmpeg_path_valid = path_is_existing_file(&settings.ffmpeg_path);
    let whisper_cpp_path_valid = settings.whisper_cpp_setup_mode == ToolSetupMode::Choose
        && path_is_existing_file(&settings.whisper_cpp_path);
    let model_path_valid = settings.model_setup_mode == ToolSetupMode::Choose
        && path_is_existing_file(&settings.model_path);
    let mut errors = Vec::new();

    if !ffmpeg_path_valid {
        errors.push("FFmpeg path must point to an existing file".to_string());
    }

    if settings.whisper_cpp_setup_mode == ToolSetupMode::Download {
        errors.push("Download whisper.cpp before processing".to_string());
    } else if !whisper_cpp_path_valid {
        errors.push("whisper.cpp path must point to an existing file".to_string());
    }

    if settings.model_setup_mode == ToolSetupMode::Download {
        errors.push("Download model before processing".to_string());
    } else if !model_path_valid {
        errors.push("Model path must point to an existing file".to_string());
    }

    if settings.chunk_length_seconds == 0 {
        errors.push("Chunk length must be greater than zero".to_string());
    }

    if settings.chunk_overlap_seconds >= settings.chunk_length_seconds {
        errors.push("Chunk overlap must be shorter than chunk length".to_string());
    }

    SettingsValidation {
        ffmpeg_path_valid,
        whisper_cpp_path_valid,
        model_path_valid,
        can_process: errors.is_empty(),
        errors,
    }
}

fn path_is_existing_file(path: &Option<PathBuf>) -> bool {
    path.as_ref().is_some_and(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn unique_settings_path(test_name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir()
            .join(format!(
                "vibe-video-transcript-manager-{test_name}-{unique_suffix}"
            ))
            .join("settings.json")
    }

    fn unique_tool_path(tool_name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{tool_name}-{unique_suffix}.exe"
        ))
    }

    #[test]
    fn missing_settings_file_loads_defaults() {
        let settings_path = unique_settings_path("missing");

        assert_eq!(
            load_app_settings(settings_path).expect("load missing settings file"),
            AppSettings::default()
        );
    }

    #[test]
    fn saved_app_settings_round_trip() {
        let settings_path = unique_settings_path("round-trip");
        let settings = AppSettings {
            library_folder: Some(PathBuf::from("C:/VideoKnowledgeLibrary")),
            ffmpeg_path: Some(PathBuf::from("C:/tools/ffmpeg.exe")),
            whisper_cpp_path: Some(PathBuf::from("C:/tools/whisper-cli.exe")),
            model_path: Some(PathBuf::from("C:/models/ggml-large-v3.bin")),
            whisper_cpp_setup_mode: ToolSetupMode::Download,
            model_setup_mode: ToolSetupMode::Choose,
            default_provider: DefaultProvider::Gemini,
            allow_cloud_summarization: true,
            storage_mode: StorageMode::Copy,
            cleanup_temp_files: false,
            chunk_length_seconds: 900,
            chunk_overlap_seconds: 20,
        };

        save_app_settings(&settings_path, &settings).expect("save settings");
        let loaded = load_app_settings(&settings_path).expect("load settings");

        assert_eq!(loaded, settings);

        let parent = settings_path.parent().expect("settings path parent");
        fs::remove_dir_all(parent).expect("remove temporary settings folder");
    }

    #[test]
    fn older_library_only_settings_load_with_defaults() {
        let settings_path = unique_settings_path("library-only");
        let parent = settings_path.parent().expect("settings path parent");
        fs::create_dir_all(parent).expect("create temporary settings folder");
        fs::write(
            &settings_path,
            r#"{"libraryFolder":"C:/VideoKnowledgeLibrary"}"#,
        )
        .expect("write library-only settings file");

        let loaded = load_app_settings(&settings_path).expect("load old settings file");

        assert_eq!(
            loaded.library_folder,
            Some(PathBuf::from("C:/VideoKnowledgeLibrary"))
        );
        assert_eq!(loaded.default_provider, DefaultProvider::Unset);
        assert!(loaded.cleanup_temp_files);

        fs::remove_dir_all(parent).expect("remove temporary settings folder");
    }

    #[test]
    fn validation_requires_existing_tool_files() {
        let settings = AppSettings::default();

        let validation = validate_processing_settings(&settings);

        assert!(!validation.can_process);
        assert!(!validation.ffmpeg_path_valid);
        assert!(!validation.whisper_cpp_path_valid);
        assert!(!validation.model_path_valid);
    }

    #[test]
    fn validation_accepts_existing_tool_files_and_chunk_window() {
        let ffmpeg_path = unique_tool_path("ffmpeg");
        let whisper_path = unique_tool_path("whisper");
        let model_path = unique_tool_path("model");

        for path in [&ffmpeg_path, &whisper_path, &model_path] {
            fs::write(path, b"tool").expect("write temporary tool file");
        }

        let settings = AppSettings {
            ffmpeg_path: Some(ffmpeg_path.clone()),
            whisper_cpp_path: Some(whisper_path.clone()),
            model_path: Some(model_path.clone()),
            whisper_cpp_setup_mode: ToolSetupMode::Choose,
            model_setup_mode: ToolSetupMode::Choose,
            chunk_length_seconds: 600,
            chunk_overlap_seconds: 10,
            ..AppSettings::default()
        };

        let validation = validate_processing_settings(&settings);

        assert!(validation.can_process);
        assert!(validation.errors.is_empty());

        for path in [ffmpeg_path, whisper_path, model_path] {
            fs::remove_file(path).expect("remove temporary tool file");
        }
    }

    #[test]
    fn validation_tracks_download_mode_as_not_ready() {
        let ffmpeg_path = unique_tool_path("ffmpeg");
        fs::write(&ffmpeg_path, b"tool").expect("write temporary ffmpeg file");
        let settings = AppSettings {
            ffmpeg_path: Some(ffmpeg_path.clone()),
            whisper_cpp_setup_mode: ToolSetupMode::Download,
            model_setup_mode: ToolSetupMode::Download,
            ..AppSettings::default()
        };

        let validation = validate_processing_settings(&settings);

        assert!(!validation.can_process);
        assert!(validation.ffmpeg_path_valid);
        assert!(validation
            .errors
            .contains(&"Download whisper.cpp before processing".to_string()));
        assert!(validation
            .errors
            .contains(&"Download model before processing".to_string()));

        fs::remove_file(ffmpeg_path).expect("remove temporary ffmpeg file");
    }
}
