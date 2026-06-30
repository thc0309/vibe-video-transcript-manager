use std::path::Path;

use rusqlite::params;
use serde::Serialize;

use crate::db::migrations::{create_empty_library_database, DbError};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub video_id: String,
    pub title: String,
    pub match_kind: String,
    pub snippet: String,
    pub timestamp_seconds: Option<f64>,
}

#[derive(Debug)]
pub enum SearchError {
    Database(DbError),
    Sqlite(rusqlite::Error),
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "search database setup failed: {error}"),
            Self::Sqlite(error) => write!(formatter, "search query failed: {error}"),
        }
    }
}

impl std::error::Error for SearchError {}

impl From<DbError> for SearchError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for SearchError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type SearchResultSet<T> = Result<T, SearchError>;

pub fn search_library(database_path: impl AsRef<Path>, query: &str) -> SearchResultSet<Vec<SearchResult>> {
    let normalized = query.trim();
    if normalized.is_empty() {
        return Ok(Vec::new());
    }

    let connection = create_empty_library_database(database_path)?;
    let like = format!("%{}%", normalized);
    let mut results = Vec::new();

    let mut transcript_stmt = connection.prepare(
        "SELECT ts.video_id, v.title,
                COALESCE(NULLIF(TRIM(ts.reviewed_text), ''), ts.raw_text) AS snippet,
                ts.start_time_seconds
         FROM transcript_segments ts
         INNER JOIN videos v ON v.id = ts.video_id
         WHERE ts.id IN (
             SELECT rowid FROM transcript_segments_fts
             WHERE transcript_segments_fts MATCH ?1
         )
         ORDER BY v.updated_at DESC, ts.start_time_seconds
         LIMIT 20",
    )?;
    let transcript_rows = transcript_stmt.query_map(params![normalized], |row| {
        Ok(SearchResult {
            video_id: row.get(0)?,
            title: row.get(1)?,
            match_kind: "transcript".to_string(),
            snippet: row.get(2)?,
            timestamp_seconds: Some(row.get(3)?),
        })
    })?;
    results.extend(transcript_rows.collect::<Result<Vec<_>, _>>()?);

    let mut summary_stmt = connection.prepare(
        "SELECT s.video_id, v.title,
                COALESCE(s.short_summary, s.detailed_summary, '') AS snippet
         FROM summaries s
         INNER JOIN videos v ON v.id = s.video_id
         WHERE s.video_id IN (
            SELECT video_id FROM summaries_fts WHERE summaries_fts MATCH ?1
         )
         ORDER BY v.updated_at DESC
         LIMIT 10",
    )?;
    let summary_rows = summary_stmt.query_map(params![normalized], |row| {
        Ok(SearchResult {
            video_id: row.get(0)?,
            title: row.get(1)?,
            match_kind: "summary".to_string(),
            snippet: row.get(2)?,
            timestamp_seconds: None,
        })
    })?;
    results.extend(summary_rows.collect::<Result<Vec<_>, _>>()?);

    let mut note_stmt = connection.prepare(
        "SELECT n.video_id, v.title, n.markdown
         FROM video_notes n
         INNER JOIN videos v ON v.id = n.video_id
         WHERE n.video_id IN (
            SELECT video_id FROM video_notes_fts WHERE video_notes_fts MATCH ?1
         )
         ORDER BY n.updated_at DESC
         LIMIT 10",
    )?;
    let note_rows = note_stmt.query_map(params![normalized], |row| {
        Ok(SearchResult {
            video_id: row.get(0)?,
            title: row.get(1)?,
            match_kind: "note".to_string(),
            snippet: row.get(2)?,
            timestamp_seconds: None,
        })
    })?;
    results.extend(note_rows.collect::<Result<Vec<_>, _>>()?);

    if results.is_empty() {
        let mut fallback_stmt = connection.prepare(
            "SELECT id, title, COALESCE(description, '') FROM videos
             WHERE title LIKE ?1 OR COALESCE(description, '') LIKE ?1
             ORDER BY updated_at DESC
             LIMIT 10",
        )?;
        let fallback_rows = fallback_stmt.query_map(params![like], |row| {
            Ok(SearchResult {
                video_id: row.get(0)?,
                title: row.get(1)?,
                match_kind: "video".to_string(),
                snippet: row.get(2)?,
                timestamp_seconds: None,
            })
        })?;
        results.extend(fallback_rows.collect::<Result<Vec<_>, _>>()?);
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use rusqlite::params;

    use super::*;
    use crate::db::migrations::create_empty_library_database;
    use crate::db::notes::save_video_note;
    use crate::db::summaries::{save_summary, ChapterRecord, NewSummary};
    use crate::db::transcripts::{replace_transcript_segments, NewTranscriptSegment};

    fn temp_database_path(test_name: &str) -> std::path::PathBuf {
        let unique_suffix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-search-{test_name}-{unique_suffix}.sqlite"
        ))
    }

    #[test]
    fn search_returns_transcript_and_note_matches() {
        let database_path = temp_database_path("fts");
        let connection = create_empty_library_database(&database_path).expect("db");
        connection
            .execute(
                "INSERT INTO videos (id, title, source_path, storage_mode, status)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params!["video_1", "AI Video", "/tmp/video.mp4", "linked", "completed"],
            )
            .expect("video");
        drop(connection);

        replace_transcript_segments(
            &database_path,
            "video_1",
            &[NewTranscriptSegment {
                segment_index: 0,
                start_time_seconds: 12.0,
                end_time_seconds: 20.0,
                raw_text: "machine learning basics".to_string(),
            }],
        )
        .expect("transcript");
        save_video_note(&database_path, "video_1", "markdown note about embeddings").expect("note");
        save_summary(
            &database_path,
            "video_1",
            &NewSummary {
                title_suggestion: Some("AI".to_string()),
                description_suggestion: Some("Desc".to_string()),
                short_summary: "Hoc may".to_string(),
                detailed_summary: "Noi dung".to_string(),
                key_points: vec!["a".to_string(), "b".to_string(), "c".to_string()],
                chapters: vec![ChapterRecord {
                    title: "Muc 1".to_string(),
                    start_time_seconds: 0.0,
                    end_time_seconds: 10.0,
                }],
                provider: "test".to_string(),
                model: "test".to_string(),
                prompt_version: "test".to_string(),
            },
        )
        .expect("summary");

        let transcript_matches = search_library(&database_path, "learning").expect("search");
        let note_matches = search_library(&database_path, "embeddings").expect("search");

        assert!(transcript_matches.iter().any(|result| result.match_kind == "transcript"));
        assert!(note_matches.iter().any(|result| result.match_kind == "note"));

        std::fs::remove_file(database_path).expect("remove db");
    }
}
