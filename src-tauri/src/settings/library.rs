use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySettings {
    pub library_folder: PathBuf,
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

pub fn load_library_settings(path: impl AsRef<Path>) -> SettingsResult<Option<LibrarySettings>> {
    let path = path.as_ref();

    if !path.exists() {
        return Ok(None);
    }

    let raw_settings = fs::read_to_string(path)?;
    Ok(Some(serde_json::from_str(&raw_settings)?))
}

pub fn save_library_settings(
    path: impl AsRef<Path>,
    settings: &LibrarySettings,
) -> SettingsResult<()> {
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

    #[test]
    fn missing_settings_file_loads_as_none() {
        let settings_path = unique_settings_path("missing");

        assert_eq!(
            load_library_settings(settings_path).expect("load missing settings file"),
            None
        );
    }

    #[test]
    fn saved_library_settings_round_trip() {
        let settings_path = unique_settings_path("round-trip");
        let settings = LibrarySettings {
            library_folder: PathBuf::from("C:/VideoKnowledgeLibrary"),
        };

        save_library_settings(&settings_path, &settings).expect("save settings");
        let loaded = load_library_settings(&settings_path).expect("load settings");

        assert_eq!(loaded, Some(settings));

        let parent = settings_path.parent().expect("settings path parent");
        fs::remove_dir_all(parent).expect("remove temporary settings folder");
    }
}
