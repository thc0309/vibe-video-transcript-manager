use std::fmt;
use std::path::Path;

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db::migrations::{create_empty_library_database, DbError};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptSegment {
    pub id: i64,
    pub video_id: String,
    pub segment_index: u32,
    pub start_time_seconds: f64,
    pub end_time_seconds: f64,
    pub raw_text: String,
    pub reviewed_text: Option<String>,
    pub needs_review: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewTranscriptSegment {
    pub segment_index: u32,
    pub start_time_seconds: f64,
    pub end_time_seconds: f64,
    pub raw_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewedTranscriptSegmentInput {
    pub id: i64,
    pub reviewed_text: String,
}

#[derive(Debug)]
pub enum TranscriptError {
    Database(DbError),
    Sqlite(rusqlite::Error),
    InvalidSegment(String),
}

impl fmt::Display for TranscriptError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "transcript database setup failed: {error}"),
            Self::Sqlite(error) => {
                write!(formatter, "transcript database operation failed: {error}")
            }
            Self::InvalidSegment(message) => {
                write!(formatter, "invalid transcript segment: {message}")
            }
        }
    }
}

impl std::error::Error for TranscriptError {}

impl From<DbError> for TranscriptError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for TranscriptError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type TranscriptResult<T> = Result<T, TranscriptError>;

pub fn replace_transcript_segments(
    database_path: impl AsRef<Path>,
    video_id: &str,
    segments: &[NewTranscriptSegment],
) -> TranscriptResult<Vec<TranscriptSegment>> {
    validate_segments(segments)?;

    let mut connection = create_empty_library_database(database_path)?;
    let transaction = connection.transaction()?;

    transaction.execute(
        "DELETE FROM transcript_segments_fts WHERE video_id = ?1",
        params![video_id],
    )?;
    transaction.execute(
        "DELETE FROM transcript_segments WHERE video_id = ?1",
        params![video_id],
    )?;

    for segment in segments {
        transaction.execute(
            "INSERT INTO transcript_segments (
                video_id,
                segment_index,
                start_time_seconds,
                end_time_seconds,
                raw_text,
                needs_review
             ) VALUES (?1, ?2, ?3, ?4, ?5, 1)",
            params![
                video_id,
                segment.segment_index,
                segment.start_time_seconds,
                segment.end_time_seconds,
                segment.raw_text
            ],
        )?;
        transaction.execute(
            "INSERT INTO transcript_segments_fts (video_id, raw_text, cleaned_text, reviewed_text)
             VALUES (?1, ?2, '', '')",
            params![video_id, segment.raw_text],
        )?;
    }

    transaction.commit()?;
    refresh_transcript_fts(&connection, video_id)?;
    list_transcript_segments_with_connection(&connection, video_id)
}

pub fn list_transcript_segments(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> TranscriptResult<Vec<TranscriptSegment>> {
    let connection = create_empty_library_database(database_path)?;

    list_transcript_segments_with_connection(&connection, video_id)
}

fn list_transcript_segments_with_connection(
    connection: &Connection,
    video_id: &str,
) -> TranscriptResult<Vec<TranscriptSegment>> {
    let mut statement = connection.prepare(
        "SELECT id,
                video_id,
                segment_index,
                start_time_seconds,
                end_time_seconds,
                raw_text,
                reviewed_text,
                needs_review
         FROM transcript_segments
         WHERE video_id = ?1
         ORDER BY segment_index",
    )?;
    let rows = statement.query_map(params![video_id], read_transcript_segment)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn save_reviewed_transcript_segments(
    database_path: impl AsRef<Path>,
    video_id: &str,
    segments: &[ReviewedTranscriptSegmentInput],
) -> TranscriptResult<Vec<TranscriptSegment>> {
    let mut connection = create_empty_library_database(database_path)?;
    let transaction = connection.transaction()?;

    for segment in segments {
        let reviewed_text = segment.reviewed_text.trim();
        if reviewed_text.is_empty() {
            return Err(TranscriptError::InvalidSegment(
                "reviewed transcript text cannot be empty".to_string(),
            ));
        }

        let updated_rows = transaction.execute(
            "UPDATE transcript_segments
             SET reviewed_text = ?1,
                 needs_review = 0,
                 updated_at = CURRENT_TIMESTAMP
             WHERE id = ?2 AND video_id = ?3",
            params![reviewed_text, segment.id, video_id],
        )?;

        if updated_rows == 0 {
            return Err(TranscriptError::InvalidSegment(format!(
                "transcript segment does not exist for video: {}",
                segment.id
            )));
        }
    }

    transaction.commit()?;
    refresh_transcript_fts(&connection, video_id)?;
    list_transcript_segments_with_connection(&connection, video_id)
}

pub fn transcript_has_saved_review(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> TranscriptResult<bool> {
    let connection = create_empty_library_database(database_path)?;
    let review_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM transcript_segments
         WHERE video_id = ?1
           AND reviewed_text IS NOT NULL
           AND TRIM(reviewed_text) != ''
           AND needs_review = 0",
        params![video_id],
        |row| row.get(0),
    )?;

    Ok(review_count > 0)
}

pub fn approved_transcript_text(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> TranscriptResult<String> {
    let segments = list_transcript_segments(database_path, video_id)?;
    let approved = segments
        .iter()
        .map(|segment| {
            let text = segment
                .reviewed_text
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or(segment.raw_text.trim());
            format!(
                "[{:.3}-{:.3}] {}",
                segment.start_time_seconds, segment.end_time_seconds, text
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    if approved.trim().is_empty() {
        return Err(TranscriptError::InvalidSegment(
            "approved transcript is empty".to_string(),
        ));
    }

    Ok(approved)
}

pub fn refresh_transcript_fts(connection: &Connection, video_id: &str) -> TranscriptResult<()> {
    connection.execute(
        "DELETE FROM transcript_segments_fts WHERE video_id = ?1",
        params![video_id],
    )?;

    let mut statement = connection.prepare(
        "SELECT id, raw_text, COALESCE(cleaned_text, ''), COALESCE(reviewed_text, '')
         FROM transcript_segments
         WHERE video_id = ?1
         ORDER BY segment_index",
    )?;
    let rows = statement.query_map(params![video_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;

    for row in rows {
        let (id, raw_text, cleaned_text, reviewed_text) = row?;
        connection.execute(
            "INSERT INTO transcript_segments_fts (rowid, video_id, raw_text, cleaned_text, reviewed_text)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, video_id, raw_text, cleaned_text, reviewed_text],
        )?;
    }

    Ok(())
}

fn validate_segments(segments: &[NewTranscriptSegment]) -> TranscriptResult<()> {
    if segments.is_empty() {
        return Err(TranscriptError::InvalidSegment(
            "at least one transcript segment is required".to_string(),
        ));
    }

    for segment in segments {
        if segment.raw_text.trim().is_empty() {
            return Err(TranscriptError::InvalidSegment(
                "segment text cannot be empty".to_string(),
            ));
        }

        if segment.end_time_seconds < segment.start_time_seconds {
            return Err(TranscriptError::InvalidSegment(
                "segment end time cannot be before start time".to_string(),
            ));
        }
    }

    Ok(())
}

fn read_transcript_segment(row: &rusqlite::Row<'_>) -> rusqlite::Result<TranscriptSegment> {
    let needs_review: i64 = row.get(7)?;

    Ok(TranscriptSegment {
        id: row.get(0)?,
        video_id: row.get(1)?,
        segment_index: row.get(2)?,
        start_time_seconds: row.get(3)?,
        end_time_seconds: row.get(4)?,
        raw_text: row.get(5)?,
        reviewed_text: row.get(6)?,
        needs_review: needs_review == 1,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_database_path(test_name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{test_name}-{unique_suffix}.sqlite"
        ))
    }

    fn seed_video(database_path: &Path) {
        let connection =
            create_empty_library_database(database_path).expect("open temporary database");
        connection
            .execute(
                "INSERT INTO videos (id, title, source_path, storage_mode, status)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    "video_1",
                    "Video 1",
                    "C:/Videos/video.mp4",
                    "linked",
                    "pending"
                ],
            )
            .expect("insert video for transcript");
    }

    #[test]
    fn replace_transcript_segments_persists_timestamped_draft() {
        let database_path = temp_database_path("transcript");
        seed_video(&database_path);

        let segments = replace_transcript_segments(
            &database_path,
            "video_1",
            &[
                NewTranscriptSegment {
                    segment_index: 0,
                    start_time_seconds: 0.0,
                    end_time_seconds: 1.5,
                    raw_text: "Xin chao".to_string(),
                },
                NewTranscriptSegment {
                    segment_index: 1,
                    start_time_seconds: 1.5,
                    end_time_seconds: 3.0,
                    raw_text: "The gioi".to_string(),
                },
            ],
        )
        .expect("replace transcript");

        assert_eq!(segments.len(), 2);
        assert!(segments.iter().all(|segment| segment.needs_review));
        assert_eq!(segments[0].raw_text, "Xin chao");

        std::fs::remove_file(database_path).expect("remove temporary database");
    }

    #[test]
    fn save_reviewed_transcript_segments_keeps_raw_text() {
        let database_path = temp_database_path("transcript-reviewed");
        seed_video(&database_path);

        let original = replace_transcript_segments(
            &database_path,
            "video_1",
            &[NewTranscriptSegment {
                segment_index: 0,
                start_time_seconds: 0.0,
                end_time_seconds: 1.5,
                raw_text: "Xin chao".to_string(),
            }],
        )
        .expect("seed transcript");

        let updated = save_reviewed_transcript_segments(
            &database_path,
            "video_1",
            &[ReviewedTranscriptSegmentInput {
                id: original[0].id,
                reviewed_text: "Xin chao Viet Nam".to_string(),
            }],
        )
        .expect("save reviewed transcript");

        assert_eq!(updated[0].raw_text, "Xin chao");
        assert_eq!(
            updated[0].reviewed_text.as_deref(),
            Some("Xin chao Viet Nam")
        );
        assert!(!updated[0].needs_review);

        std::fs::remove_file(database_path).expect("remove temporary database");
    }
}
