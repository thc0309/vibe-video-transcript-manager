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
pub const EXTRACTING_AUDIO_STATUS: &str = "extracting_audio";
pub const TRANSCRIBING_STATUS: &str = "transcribing";
pub const TRANSCRIPT_DRAFT_STATUS: &str = "transcript_draft";
pub const TRANSCRIPT_APPROVED_STATUS: &str = "transcript_approved";
pub const SUMMARIZING_STATUS: &str = "summarizing";
pub const COMPLETED_STATUS: &str = "completed";
pub const FAILED_STATUS: &str = "failed";

const SUPPORTED_VIDEO_EXTENSIONS: &[&str] = &["mp4", "mov", "mkv", "webm", "m4v", "avi"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoRecord {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub source_path: String,
    pub library_path: Option<String>,
    pub storage_mode: String,
    pub status: String,
    pub imported_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredVideoFile {
    pub path: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedImportFile {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderDiscovery {
    pub supported: Vec<DiscoveredVideoFile>,
    pub skipped: Vec<SkippedImportFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderImportSummary {
    pub imported: Vec<VideoRecord>,
    pub skipped: Vec<SkippedImportFile>,
}

#[derive(Debug)]
pub enum VideoImportError {
    Database(DbError),
    Sqlite(rusqlite::Error),
    SourceMissing(PathBuf),
    SourceIsDirectory(PathBuf),
    SourceIsNotDirectory(PathBuf),
    UnsupportedExtension(PathBuf),
    CopyDestinationExists(PathBuf),
    InvalidMetadata(String),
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
            Self::SourceIsNotDirectory(path) => {
                write!(
                    formatter,
                    "folder path is not a directory: {}",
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
            Self::InvalidMetadata(message) => {
                write!(formatter, "invalid video metadata: {message}")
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
        "SELECT id, title, description, source_path, library_path, storage_mode, status, imported_at
         FROM videos
         ORDER BY imported_at DESC, created_at DESC",
    )?;
    let rows = statement.query_map([], read_video_base_record)?;
    let base_records = rows.collect::<Result<Vec<_>, _>>()?;

    base_records
        .into_iter()
        .map(|mut record| {
            record.tags = video_tags(&connection, &record.id)?;
            Ok(record)
        })
        .collect()
}

pub fn update_video_metadata(
    database_path: impl AsRef<Path>,
    video_id: &str,
    title: &str,
    description: Option<&str>,
    tags: &[String],
) -> VideoImportResult<VideoRecord> {
    let mut connection = create_empty_library_database(database_path)?;
    let title = normalize_title(title)?;
    let description = normalize_description(description);
    let tags = normalize_tags(tags)?;
    let transaction = connection.transaction()?;
    let updated_rows = transaction.execute(
        "UPDATE videos
         SET title = ?1, description = ?2, updated_at = CURRENT_TIMESTAMP
         WHERE id = ?3",
        params![title, description, video_id],
    )?;

    if updated_rows == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows.into());
    }

    transaction.execute(
        "DELETE FROM video_tags WHERE video_id = ?1",
        params![video_id],
    )?;

    for tag in tags {
        transaction.execute(
            "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
            params![tag],
        )?;
        let tag_id: i64 =
            transaction.query_row("SELECT id FROM tags WHERE name = ?1", params![tag], |row| {
                row.get(0)
            })?;
        transaction.execute(
            "INSERT OR IGNORE INTO video_tags (video_id, tag_id, source)
             VALUES (?1, ?2, 'user')",
            params![video_id, tag_id],
        )?;
    }

    transaction.commit()?;
    get_video_by_id(&connection, video_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows.into())
}

pub fn load_video_by_id(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> VideoImportResult<VideoRecord> {
    let connection = create_empty_library_database(database_path)?;

    get_video_by_id(&connection, video_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows.into())
}

pub fn update_video_status(
    database_path: impl AsRef<Path>,
    video_id: &str,
    status: &str,
) -> VideoImportResult<VideoRecord> {
    let connection = create_empty_library_database(database_path)?;
    let updated_rows = connection.execute(
        "UPDATE videos
         SET status = ?1, updated_at = CURRENT_TIMESTAMP
         WHERE id = ?2",
        params![status, video_id],
    )?;

    if updated_rows == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows.into());
    }

    get_video_by_id(&connection, video_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows.into())
}

pub fn delete_video(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> VideoImportResult<VideoRecord> {
    let connection = create_empty_library_database(database_path)?;
    let record =
        get_video_by_id(&connection, video_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    let deleted_rows = connection.execute("DELETE FROM videos WHERE id = ?1", params![video_id])?;

    if deleted_rows == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows.into());
    }

    Ok(record)
}

pub fn discover_video_folder(folder_path: impl AsRef<Path>) -> VideoImportResult<FolderDiscovery> {
    let folder_path = folder_path.as_ref();

    if !folder_path.exists() {
        return Err(VideoImportError::SourceMissing(folder_path.to_path_buf()));
    }

    if !folder_path.is_dir() {
        return Err(VideoImportError::SourceIsNotDirectory(
            folder_path.to_path_buf(),
        ));
    }

    let mut supported = Vec::new();
    let mut skipped = Vec::new();

    for entry in fs::read_dir(folder_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            skipped.push(skipped_file(&path, "Folder"));
            continue;
        }

        if is_supported_video_file(&path) {
            supported.push(DiscoveredVideoFile {
                path: path.display().to_string(),
                title: title_from_path(&path),
            });
        } else {
            skipped.push(skipped_file(&path, "Unsupported file type"));
        }
    }

    supported.sort_by(|left, right| left.path.cmp(&right.path));
    skipped.sort_by(|left, right| left.path.cmp(&right.path));

    Ok(FolderDiscovery { supported, skipped })
}

pub fn import_video_folder(
    database_path: impl AsRef<Path>,
    library_root: impl AsRef<Path>,
    folder_path: impl AsRef<Path>,
    storage_mode: &str,
) -> VideoImportResult<FolderImportSummary> {
    let discovery = discover_video_folder(folder_path)?;
    let database_path = database_path.as_ref();
    let library_root = library_root.as_ref();
    let mut imported = Vec::new();
    let mut skipped = discovery.skipped;

    for video in discovery.supported {
        let source_path = PathBuf::from(&video.path);
        let result = match storage_mode {
            COPIED_STORAGE_MODE => import_copied_video(database_path, library_root, &source_path),
            _ => import_linked_video(database_path, &source_path),
        };

        match result {
            Ok(record) => imported.push(record),
            Err(error) => skipped.push(skipped_file(&source_path, &error.to_string())),
        }
    }

    Ok(FolderImportSummary { imported, skipped })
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

    if !is_supported_video_file(path) {
        return Err(VideoImportError::UnsupportedExtension(path.to_path_buf()));
    }

    Ok(())
}

fn is_supported_video_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
        .is_some_and(|extension| SUPPORTED_VIDEO_EXTENSIONS.contains(&extension))
}

fn skipped_file(path: &Path, reason: &str) -> SkippedImportFile {
    SkippedImportFile {
        path: path.display().to_string(),
        reason: reason.to_string(),
    }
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
        "SELECT id, title, description, source_path, library_path, storage_mode, status, imported_at
         FROM videos
         WHERE id = ?1",
    )?;
    let mut rows = statement.query_map(params![video_id], read_video_base_record)?;

    let Some(mut record) = rows.next().transpose()? else {
        return Ok(None);
    };

    record.tags = video_tags(connection, &record.id)?;
    Ok(Some(record))
}

fn read_video_base_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<VideoRecord> {
    Ok(VideoRecord {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        tags: Vec::new(),
        source_path: row.get(3)?,
        library_path: row.get(4)?,
        storage_mode: row.get(5)?,
        status: row.get(6)?,
        imported_at: row.get(7)?,
    })
}

fn video_tags(connection: &Connection, video_id: &str) -> VideoImportResult<Vec<String>> {
    let mut statement = connection.prepare(
        "SELECT tags.name
         FROM tags
         INNER JOIN video_tags ON video_tags.tag_id = tags.id
         WHERE video_tags.video_id = ?1
         ORDER BY lower(tags.name), tags.name",
    )?;
    let rows = statement.query_map(params![video_id], |row| row.get(0))?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

fn normalize_title(title: &str) -> VideoImportResult<String> {
    let trimmed = title.trim();

    if trimmed.is_empty() {
        return Err(VideoImportError::InvalidMetadata(
            "title is required".to_string(),
        ));
    }

    if trimmed.chars().count() > 240 {
        return Err(VideoImportError::InvalidMetadata(
            "title must be 240 characters or fewer".to_string(),
        ));
    }

    Ok(trimmed.to_string())
}

fn normalize_description(description: Option<&str>) -> Option<String> {
    description
        .map(str::trim)
        .filter(|description| !description.is_empty())
        .map(ToString::to_string)
}

fn normalize_tags(tags: &[String]) -> VideoImportResult<Vec<String>> {
    let mut normalized = Vec::new();

    for tag in tags {
        let trimmed = tag.trim();

        if trimmed.is_empty() {
            continue;
        }

        if trimmed.chars().count() > 80 {
            return Err(VideoImportError::InvalidMetadata(
                "tags must be 80 characters or fewer".to_string(),
            ));
        }

        if !normalized
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(trimmed))
        {
            normalized.push(trimmed.to_string());
        }
    }

    if normalized.len() > 20 {
        return Err(VideoImportError::InvalidMetadata(
            "at most 20 tags are allowed".to_string(),
        ));
    }

    Ok(normalized)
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
    fn update_video_metadata_persists_title_description_and_user_tags() {
        let database_path = unique_temp_path("metadata-library", "sqlite");
        let video_path = unique_temp_path("metadata-video", "mp4");
        fs::write(&video_path, b"fake video bytes").expect("write sample video");
        let record = import_linked_video(&database_path, &video_path).expect("import video");

        let updated = update_video_metadata(
            &database_path,
            &record.id,
            "  Better title  ",
            Some("  A useful description  "),
            &[
                "Manufacturing".to_string(),
                "chips".to_string(),
                "manufacturing".to_string(),
            ],
        )
        .expect("update metadata");

        assert_eq!(updated.title, "Better title");
        assert_eq!(
            updated.description,
            Some("A useful description".to_string())
        );
        assert_eq!(updated.tags, vec!["chips", "Manufacturing"]);

        let videos = list_videos(&database_path).expect("list videos");
        assert_eq!(videos[0].title, "Better title");
        assert_eq!(videos[0].tags, vec!["chips", "Manufacturing"]);

        fs::remove_file(database_path).expect("remove temporary database");
        fs::remove_file(video_path).expect("remove temporary video");
    }

    #[test]
    fn update_video_metadata_rejects_empty_title() {
        let database_path = unique_temp_path("metadata-empty-title-library", "sqlite");
        let video_path = unique_temp_path("metadata-empty-title-video", "mp4");
        fs::write(&video_path, b"fake video bytes").expect("write sample video");
        let record = import_linked_video(&database_path, &video_path).expect("import video");

        let error = update_video_metadata(&database_path, &record.id, "   ", None, &[])
            .expect_err("reject empty title");

        assert!(matches!(error, VideoImportError::InvalidMetadata(_)));

        fs::remove_file(database_path).expect("remove temporary database");
        fs::remove_file(video_path).expect("remove temporary video");
    }

    #[test]
    fn update_video_status_persists_processing_state() {
        let database_path = unique_temp_path("status-library", "sqlite");
        let video_path = unique_temp_path("status-video", "mp4");
        fs::write(&video_path, b"fake video bytes").expect("write sample video");
        let record = import_linked_video(&database_path, &video_path).expect("import video");

        let updated = update_video_status(&database_path, &record.id, TRANSCRIBING_STATUS)
            .expect("update video status");

        assert_eq!(updated.status, TRANSCRIBING_STATUS);
        assert_eq!(
            load_video_by_id(&database_path, &record.id)
                .expect("load video")
                .status,
            TRANSCRIBING_STATUS
        );

        fs::remove_file(database_path).expect("remove temporary database");
        fs::remove_file(video_path).expect("remove temporary video");
    }

    #[test]
    fn delete_video_removes_record_from_library() {
        let database_path = unique_temp_path("delete-library", "sqlite");
        let video_path = unique_temp_path("delete-video", "mp4");
        fs::write(&video_path, b"fake video bytes").expect("write sample video");
        let record = import_linked_video(&database_path, &video_path).expect("import video");

        let deleted = delete_video(&database_path, &record.id).expect("delete video");

        assert_eq!(deleted.id, record.id);
        assert!(list_videos(&database_path).expect("list videos").is_empty());

        fs::remove_file(database_path).expect("remove temporary database");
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

    #[test]
    fn discover_video_folder_lists_supported_and_skipped_files() {
        let folder_path = unique_temp_dir("mixed-folder");
        fs::create_dir_all(&folder_path).expect("create mixed folder");
        let video_path = folder_path.join("lesson.mp4");
        let upper_video_path = folder_path.join("clip.MOV");
        let notes_path = folder_path.join("notes.txt");
        fs::write(&video_path, b"video").expect("write video");
        fs::write(&upper_video_path, b"video").expect("write uppercase video");
        fs::write(&notes_path, b"notes").expect("write notes");

        let discovery = discover_video_folder(&folder_path).expect("discover video folder");

        assert_eq!(discovery.supported.len(), 2);
        assert!(discovery
            .supported
            .iter()
            .any(|video| video.path == video_path.display().to_string()));
        assert_eq!(discovery.skipped.len(), 1);
        assert_eq!(discovery.skipped[0].path, notes_path.display().to_string());
        assert_eq!(discovery.skipped[0].reason, "Unsupported file type");

        fs::remove_dir_all(folder_path).expect("remove mixed folder");
    }

    #[test]
    fn import_video_folder_creates_pending_records_and_skips_unsupported_files() {
        let library_root = unique_temp_dir("batch-library");
        let folder_path = unique_temp_dir("batch-source");
        fs::create_dir_all(&folder_path).expect("create source folder");
        let first_video = folder_path.join("first.mp4");
        let second_video = folder_path.join("second.mkv");
        let skipped_file_path = folder_path.join("readme.md");
        fs::write(&first_video, b"first").expect("write first video");
        fs::write(&second_video, b"second").expect("write second video");
        fs::write(&skipped_file_path, b"skip").expect("write skipped file");

        let summary = import_video_folder(
            library_root.join("database.sqlite"),
            &library_root,
            &folder_path,
            LINKED_STORAGE_MODE,
        )
        .expect("import folder");

        assert_eq!(summary.imported.len(), 2);
        assert!(summary
            .imported
            .iter()
            .all(|video| video.status == PENDING_STATUS));
        assert_eq!(summary.skipped.len(), 1);
        assert_eq!(
            summary.skipped[0].path,
            skipped_file_path.display().to_string()
        );

        fs::remove_dir_all(library_root).expect("remove library folder");
        fs::remove_dir_all(folder_path).expect("remove source folder");
    }
}
