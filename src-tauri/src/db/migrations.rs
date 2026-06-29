use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};

const INITIAL_SCHEMA: &str = include_str!("../../migrations/001_initial_schema.sql");
const PROCESSING_JOBS_SCHEMA: &str = include_str!("../../migrations/002_processing_jobs.sql");

const MIGRATIONS: &[(i64, &str, &str)] = &[
    (1, "initial_schema", INITIAL_SCHEMA),
    (2, "processing_jobs", PROCESSING_JOBS_SCHEMA),
];

pub const DEFAULT_CATEGORIES: &[&str] = &[
    "Education",
    "Finance",
    "Technology",
    "Business",
    "Marketing",
    "Health",
    "Legal",
    "Personal Project",
    "News",
    "Other",
];

#[derive(Debug)]
pub enum DbError {
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
    InvalidDatabasePath(PathBuf),
}

impl fmt::Display for DbError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "database file operation failed: {error}"),
            Self::Sqlite(error) => write!(formatter, "sqlite operation failed: {error}"),
            Self::InvalidDatabasePath(path) => {
                write!(
                    formatter,
                    "database path is a directory: {}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for DbError {}

impl From<std::io::Error> for DbError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rusqlite::Error> for DbError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type DbResult<T> = Result<T, DbError>;

pub fn create_empty_library_database(path: impl AsRef<Path>) -> DbResult<Connection> {
    let path = path.as_ref();

    if path.is_dir() {
        return Err(DbError::InvalidDatabasePath(path.to_path_buf()));
    }

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let mut connection = Connection::open(path)?;
    run_migrations(&mut connection)?;
    Ok(connection)
}

pub fn run_migrations(connection: &mut Connection) -> DbResult<()> {
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );",
    )?;

    let transaction = connection.transaction()?;

    for (version, name, sql) in MIGRATIONS {
        let already_applied: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE version = ?1",
            params![version],
            |row| row.get(0),
        )?;

        if already_applied == 0 {
            transaction.execute_batch(sql)?;
            transaction.execute(
                "INSERT INTO schema_migrations (version, name) VALUES (?1, ?2)",
                params![version, name],
            )?;
        }
    }

    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn table_exists(connection: &Connection, table_name: &str) -> rusqlite::Result<bool> {
        connection.query_row(
            "SELECT EXISTS(
                SELECT 1
                FROM sqlite_master
                WHERE type = 'table' AND name = ?1
            )",
            params![table_name],
            |row| row.get(0),
        )
    }

    fn category_count(connection: &Connection) -> rusqlite::Result<i64> {
        connection.query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
    }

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
    fn migrations_create_expected_schema() {
        let mut connection = Connection::open_in_memory().expect("open in-memory database");

        run_migrations(&mut connection).expect("run migrations");

        for table in [
            "videos",
            "transcript_segments",
            "summaries",
            "categories",
            "tags",
            "video_tags",
            "keywords",
            "video_notes",
            "transcript_segments_fts",
            "summaries_fts",
            "video_notes_fts",
            "keywords_fts",
            "processing_jobs",
        ] {
            assert!(table_exists(&connection, table).expect("inspect sqlite schema"));
        }
    }

    #[test]
    fn default_categories_are_seeded_once() {
        let mut connection = Connection::open_in_memory().expect("open in-memory database");

        run_migrations(&mut connection).expect("run migrations first time");
        run_migrations(&mut connection).expect("run migrations second time");

        assert_eq!(
            category_count(&connection).expect("count categories"),
            DEFAULT_CATEGORIES.len() as i64
        );

        let education_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM categories WHERE name = ?1",
                params!["Education"],
                |row| row.get(0),
            )
            .expect("count education category");
        assert_eq!(education_count, 1);
    }

    #[test]
    fn create_empty_library_database_creates_file_database() {
        let database_path = temp_database_path("smoke");

        {
            let connection = create_empty_library_database(&database_path)
                .expect("create empty library database");
            assert!(table_exists(&connection, "videos").expect("inspect sqlite schema"));
            assert!(database_path.exists());
        }

        fs::remove_file(database_path).expect("remove temporary database");
    }
}
