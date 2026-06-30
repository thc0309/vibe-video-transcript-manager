use std::fmt;
use std::path::Path;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::db::migrations::{create_empty_library_database, DbError};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterRecord {
    pub title: String,
    pub start_time_seconds: f64,
    pub end_time_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryRecord {
    pub video_id: String,
    pub title_suggestion: Option<String>,
    pub description_suggestion: Option<String>,
    pub short_summary: Option<String>,
    pub detailed_summary: Option<String>,
    pub key_points: Vec<String>,
    pub chapters: Vec<ChapterRecord>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub prompt_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewSummary {
    pub title_suggestion: Option<String>,
    pub description_suggestion: Option<String>,
    pub short_summary: String,
    pub detailed_summary: String,
    pub key_points: Vec<String>,
    pub chapters: Vec<ChapterRecord>,
    pub provider: String,
    pub model: String,
    pub prompt_version: String,
}

#[derive(Debug)]
pub enum SummaryError {
    Database(DbError),
    Sqlite(rusqlite::Error),
    Json(serde_json::Error),
    NotFound(String),
}

impl fmt::Display for SummaryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "summary database setup failed: {error}"),
            Self::Sqlite(error) => write!(formatter, "summary database operation failed: {error}"),
            Self::Json(error) => write!(formatter, "summary json failed: {error}"),
            Self::NotFound(id) => write!(formatter, "summary not found for video: {id}"),
        }
    }
}

impl std::error::Error for SummaryError {}

impl From<DbError> for SummaryError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for SummaryError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl From<serde_json::Error> for SummaryError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub type SummaryResult<T> = Result<T, SummaryError>;

pub fn save_summary(
    database_path: impl AsRef<Path>,
    video_id: &str,
    summary: &NewSummary,
) -> SummaryResult<SummaryRecord> {
    let connection = create_empty_library_database(database_path)?;
    let key_points_json = serde_json::to_string(&summary.key_points)?;
    let chapters_json = serde_json::to_string(&summary.chapters)?;

    connection.execute(
        "INSERT INTO summaries (
            video_id, title_suggestion, description_suggestion,
            short_summary, detailed_summary, key_points_json, chapters_json,
            provider, model, prompt_version
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(video_id) DO UPDATE SET
            title_suggestion = excluded.title_suggestion,
            description_suggestion = excluded.description_suggestion,
            short_summary = excluded.short_summary,
            detailed_summary = excluded.detailed_summary,
            key_points_json = excluded.key_points_json,
            chapters_json = excluded.chapters_json,
            provider = excluded.provider,
            model = excluded.model,
            prompt_version = excluded.prompt_version,
            updated_at = CURRENT_TIMESTAMP",
        params![
            video_id,
            summary.title_suggestion,
            summary.description_suggestion,
            summary.short_summary,
            summary.detailed_summary,
            key_points_json,
            chapters_json,
            summary.provider,
            summary.model,
            summary.prompt_version,
        ],
    )?;

    refresh_summary_fts(&connection, video_id)?;
    load_summary_with_connection(&connection, video_id)?
        .ok_or_else(|| SummaryError::NotFound(video_id.to_string()))
}

pub fn load_summary(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> SummaryResult<Option<SummaryRecord>> {
    let connection = create_empty_library_database(database_path)?;
    load_summary_with_connection(&connection, video_id)
}

fn load_summary_with_connection(
    connection: &Connection,
    video_id: &str,
) -> SummaryResult<Option<SummaryRecord>> {
    let mut statement = connection.prepare(
        "SELECT video_id, title_suggestion, description_suggestion,
                short_summary, detailed_summary, key_points_json, chapters_json,
                provider, model, prompt_version
         FROM summaries WHERE video_id = ?1",
    )?;
    let mut rows = statement.query_map(params![video_id], read_summary_row)?;

    rows.next().transpose().map_err(Into::into)
}

pub fn refresh_summary_fts(connection: &Connection, video_id: &str) -> SummaryResult<()> {
    connection.execute(
        "DELETE FROM summaries_fts WHERE video_id = ?1",
        params![video_id],
    )?;

    let summary = load_summary_with_connection(connection, video_id)?;

    if let Some(summary) = summary {
        let key_points = summary.key_points.join("\n");
        let chapters = summary
            .chapters
            .iter()
            .map(|chapter| format!("{} {} {}", chapter.title, chapter.start_time_seconds, chapter.end_time_seconds))
            .collect::<Vec<_>>()
            .join("\n");

        connection.execute(
            "INSERT INTO summaries_fts (
                video_id, title_suggestion, description_suggestion,
                short_summary, detailed_summary, key_points, chapters
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                video_id,
                summary.title_suggestion,
                summary.description_suggestion,
                summary.short_summary,
                summary.detailed_summary,
                key_points,
                chapters,
            ],
        )?;
    }

    Ok(())
}

fn read_summary_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SummaryRecord> {
    let key_points_json: String = row.get(5)?;
    let chapters_json: String = row.get(6)?;
    let key_points: Vec<String> = serde_json::from_str(&key_points_json).unwrap_or_default();
    let chapters: Vec<ChapterRecord> = serde_json::from_str(&chapters_json).unwrap_or_default();

    Ok(SummaryRecord {
        video_id: row.get(0)?,
        title_suggestion: row.get(1)?,
        description_suggestion: row.get(2)?,
        short_summary: row.get(3)?,
        detailed_summary: row.get(4)?,
        key_points,
        chapters,
        provider: row.get(7)?,
        model: row.get(8)?,
        prompt_version: row.get(9)?,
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

    fn seed_video(database_path: &Path) {
        let connection =
            create_empty_library_database(database_path).expect("open temporary database");
        connection
            .execute(
                "INSERT INTO videos (id, title, source_path, storage_mode, status)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params!["video_1", "Video 1", "C:/Videos/video.mp4", "linked", "pending"],
            )
            .expect("insert video");
    }

    #[test]
    fn save_summary_persists_structured_metadata() {
        let database_path = temp_database_path("summary-save");
        seed_video(&database_path);

        let saved = save_summary(
            &database_path,
            "video_1",
            &NewSummary {
                title_suggestion: Some("Tiêu đề".to_string()),
                description_suggestion: Some("Mô tả".to_string()),
                short_summary: "Tóm tắt ngắn".to_string(),
                detailed_summary: "Tóm tắt chi tiết".to_string(),
                key_points: vec!["Điểm 1".to_string()],
                chapters: vec![ChapterRecord {
                    title: "Chương 1".to_string(),
                    start_time_seconds: 0.0,
                    end_time_seconds: 60.0,
                }],
                provider: "fake".to_string(),
                model: "fake-v1".to_string(),
                prompt_version: "v1".to_string(),
            },
        )
        .expect("save summary");

        assert_eq!(saved.short_summary, Some("Tóm tắt ngắn".to_string()));
        assert_eq!(saved.key_points, vec!["Điểm 1".to_string()]);

        std::fs::remove_file(database_path).expect("remove temporary database");
    }
}
