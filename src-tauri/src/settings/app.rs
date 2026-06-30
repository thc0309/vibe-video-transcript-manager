use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub library_folder: Option<PathBuf>,
    pub ffmpeg_path: Option<PathBuf>,
    pub ffmpeg_setup_mode: ToolSetupMode,
    pub whisper_cpp_path: Option<PathBuf>,
    pub model_path: Option<PathBuf>,
    pub whisper_cpp_setup_mode: ToolSetupMode,
    pub model_setup_mode: ToolSetupMode,
    pub default_provider: DefaultProvider,
    pub allow_cloud_summarization: bool,
    pub storage_mode: StorageMode,
    pub app_language: AppLanguage,
    pub cleanup_temp_files: bool,
    pub chunk_length_seconds: u32,
    pub chunk_overlap_seconds: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            library_folder: None,
            ffmpeg_path: None,
            ffmpeg_setup_mode: ToolSetupMode::Bundled,
            whisper_cpp_path: None,
            model_path: None,
            whisper_cpp_setup_mode: ToolSetupMode::Bundled,
            model_setup_mode: ToolSetupMode::Bundled,
            default_provider: DefaultProvider::Unset,
            allow_cloud_summarization: false,
            storage_mode: StorageMode::Link,
            app_language: AppLanguage::English,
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
pub enum AppLanguage {
    English,
    Vietnamese,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolSetupMode {
    Choose,
    Download,
    Bundled,
}

pub const BUNDLED_MODEL_RELATIVE_PATH: &str = "models/whisper/ggml-large-v3.bin";
const BUNDLED_WHISPER_CLI_BASE_NAME: &str = "whisper-whisper-cli";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundledProcessingTools {
    pub ffmpeg_path: PathBuf,
    pub whisper_cpp_path: PathBuf,
    pub model_path: PathBuf,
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
    validate_processing_settings_with_bundled_tools(settings, None)
}

pub fn validate_processing_settings_with_resources(
    settings: &AppSettings,
    resource_dir: Option<&Path>,
) -> SettingsValidation {
    let bundled_tools = resource_dir.map(bundled_processing_tools);

    validate_processing_settings_with_bundled_tools(settings, bundled_tools.as_ref())
}

pub fn validate_processing_settings_with_bundled_tools(
    settings: &AppSettings,
    bundled_tools: Option<&BundledProcessingTools>,
) -> SettingsValidation {
    let ffmpeg_path_valid = tool_path_is_valid(
        settings.ffmpeg_setup_mode,
        &settings.ffmpeg_path,
        bundled_tools.map(|tools| tools.ffmpeg_path.as_path()),
    );
    let whisper_cpp_path_valid = tool_path_is_valid(
        settings.whisper_cpp_setup_mode,
        &settings.whisper_cpp_path,
        bundled_tools.map(|tools| tools.whisper_cpp_path.as_path()),
    );
    let model_path_valid = tool_path_is_valid(
        settings.model_setup_mode,
        &settings.model_path,
        bundled_tools.map(|tools| tools.model_path.as_path()),
    );
    let mut errors = Vec::new();

    if !ffmpeg_path_valid {
        errors.push(tool_error_message("FFmpeg", settings.ffmpeg_setup_mode));
    }

    if settings.whisper_cpp_setup_mode == ToolSetupMode::Download {
        errors.push("Download whisper.cpp before processing".to_string());
    } else if !whisper_cpp_path_valid {
        errors.push(tool_error_message(
            "whisper.cpp",
            settings.whisper_cpp_setup_mode,
        ));
    }

    if settings.model_setup_mode == ToolSetupMode::Download {
        errors.push("Download model before processing".to_string());
    } else if !model_path_valid {
        errors.push(tool_error_message("Model", settings.model_setup_mode));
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

pub fn bundled_processing_tools(resource_dir: impl AsRef<Path>) -> BundledProcessingTools {
    let resource_dir = resource_dir.as_ref();

    BundledProcessingTools {
        ffmpeg_path: first_existing_path([
            resource_dir.join(platform_runtime_binary_name("ffmpeg")),
            resource_dir
                .join("binaries")
                .join(platform_sidecar_name("ffmpeg")),
        ]),
        whisper_cpp_path: first_existing_path([
            resource_dir.join(platform_runtime_binary_name(BUNDLED_WHISPER_CLI_BASE_NAME)),
            resource_dir
                .join("binaries")
                .join(platform_sidecar_name(BUNDLED_WHISPER_CLI_BASE_NAME)),
        ]),
        model_path: resource_dir.join(BUNDLED_MODEL_RELATIVE_PATH),
    }
}

pub fn bundled_processing_tools_from_project_dir(
    project_dir: impl AsRef<Path>,
) -> BundledProcessingTools {
    let project_dir = project_dir.as_ref();

    BundledProcessingTools {
        ffmpeg_path: project_dir
            .join("binaries")
            .join(platform_sidecar_name("ffmpeg")),
        whisper_cpp_path: project_dir
            .join("binaries")
            .join(platform_sidecar_name(BUNDLED_WHISPER_CLI_BASE_NAME)),
        model_path: project_dir
            .join("resources")
            .join(BUNDLED_MODEL_RELATIVE_PATH),
    }
}

fn tool_path_is_valid(
    setup_mode: ToolSetupMode,
    chosen_path: &Option<PathBuf>,
    bundled_path: Option<&Path>,
) -> bool {
    match setup_mode {
        ToolSetupMode::Choose => path_is_existing_file(chosen_path),
        ToolSetupMode::Download => false,
        ToolSetupMode::Bundled => bundled_path.is_some_and(Path::is_file),
    }
}

fn tool_error_message(label: &str, setup_mode: ToolSetupMode) -> String {
    match setup_mode {
        ToolSetupMode::Choose => format!("{label} path must point to an existing file"),
        ToolSetupMode::Download => format!("Download {label} before processing"),
        ToolSetupMode::Bundled => format!("Bundled {label} file is missing from app resources"),
    }
}

fn path_is_existing_file(path: &Option<PathBuf>) -> bool {
    path.as_ref().is_some_and(|path| path.is_file())
}

fn first_existing_path<const N: usize>(paths: [PathBuf; N]) -> PathBuf {
    paths
        .iter()
        .find(|path| path.is_file())
        .cloned()
        .unwrap_or_else(|| paths[0].clone())
}

fn platform_runtime_binary_name(base_name: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{base_name}.exe")
    } else {
        base_name.to_string()
    }
}

fn platform_sidecar_name(base_name: &str) -> String {
    let target_triple = if cfg!(target_os = "windows") {
        "x86_64-pc-windows-msvc"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "aarch64-apple-darwin"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "x86_64-apple-darwin"
    } else {
        "unknown"
    };

    if cfg!(target_os = "windows") {
        format!("{base_name}-{target_triple}.exe")
    } else {
        format!("{base_name}-{target_triple}")
    }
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
            ffmpeg_setup_mode: ToolSetupMode::Choose,
            whisper_cpp_path: Some(PathBuf::from("C:/tools/whisper-cli.exe")),
            model_path: Some(PathBuf::from("C:/models/ggml-large-v3.bin")),
            whisper_cpp_setup_mode: ToolSetupMode::Download,
            model_setup_mode: ToolSetupMode::Choose,
            default_provider: DefaultProvider::Gemini,
            allow_cloud_summarization: true,
            storage_mode: StorageMode::Copy,
            app_language: AppLanguage::Vietnamese,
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
            ffmpeg_setup_mode: ToolSetupMode::Choose,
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
            ffmpeg_setup_mode: ToolSetupMode::Choose,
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

    #[test]
    fn validation_accepts_bundled_processing_tools() {
        let resource_dir = std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-resources-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time should be after unix epoch")
                .as_nanos()
        ));
        let tools = bundled_processing_tools(&resource_dir);

        fs::create_dir_all(tools.ffmpeg_path.parent().expect("ffmpeg parent"))
            .expect("create bundled binary dir");
        fs::create_dir_all(tools.model_path.parent().expect("model parent"))
            .expect("create bundled model dir");

        for path in [
            &tools.ffmpeg_path,
            &tools.whisper_cpp_path,
            &tools.model_path,
        ] {
            fs::write(path, b"bundled").expect("write bundled test asset");
        }

        let settings = AppSettings::default();

        let validation =
            validate_processing_settings_with_resources(&settings, Some(&resource_dir));

        assert!(validation.can_process);
        assert!(validation.ffmpeg_path_valid);
        assert!(validation.whisper_cpp_path_valid);
        assert!(validation.model_path_valid);
        assert!(validation.errors.is_empty());

        fs::remove_dir_all(resource_dir).expect("remove temporary resource dir");
    }

    #[test]
    fn validation_accepts_no_bundle_release_tool_layout() {
        let resource_dir = std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-release-resources-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time should be after unix epoch")
                .as_nanos()
        ));
        let model_path = resource_dir.join(BUNDLED_MODEL_RELATIVE_PATH);

        fs::create_dir_all(model_path.parent().expect("model parent"))
            .expect("create bundled model dir");
        fs::write(
            resource_dir.join(platform_runtime_binary_name("ffmpeg")),
            b"ffmpeg",
        )
        .expect("write release ffmpeg");
        fs::write(
            resource_dir.join(platform_runtime_binary_name(BUNDLED_WHISPER_CLI_BASE_NAME)),
            b"whisper",
        )
        .expect("write release whisper");
        fs::write(model_path, b"model").expect("write model");

        let validation = validate_processing_settings_with_resources(
            &AppSettings::default(),
            Some(&resource_dir),
        );

        assert!(validation.can_process);
        assert!(validation.ffmpeg_path_valid);
        assert!(validation.whisper_cpp_path_valid);
        assert!(validation.model_path_valid);

        fs::remove_dir_all(resource_dir).expect("remove temporary resource dir");
    }

    #[test]
    fn bundled_processing_tools_use_current_whisper_cli_sidecar_name() {
        let tools = bundled_processing_tools("resources");

        assert!(tools
            .whisper_cpp_path
            .file_name()
            .expect("whisper sidecar file name")
            .to_string_lossy()
            .starts_with(BUNDLED_WHISPER_CLI_BASE_NAME));
    }
}
