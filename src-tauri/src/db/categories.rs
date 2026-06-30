use std::fmt;
use std::path::Path;

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::db::migrations::{create_empty_library_database, DbError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRecord {
    pub id: i64,
    pub name: String,
    pub video_count: u32,
}

#[derive(Debug)]
pub enum CategoryError {
    Database(DbError),
    Sqlite(rusqlite::Error),
    NotFound(i64),
    DuplicateName(String),
}

impl fmt::Display for CategoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "category database setup failed: {error}"),
            Self::Sqlite(error) => {
                write!(formatter, "category database operation failed: {error}")
            }
            Self::NotFound(id) => write!(formatter, "category not found: {id}"),
            Self::DuplicateName(name) => write!(formatter, "category name already exists: {name}"),
        }
    }
}

impl std::error::Error for CategoryError {}

impl From<DbError> for CategoryError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for CategoryError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type CategoryResult<T> = Result<T, CategoryError>;

pub fn list_categories(database_path: impl AsRef<Path>) -> CategoryResult<Vec<CategoryRecord>> {
    let connection = create_empty_library_database(database_path)?;
    let mut statement = connection.prepare(
        "SELECT c.id, c.name,
                (SELECT COUNT(*) FROM videos v WHERE v.category_id = c.id) AS video_count
         FROM categories c
         ORDER BY c.name",
    )?;
    let rows = statement.query_map([], read_category_row)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn update_category_name(
    database_path: impl AsRef<Path>,
    category_id: i64,
    name: &str,
) -> CategoryResult<CategoryRecord> {
    let trimmed = name.trim();

    if trimmed.is_empty() {
        return Err(CategoryError::DuplicateName(name.to_string()));
    }

    let connection = create_empty_library_database(database_path)?;
    let updated = connection.execute(
        "UPDATE categories SET name = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![trimmed, category_id],
    )?;

    if updated == 0 {
        return Err(CategoryError::NotFound(category_id));
    }

    load_category_with_connection(&connection, category_id)?
        .ok_or(CategoryError::NotFound(category_id))
}

pub fn set_video_category(
    database_path: impl AsRef<Path>,
    video_id: &str,
    category_id: Option<i64>,
) -> CategoryResult<()> {
    let connection = create_empty_library_database(database_path)?;
    connection.execute(
        "UPDATE videos SET category_id = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![category_id, video_id],
    )?;

    Ok(())
}

pub fn find_category_id_by_name(
    connection: &Connection,
    name: &str,
) -> CategoryResult<Option<i64>> {
    let mut statement =
        connection.prepare("SELECT id FROM categories WHERE LOWER(name) = LOWER(?1) LIMIT 1")?;
    let mut rows = statement.query_map(params![name.trim()], |row| row.get(0))?;

    Ok(rows.next().transpose()?)
}

fn load_category_with_connection(
    connection: &Connection,
    category_id: i64,
) -> CategoryResult<Option<CategoryRecord>> {
    let mut statement = connection.prepare(
        "SELECT c.id, c.name,
                (SELECT COUNT(*) FROM videos v WHERE v.category_id = c.id) AS video_count
         FROM categories c WHERE c.id = ?1",
    )?;
    let mut rows = statement.query_map(params![category_id], read_category_row)?;

    rows.next().transpose().map_err(Into::into)
}

fn read_category_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CategoryRecord> {
    Ok(CategoryRecord {
        id: row.get(0)?,
        name: row.get(1)?,
        video_count: row.get(2)?,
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

    #[test]
    fn list_categories_includes_seeded_defaults() {
        let database_path = temp_database_path("categories-list");
        create_empty_library_database(&database_path).expect("create database");

        let categories = list_categories(&database_path).expect("list categories");

        assert!(categories.iter().any(|category| category.name == "Education"));
        assert!(categories.len() >= 10);

        std::fs::remove_file(database_path).expect("remove temporary database");
    }
}
