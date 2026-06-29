use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db::migrations::{create_empty_library_database, DbError};

pub const LINKED_STORAGE_MODE: &str = "linked";
pub const COPIED_STORAGE_MODE: &str = "copied";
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
    CopyDestinationExists(PathBuf),
    Io(std::io::Error),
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
            Self::CopyDestinationExists(path) => {
                write!(
                    formatter,
                    "copy destination already exists: {}",
                    path.display()
                )
            }
            Self::Io(error) => write!(formatter, "video file operation failed: {error}"),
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

impl From<std::io::Error> for VideoImportError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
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

    insert_video(&connection, &id, source_path, None, LINKED_STORAGE_MODE)?;
    get_video_by_id(&connection, &id)?.ok_or(rusqlite::Error::QueryReturnedNoRows.into())
}

pub fn import_copied_video(
    database_path: impl AsRef<Path>,
    library_root: impl AsRef<Path>,
    source_path: impl AsRef<Path>,
) -> VideoImportResult<VideoRecord> {
    let source_path = source_path.as_ref();
    validate_video_source(source_path)?;

    let connection = create_empty_library_database(database_path)?;
    let id = new_video_id();
    let extension = source_path
        .extension()
        .and_then(|extension| extension.to_str())
        .expect("validated video source should have extension");
    let video_folder = library_root.as_ref().join("videos").join(&id);
    let library_path = video_folder.join(format!("original.{extension}"));

    copy_source_to_destination(source_path, &library_path)?;
    insert_video(
        &connection,
        &id,
        source_path,
        Some(library_path.as_path()),
        COPIED_STORAGE_MODE,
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

fn insert_video(
    connection: &Connection,
    id: &str,
    source_path: &Path,
    library_path: Option<&Path>,
    storage_mode: &str,
) -> VideoImportResult<()> {
    connection.execute(
        "INSERT INTO videos (
            id,
            title,
            source_path,
            library_path,
            storage_mode,
            status
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            id,
            title_from_path(source_path),
            source_path.display().to_string(),
            library_path.map(|path| path.display().to_string()),
            storage_mode,
            PENDING_STATUS
        ],
    )?;

    Ok(())
}

fn copy_source_to_destination(
    source_path: &Path,
    destination_path: &Path,
) -> VideoImportResult<()> {
    if destination_path.exists() {
        return Err(VideoImportError::CopyDestinationExists(
            destination_path.to_path_buf(),
        ));
    }

    if let Some(parent) = destination_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut source = File::open(source_path)?;
    let mut destination = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination_path)?;

    io::copy(&mut source, &mut destination)?;

    Ok(())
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

fn title_from_path(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.trim().is_empty())
        .unwrap_or("Untitled video")
        .to_string()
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

    fn unique_temp_dir(name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{name}-{unique_suffix}"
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

    #[test]
    fn import_copied_video_creates_library_original_without_touching_source() {
        let library_root = unique_temp_dir("library-root");
        let database_path = library_root.join("database.sqlite");
        let video_path = unique_temp_path("sample-copy", "mp4");
        fs::write(&video_path, b"original bytes").expect("write sample video");

        let record = import_copied_video(&database_path, &library_root, &video_path)
            .expect("import copied video");
        let library_path = PathBuf::from(record.library_path.clone().expect("library path"));

        assert_eq!(record.source_path, video_path.display().to_string());
        assert_eq!(record.storage_mode, COPIED_STORAGE_MODE);
        assert_eq!(record.status, PENDING_STATUS);
        assert_eq!(
            fs::read(&library_path).expect("read copied video"),
            b"original bytes"
        );
        assert_eq!(
            fs::read(&video_path).expect("read source video"),
            b"original bytes"
        );
        assert!(library_path.starts_with(library_root.join("videos").join(&record.id)));

        fs::remove_dir_all(library_root).expect("remove temporary library");
        fs::remove_file(video_path).expect("remove temporary video");
    }

    #[test]
    fn copy_source_to_destination_never_overwrites_existing_file() {
        let source_path = unique_temp_path("source", "mp4");
        let destination_path = unique_temp_path("destination", "mp4");
        fs::write(&source_path, b"new bytes").expect("write source video");
        fs::write(&destination_path, b"existing bytes").expect("write destination video");

        let error = copy_source_to_destination(&source_path, &destination_path)
            .expect_err("reject existing destination");

        assert!(matches!(error, VideoImportError::CopyDestinationExists(_)));
        assert_eq!(
            fs::read(&destination_path).expect("read destination video"),
            b"existing bytes"
        );

        fs::remove_file(source_path).expect("remove temporary source");
        fs::remove_file(destination_path).expect("remove temporary destination");
    }
}
