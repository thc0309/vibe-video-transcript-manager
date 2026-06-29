use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::db::migrations::{create_empty_library_database, DbError};

const DATABASE_FILE_NAME: &str = "database.sqlite";
const WRITE_TEST_FILE_PREFIX: &str = ".vibe-video-transcript-manager-write-test";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFolders {
    pub root: PathBuf,
    pub database: PathBuf,
    pub videos: PathBuf,
    pub exports: PathBuf,
    pub models: PathBuf,
    pub whisper_models: PathBuf,
    pub temp: PathBuf,
    pub logs: PathBuf,
}

#[derive(Debug)]
pub enum StorageError {
    EmptyLibraryPath,
    LibraryPathIsFile(PathBuf),
    Io(std::io::Error),
    Database(DbError),
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLibraryPath => write!(formatter, "library folder path is empty"),
            Self::LibraryPathIsFile(path) => {
                write!(
                    formatter,
                    "library folder path is a file: {}",
                    path.display()
                )
            }
            Self::Io(error) => write!(formatter, "library folder operation failed: {error}"),
            Self::Database(error) => write!(formatter, "library database setup failed: {error}"),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<std::io::Error> for StorageError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<DbError> for StorageError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

pub type StorageResult<T> = Result<T, StorageError>;

pub fn initialize_library_folder(path: impl AsRef<Path>) -> StorageResult<LibraryFolders> {
    let root = path.as_ref();

    if root.as_os_str().is_empty() {
        return Err(StorageError::EmptyLibraryPath);
    }

    if root.is_file() {
        return Err(StorageError::LibraryPathIsFile(root.to_path_buf()));
    }

    fs::create_dir_all(root)?;

    let folders = library_folders(root);
    for directory in required_directories(&folders) {
        fs::create_dir_all(directory)?;
    }

    validate_library_folder_writable(root)?;
    create_empty_library_database(&folders.database)?;

    Ok(folders)
}

pub fn validate_library_folder_writable(path: impl AsRef<Path>) -> StorageResult<()> {
    let root = path.as_ref();

    if root.as_os_str().is_empty() {
        return Err(StorageError::EmptyLibraryPath);
    }

    if root.is_file() {
        return Err(StorageError::LibraryPathIsFile(root.to_path_buf()));
    }

    let test_path = root.join(write_test_file_name());
    fs::write(&test_path, b"write-test")?;
    fs::remove_file(test_path)?;

    Ok(())
}

fn write_test_file_name() -> String {
    let unique_suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();

    format!(
        "{WRITE_TEST_FILE_PREFIX}-{}-{unique_suffix}",
        std::process::id()
    )
}

fn library_folders(root: &Path) -> LibraryFolders {
    let models = root.join("models");

    LibraryFolders {
        root: root.to_path_buf(),
        database: root.join(DATABASE_FILE_NAME),
        videos: root.join("videos"),
        exports: root.join("exports"),
        whisper_models: models.join("whisper"),
        models,
        temp: root.join("temp"),
        logs: root.join("logs"),
    }
}

fn required_directories(folders: &LibraryFolders) -> [&Path; 6] {
    [
        folders.videos.as_path(),
        folders.exports.as_path(),
        folders.models.as_path(),
        folders.whisper_models.as_path(),
        folders.temp.as_path(),
        folders.logs.as_path(),
    ]
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn unique_temp_path(test_name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{test_name}-{unique_suffix}"
        ))
    }

    #[test]
    fn initialize_library_folder_creates_expected_structure() {
        let library_path = unique_temp_path("library");

        let folders = initialize_library_folder(&library_path).expect("initialize library folder");

        for directory in [
            &folders.videos,
            &folders.exports,
            &folders.models,
            &folders.whisper_models,
            &folders.temp,
            &folders.logs,
        ] {
            assert!(directory.is_dir(), "{} should exist", directory.display());
        }

        assert!(folders.database.is_file());

        fs::remove_dir_all(library_path).expect("remove temporary library");
    }

    #[test]
    fn initialize_library_folder_rejects_file_path() {
        let file_path = unique_temp_path("file");
        fs::write(&file_path, b"not a directory").expect("create temporary file");

        let error = initialize_library_folder(&file_path).expect_err("reject file path");

        assert!(matches!(error, StorageError::LibraryPathIsFile(_)));

        fs::remove_file(file_path).expect("remove temporary file");
    }

    #[test]
    fn validate_library_folder_writable_removes_probe_file() {
        let library_path = unique_temp_path("writable");
        fs::create_dir_all(&library_path).expect("create temporary library folder");

        validate_library_folder_writable(&library_path).expect("validate writable folder");

        let probe_files = fs::read_dir(&library_path)
            .expect("read temporary library folder")
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(WRITE_TEST_FILE_PREFIX)
            })
            .count();

        assert_eq!(probe_files, 0);

        fs::remove_dir_all(library_path).expect("remove temporary library");
    }
}
