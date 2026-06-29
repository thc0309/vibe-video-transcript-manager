use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db::migrations::{create_empty_library_database, DbError};

pub const LINKED_STORAGE_MODE: &str = "linked";
pub const PENDING_STATUS: &str = "pending";

const SUPPORTED_VIDEO_EXTENSIONS: &[&str] = &["mp4", "mov", "mkv", "webm", "m4v", "avi"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoRecord {
    pub id: String,
    pub title: String,
    pub source_path: String,
    pub library_path: Option<String>,
    pub storage_mode: String,
    pub status: String,
    pub imported_at: String,
}

#[derive(Debug)]
pub enum VideoImportError {
    Database(DbError),
    Sqlite(rusqlite::Error),
    SourceMissing(PathBuf),
    SourceIsDirectory(PathBuf),
    UnsupportedExtension(PathBuf),
}

impl fmt::Display for VideoImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "database setup failed: {error}"),
            Self::Sqlite(error) => write!(formatter, "video database operation failed: {error}"),
            Self::SourceMissing(path) => {
                write!(formatter, "video file does not exist: {}", path.display())
            }
            Self::SourceIsDirectory(path) => {
                write!(
                    formatter,
                    "video source path is a directory: {}",
                    path.display()
                )
            }
            Self::UnsupportedExtension(path) => {
                write!(
                    formatter,
                    "unsupported video file extension: {}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for VideoImportError {}

impl From<DbError> for VideoImportError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for VideoImportError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type VideoImportResult<T> = Result<T, VideoImportError>;

pub fn import_linked_video(
    database_path: impl AsRef<Path>,
    source_path: impl AsRef<Path>,
) -> VideoImportResult<VideoRecord> {
    let source_path = source_path.as_ref();
    validate_video_source(source_path)?;

    let connection = create_empty_library_database(database_path)?;
    let id = new_video_id();
    let title = source_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.trim().is_empty())
        .unwrap_or("Untitled video")
        .to_string();
    let source_path_string = source_path.display().to_string();

    connection.execute(
        "INSERT INTO videos (
            id,
            title,
            source_path,
            library_path,
            storage_mode,
            status
        ) VALUES (?1, ?2, ?3, NULL, ?4, ?5)",
        params![
            id,
            title,
            source_path_string,
            LINKED_STORAGE_MODE,
            PENDING_STATUS
        ],
    )?;

    get_video_by_id(&connection, &id)?.ok_or(rusqlite::Error::QueryReturnedNoRows.into())
}

pub fn list_videos(database_path: impl AsRef<Path>) -> VideoImportResult<Vec<VideoRecord>> {
    let connection = create_empty_library_database(database_path)?;
    let mut statement = connection.prepare(
        "SELECT id, title, source_path, library_path, storage_mode, status, imported_at
         FROM videos
         ORDER BY imported_at DESC, created_at DESC",
    )?;
    let rows = statement.query_map([], read_video_record)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

fn validate_video_source(path: &Path) -> VideoImportResult<()> {
    if !path.exists() {
        return Err(VideoImportError::SourceMissing(path.to_path_buf()));
    }

    if path.is_dir() {
        return Err(VideoImportError::SourceIsDirectory(path.to_path_buf()));
    }

    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);

    if extension
        .as_deref()
        .is_none_or(|extension| !SUPPORTED_VIDEO_EXTENSIONS.contains(&extension))
    {
        return Err(VideoImportError::UnsupportedExtension(path.to_path_buf()));
    }

    Ok(())
}

fn get_video_by_id(
    connection: &Connection,
    video_id: &str,
) -> VideoImportResult<Option<VideoRecord>> {
    let mut statement = connection.prepare(
        "SELECT id, title, source_path, library_path, storage_mode, status, imported_at
         FROM videos
         WHERE id = ?1",
    )?;
    let mut rows = statement.query_map(params![video_id], read_video_record)?;

    rows.next().transpose().map_err(Into::into)
}

fn read_video_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<VideoRecord> {
    Ok(VideoRecord {
        id: row.get(0)?,
        title: row.get(1)?,
        source_path: row.get(2)?,
        library_path: row.get(3)?,
        storage_mode: row.get(4)?,
        status: row.get(5)?,
        imported_at: row.get(6)?,
    })
}

fn new_video_id() -> String {
    let unique_suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();

    format!("video_{}_{}", std::process::id(), unique_suffix)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn unique_temp_path(name: &str, extension: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{name}-{unique_suffix}.{extension}"
        ))
    }

    #[test]
    fn import_linked_video_inserts_pending_linked_record() {
        let database_path = unique_temp_path("library", "sqlite");
        let video_path = unique_temp_path("sample-video", "mp4");
        fs::write(&video_path, b"fake video bytes").expect("write sample video");

        let record = import_linked_video(&database_path, &video_path).expect("import linked video");

        assert_eq!(
            record.title,
            video_path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("video file stem")
        );
        assert_eq!(record.source_path, video_path.display().to_string());
        assert_eq!(record.library_path, None);
        assert_eq!(record.storage_mode, LINKED_STORAGE_MODE);
        assert_eq!(record.status, PENDING_STATUS);

        let videos = list_videos(&database_path).expect("list videos");
        assert_eq!(videos, vec![record]);

        fs::remove_file(database_path).expect("remove temporary database");
        fs::remove_file(video_path).expect("remove temporary video");
    }

    #[test]
    fn import_linked_video_rejects_missing_source() {
        let database_path = unique_temp_path("library", "sqlite");
        let video_path = unique_temp_path("missing-video", "mp4");

        let error =
            import_linked_video(database_path, &video_path).expect_err("reject missing source");

        assert!(matches!(error, VideoImportError::SourceMissing(_)));
    }

    #[test]
    fn import_linked_video_rejects_unsupported_extension() {
        let database_path = unique_temp_path("library", "sqlite");
        let video_path = unique_temp_path("notes", "txt");
        fs::write(&video_path, b"not a video").expect("write sample text file");

        let error = import_linked_video(database_path, &video_path).expect_err("reject text file");

        assert!(matches!(error, VideoImportError::UnsupportedExtension(_)));

        fs::remove_file(video_path).expect("remove temporary text file");
    }
}
