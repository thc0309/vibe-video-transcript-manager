use std::fmt;
use std::path::Path;

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db::migrations::{create_empty_library_database, DbError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagRecord {
    pub id: i64,
    pub name: String,
    pub video_count: u32,
}

#[derive(Debug)]
pub enum TagError {
    Database(DbError),
    Sqlite(rusqlite::Error),
    NotFound(i64),
    InvalidMerge(String),
}

impl fmt::Display for TagError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "tag database setup failed: {error}"),
            Self::Sqlite(error) => write!(formatter, "tag database operation failed: {error}"),
            Self::NotFound(id) => write!(formatter, "tag not found: {id}"),
            Self::InvalidMerge(message) => write!(formatter, "invalid tag merge: {message}"),
        }
    }
}

impl std::error::Error for TagError {}

impl From<DbError> for TagError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for TagError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type TagResult<T> = Result<T, TagError>;

pub fn list_tags(database_path: impl AsRef<Path>) -> TagResult<Vec<TagRecord>> {
    let connection = create_empty_library_database(database_path)?;
    let mut statement = connection.prepare(
        "SELECT t.id, t.name,
                (SELECT COUNT(*) FROM video_tags vt WHERE vt.tag_id = t.id) AS video_count
         FROM tags t
         ORDER BY t.name",
    )?;
    let rows = statement.query_map([], read_tag_row)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn update_tag_name(
    database_path: impl AsRef<Path>,
    tag_id: i64,
    name: &str,
) -> TagResult<TagRecord> {
    let trimmed = name.trim();

    if trimmed.is_empty() {
        return Err(TagError::InvalidMerge("tag name cannot be empty".to_string()));
    }

    let connection = create_empty_library_database(database_path)?;
    let updated = connection.execute(
        "UPDATE tags SET name = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![trimmed, tag_id],
    )?;

    if updated == 0 {
        return Err(TagError::NotFound(tag_id));
    }

    load_tag_with_connection(&connection, tag_id)?.ok_or(TagError::NotFound(tag_id))
}

pub fn merge_tags(
    database_path: impl AsRef<Path>,
    source_tag_id: i64,
    target_tag_id: i64,
) -> TagResult<TagRecord> {
    if source_tag_id == target_tag_id {
        return Err(TagError::InvalidMerge(
            "source and target tags must differ".to_string(),
        ));
    }

    let connection = create_empty_library_database(database_path)?;
    let transaction = connection.unchecked_transaction()?;

    let source_exists: i64 = transaction.query_row(
        "SELECT COUNT(*) FROM tags WHERE id = ?1",
        params![source_tag_id],
        |row| row.get(0),
    )?;
    let target_exists: i64 = transaction.query_row(
        "SELECT COUNT(*) FROM tags WHERE id = ?1",
        params![target_tag_id],
        |row| row.get(0),
    )?;

    if source_exists == 0 || target_exists == 0 {
        return Err(TagError::NotFound(if source_exists == 0 {
            source_tag_id
        } else {
            target_tag_id
        }));
    }

    transaction.execute(
        "INSERT OR IGNORE INTO video_tags (video_id, tag_id, source)
         SELECT video_id, ?1, source FROM video_tags WHERE tag_id = ?2",
        params![target_tag_id, source_tag_id],
    )?;
    transaction.execute(
        "DELETE FROM video_tags WHERE tag_id = ?1",
        params![source_tag_id],
    )?;
    transaction.execute("DELETE FROM tags WHERE id = ?1", params![source_tag_id])?;
    transaction.commit()?;

    load_tag_with_connection(&connection, target_tag_id)?.ok_or(TagError::NotFound(target_tag_id))
}

pub fn upsert_ai_tags(
    database_path: impl AsRef<Path>,
    video_id: &str,
    tag_names: &[String],
) -> TagResult<()> {
    let connection = create_empty_library_database(database_path)?;
    let transaction = connection.unchecked_transaction()?;

    transaction.execute(
        "DELETE FROM video_tags WHERE video_id = ?1 AND source = 'ai'",
        params![video_id],
    )?;

    for name in tag_names {
        let trimmed = name.trim();

        if trimmed.is_empty() {
            continue;
        }

        transaction.execute(
            "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
            params![trimmed],
        )?;
        let tag_id: i64 = transaction.query_row(
            "SELECT id FROM tags WHERE name = ?1",
            params![trimmed],
            |row| row.get(0),
        )?;
        transaction.execute(
            "INSERT OR IGNORE INTO video_tags (video_id, tag_id, source) VALUES (?1, ?2, 'ai')",
            params![video_id, tag_id],
        )?;
    }

    transaction.commit()?;
    Ok(())
}

pub fn upsert_ai_keywords(
    database_path: impl AsRef<Path>,
    video_id: &str,
    keywords: &[String],
) -> TagResult<()> {
    let connection = create_empty_library_database(database_path)?;
    let transaction = connection.unchecked_transaction()?;

    transaction.execute(
        "DELETE FROM keywords WHERE video_id = ?1 AND source = 'ai'",
        params![video_id],
    )?;
    transaction.execute(
        "DELETE FROM keywords_fts WHERE video_id = ?1",
        params![video_id],
    )?;

    for keyword in keywords {
        let trimmed = keyword.trim();

        if trimmed.is_empty() {
            continue;
        }

        transaction.execute(
            "INSERT INTO keywords (video_id, keyword, source) VALUES (?1, ?2, 'ai')",
            params![video_id, trimmed],
        )?;
        transaction.execute(
            "INSERT INTO keywords_fts (video_id, keyword) VALUES (?1, ?2)",
            params![video_id, trimmed],
        )?;
    }

    transaction.commit()?;
    Ok(())
}

fn load_tag_with_connection(
    connection: &Connection,
    tag_id: i64,
) -> TagResult<Option<TagRecord>> {
    let mut statement = connection.prepare(
        "SELECT t.id, t.name,
                (SELECT COUNT(*) FROM video_tags vt WHERE vt.tag_id = t.id) AS video_count
         FROM tags t WHERE t.id = ?1",
    )?;
    let mut rows = statement.query_map(params![tag_id], read_tag_row)?;

    rows.next().transpose().map_err(Into::into)
}

fn read_tag_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TagRecord> {
    Ok(TagRecord {
        id: row.get(0)?,
        name: row.get(1)?,
        video_count: row.get(2)?,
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

    #[test]
    fn merge_tags_moves_video_associations() {
        let database_path = temp_database_path("tag-merge");
        let connection =
            create_empty_library_database(&database_path).expect("create database");
        connection
            .execute(
                "INSERT INTO videos (id, title, source_path, storage_mode, status)
                 VALUES ('video_1', 'Video', 'C:/v.mp4', 'linked', 'pending')",
                [],
            )
            .expect("insert video");
        connection
            .execute("INSERT INTO tags (name) VALUES ('alpha'), ('beta')", [])
            .expect("insert tags");
        connection
            .execute(
                "INSERT INTO video_tags (video_id, tag_id, source) VALUES ('video_1', 1, 'user')",
                [],
            )
            .expect("link tag");

        let merged = merge_tags(&database_path, 1, 2).expect("merge tags");

        assert_eq!(merged.name, "beta");
        assert_eq!(merged.video_count, 1);
        assert!(list_tags(&database_path)
            .expect("list tags")
            .iter()
            .all(|tag| tag.name != "alpha"));

        std::fs::remove_file(database_path).expect("remove temporary database");
    }
}
