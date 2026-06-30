use std::fmt;
use std::path::Path;

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db::migrations::{create_empty_library_database, DbError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoNote {
    pub video_id: String,
    pub markdown: String,
    pub updated_at: String,
}

#[derive(Debug)]
pub enum NoteError {
    Database(DbError),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for NoteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "note database setup failed: {error}"),
            Self::Sqlite(error) => write!(formatter, "note database operation failed: {error}"),
        }
    }
}

impl std::error::Error for NoteError {}

impl From<DbError> for NoteError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for NoteError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type NoteResult<T> = Result<T, NoteError>;

pub fn save_video_note(
    database_path: impl AsRef<Path>,
    video_id: &str,
    markdown: &str,
) -> NoteResult<VideoNote> {
    let connection = create_empty_library_database(database_path)?;

    connection.execute(
        "INSERT INTO video_notes (video_id, markdown)
         VALUES (?1, ?2)
         ON CONFLICT(video_id) DO UPDATE SET
            markdown = excluded.markdown,
            updated_at = CURRENT_TIMESTAMP",
        params![video_id, markdown],
    )?;

    refresh_note_fts(&connection, video_id)?;
    load_video_note_with_connection(&connection, video_id)
}

pub fn load_video_note(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> NoteResult<VideoNote> {
    let connection = create_empty_library_database(database_path)?;
    load_video_note_with_connection(&connection, video_id)
}

pub fn list_recent_notes(
    database_path: impl AsRef<Path>,
    limit: u32,
) -> NoteResult<Vec<VideoNote>> {
    let connection = create_empty_library_database(database_path)?;
    let mut statement = connection.prepare(
        "SELECT video_id, markdown, updated_at
         FROM video_notes
         WHERE TRIM(markdown) != ''
         ORDER BY updated_at DESC
         LIMIT ?1",
    )?;
    let rows = statement.query_map(params![limit], read_note_row)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

fn load_video_note_with_connection(
    connection: &Connection,
    video_id: &str,
) -> NoteResult<VideoNote> {
    let mut statement = connection.prepare(
        "SELECT video_id, markdown, updated_at FROM video_notes WHERE video_id = ?1",
    )?;
    let mut rows = statement.query_map(params![video_id], read_note_row)?;

    if let Some(note) = rows.next() {
        return note.map_err(Into::into);
    }

    Ok(VideoNote {
        video_id: video_id.to_string(),
        markdown: String::new(),
        updated_at: String::new(),
    })
}

pub fn refresh_note_fts(connection: &Connection, video_id: &str) -> NoteResult<()> {
    connection.execute(
        "DELETE FROM video_notes_fts WHERE video_id = ?1",
        params![video_id],
    )?;

    let note = load_video_note_with_connection(connection, video_id)?;

    if !note.markdown.trim().is_empty() {
        connection.execute(
            "INSERT INTO video_notes_fts (video_id, markdown) VALUES (?1, ?2)",
            params![video_id, note.markdown],
        )?;
    }

    Ok(())
}

fn read_note_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<VideoNote> {
    Ok(VideoNote {
        video_id: row.get(0)?,
        markdown: row.get(1)?,
        updated_at: row.get(2)?,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use rusqlite::params;

    use super::*;
    use crate::db::migrations::create_empty_library_database;

    fn temp_database_path(test_name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{test_name}-{unique_suffix}.sqlite"
        ))
    }

    fn seed_video(database_path: &Path, id: &str) {
        let connection =
            create_empty_library_database(database_path).expect("open temporary database");
        connection
            .execute(
                "INSERT INTO videos (id, title, source_path, storage_mode, status)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, "Video", "C:/Videos/video.mp4", "linked", "pending"],
            )
            .expect("insert video");
    }

    #[test]
    fn save_video_note_persists_markdown() {
        let database_path = temp_database_path("note-save");
        seed_video(&database_path, "video_1");

        let note = save_video_note(&database_path, "video_1", "# Ghi chú\nNội dung")
            .expect("save note");

        assert!(note.markdown.contains("Ghi chú"));

        std::fs::remove_file(database_path).expect("remove temporary database");
    }
}
