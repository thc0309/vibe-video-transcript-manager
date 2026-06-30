use std::fmt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::db::migrations::{create_empty_library_database, DbError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    ExtractingAudio,
    Transcribing,
    WaitingReview,
    TranscriptApproved,
    Summarizing,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessingJob {
    pub id: String,
    pub video_id: String,
    pub status: JobStatus,
    pub current_step: String,
    pub progress_percent: u8,
    pub error_message: Option<String>,
    pub attempts: u32,
    pub updated_at: String,
}

#[derive(Debug)]
pub enum JobError {
    Database(DbError),
    Sqlite(rusqlite::Error),
    InvalidTransition { from: JobStatus, to: JobStatus },
    JobNotFound(String),
}

impl fmt::Display for JobError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "queue database setup failed: {error}"),
            Self::Sqlite(error) => write!(formatter, "queue database operation failed: {error}"),
            Self::InvalidTransition { from, to } => {
                write!(
                    formatter,
                    "invalid queue transition from {from:?} to {to:?}"
                )
            }
            Self::JobNotFound(id) => write!(formatter, "queue job not found: {id}"),
        }
    }
}

impl std::error::Error for JobError {}

impl From<DbError> for JobError {
    fn from(error: DbError) -> Self {
        Self::Database(error)
    }
}

impl From<rusqlite::Error> for JobError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

pub type JobResult<T> = Result<T, JobError>;

pub fn create_processing_job(
    database_path: impl AsRef<Path>,
    video_id: &str,
) -> JobResult<ProcessingJob> {
    let connection = create_empty_library_database(database_path)?;

    if let Some(existing_job) = get_active_processing_job_for_video(&connection, video_id)? {
        return Ok(existing_job);
    }

    let id = new_job_id();

    connection.execute(
        "INSERT INTO processing_jobs (id, video_id, status, current_step)
         VALUES (?1, ?2, ?3, ?4)",
        params![id, video_id, status_value(JobStatus::Pending), "Queued"],
    )?;

    get_processing_job(&connection, &id)?.ok_or(JobError::JobNotFound(id))
}

pub fn list_processing_jobs(database_path: impl AsRef<Path>) -> JobResult<Vec<ProcessingJob>> {
    let connection = create_empty_library_database(database_path)?;
    let mut statement = connection.prepare(
        "SELECT id, video_id, status, current_step, progress_percent, error_message, attempts, updated_at
         FROM processing_jobs
         ORDER BY updated_at DESC, created_at DESC",
    )?;
    let rows = statement.query_map([], read_processing_job)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn load_processing_job(
    database_path: impl AsRef<Path>,
    job_id: &str,
) -> JobResult<ProcessingJob> {
    let connection = create_empty_library_database(database_path)?;

    get_processing_job(&connection, job_id)?
        .ok_or_else(|| JobError::JobNotFound(job_id.to_string()))
}

pub fn transition_processing_job(
    database_path: impl AsRef<Path>,
    job_id: &str,
    next_status: JobStatus,
    error_message: Option<String>,
) -> JobResult<ProcessingJob> {
    let connection = create_empty_library_database(database_path)?;
    let current = get_processing_job(&connection, job_id)?
        .ok_or_else(|| JobError::JobNotFound(job_id.to_string()))?;

    if !transition_allowed(current.status, next_status) {
        return Err(JobError::InvalidTransition {
            from: current.status,
            to: next_status,
        });
    }

    let next_step = step_for_status(next_status);
    let progress = progress_for_status(next_status);
    let attempts_increment = u32::from(matches!(next_status, JobStatus::Pending));
    let stored_error = if matches!(next_status, JobStatus::Failed) {
        error_message
    } else {
        None
    };

    connection.execute(
        "UPDATE processing_jobs
         SET status = ?1,
             current_step = ?2,
             progress_percent = ?3,
             error_message = ?4,
             attempts = attempts + ?5,
             updated_at = CURRENT_TIMESTAMP
         WHERE id = ?6",
        params![
            status_value(next_status),
            next_step,
            progress,
            stored_error,
            attempts_increment,
            job_id
        ],
    )?;

    get_processing_job(&connection, job_id)?
        .ok_or_else(|| JobError::JobNotFound(job_id.to_string()))
}

pub fn update_processing_job_step(
    database_path: impl AsRef<Path>,
    job_id: &str,
    current_step: &str,
    progress_percent: u8,
) -> JobResult<ProcessingJob> {
    let connection = create_empty_library_database(database_path)?;
    let updated_rows = connection.execute(
        "UPDATE processing_jobs
         SET current_step = ?1,
             progress_percent = ?2,
             updated_at = CURRENT_TIMESTAMP
         WHERE id = ?3",
        params![current_step, progress_percent.min(100), job_id],
    )?;

    if updated_rows == 0 {
        return Err(JobError::JobNotFound(job_id.to_string()));
    }

    get_processing_job(&connection, job_id)?
        .ok_or_else(|| JobError::JobNotFound(job_id.to_string()))
}

fn transition_allowed(from: JobStatus, to: JobStatus) -> bool {
    matches!(
        (from, to),
        (JobStatus::Pending, JobStatus::ExtractingAudio)
            | (JobStatus::Pending, JobStatus::Failed)
            | (JobStatus::Pending, JobStatus::Cancelled)
            | (JobStatus::ExtractingAudio, JobStatus::Transcribing)
            | (JobStatus::ExtractingAudio, JobStatus::Failed)
            | (JobStatus::ExtractingAudio, JobStatus::Cancelled)
            | (JobStatus::Transcribing, JobStatus::WaitingReview)
            | (JobStatus::Transcribing, JobStatus::Failed)
            | (JobStatus::Transcribing, JobStatus::Cancelled)
            | (JobStatus::WaitingReview, JobStatus::TranscriptApproved)
            | (JobStatus::WaitingReview, JobStatus::Failed)
            | (JobStatus::WaitingReview, JobStatus::Cancelled)
            | (JobStatus::TranscriptApproved, JobStatus::Summarizing)
            | (JobStatus::TranscriptApproved, JobStatus::Failed)
            | (JobStatus::TranscriptApproved, JobStatus::Cancelled)
            | (JobStatus::Summarizing, JobStatus::Completed)
            | (JobStatus::Summarizing, JobStatus::Failed)
            | (JobStatus::Summarizing, JobStatus::Cancelled)
            | (JobStatus::Failed, JobStatus::Pending)
            | (JobStatus::Cancelled, JobStatus::Pending)
    )
}

fn get_processing_job(connection: &Connection, job_id: &str) -> JobResult<Option<ProcessingJob>> {
    let mut statement = connection.prepare(
        "SELECT id, video_id, status, current_step, progress_percent, error_message, attempts, updated_at
         FROM processing_jobs
         WHERE id = ?1",
    )?;
    let mut rows = statement.query_map(params![job_id], read_processing_job)?;

    rows.next().transpose().map_err(Into::into)
}

fn get_active_processing_job_for_video(
    connection: &Connection,
    video_id: &str,
) -> JobResult<Option<ProcessingJob>> {
    let mut statement = connection.prepare(
        "SELECT id, video_id, status, current_step, progress_percent, error_message, attempts, updated_at
         FROM processing_jobs
         WHERE video_id = ?1
           AND status NOT IN ('completed', 'failed', 'cancelled')
         ORDER BY updated_at DESC, created_at DESC
         LIMIT 1",
    )?;
    let mut rows = statement.query_map(params![video_id], read_processing_job)?;

    rows.next().transpose().map_err(Into::into)
}

fn read_processing_job(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProcessingJob> {
    let status: String = row.get(2)?;
    Ok(ProcessingJob {
        id: row.get(0)?,
        video_id: row.get(1)?,
        status: parse_status(&status).unwrap_or(JobStatus::Failed),
        current_step: row.get(3)?,
        progress_percent: row.get::<_, u8>(4)?,
        error_message: row.get(5)?,
        attempts: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn parse_status(value: &str) -> Option<JobStatus> {
    Some(match value {
        "pending" => JobStatus::Pending,
        "extracting_audio" => JobStatus::ExtractingAudio,
        "transcribing" => JobStatus::Transcribing,
        "waiting_review" => JobStatus::WaitingReview,
        "transcript_approved" => JobStatus::TranscriptApproved,
        "summarizing" => JobStatus::Summarizing,
        "completed" => JobStatus::Completed,
        "failed" => JobStatus::Failed,
        "cancelled" => JobStatus::Cancelled,
        _ => return None,
    })
}

fn status_value(status: JobStatus) -> &'static str {
    match status {
        JobStatus::Pending => "pending",
        JobStatus::ExtractingAudio => "extracting_audio",
        JobStatus::Transcribing => "transcribing",
        JobStatus::WaitingReview => "waiting_review",
        JobStatus::TranscriptApproved => "transcript_approved",
        JobStatus::Summarizing => "summarizing",
        JobStatus::Completed => "completed",
        JobStatus::Failed => "failed",
        JobStatus::Cancelled => "cancelled",
    }
}

fn step_for_status(status: JobStatus) -> &'static str {
    match status {
        JobStatus::Pending => "Queued",
        JobStatus::ExtractingAudio => "Extracting audio",
        JobStatus::Transcribing => "Transcribing",
        JobStatus::WaitingReview => "Waiting review",
        JobStatus::TranscriptApproved => "Transcript approved",
        JobStatus::Summarizing => "Summarizing",
        JobStatus::Completed => "Completed",
        JobStatus::Failed => "Failed",
        JobStatus::Cancelled => "Cancelled",
    }
}

fn progress_for_status(status: JobStatus) -> u8 {
    match status {
        JobStatus::Pending => 0,
        JobStatus::ExtractingAudio => 15,
        JobStatus::Transcribing => 45,
        JobStatus::WaitingReview => 65,
        JobStatus::TranscriptApproved => 75,
        JobStatus::Summarizing => 90,
        JobStatus::Completed => 100,
        JobStatus::Failed | JobStatus::Cancelled => 0,
    }
}

fn new_job_id() -> String {
    let unique_suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();

    format!("job_{}_{}", std::process::id(), unique_suffix)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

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
            .expect("insert video for queue job");
    }

    #[test]
    fn queue_job_transitions_through_valid_states() {
        let database_path = temp_database_path("queue-valid");
        seed_video(&database_path);
        let job = create_processing_job(&database_path, "video_1").expect("create queue job");

        let extracting =
            transition_processing_job(&database_path, &job.id, JobStatus::ExtractingAudio, None)
                .expect("transition to extracting");

        assert_eq!(extracting.status, JobStatus::ExtractingAudio);
        assert_eq!(extracting.current_step, "Extracting audio");
        assert_eq!(extracting.progress_percent, 15);

        std::fs::remove_file(database_path).expect("remove temporary database");
    }

    #[test]
    fn invalid_queue_transition_is_rejected() {
        let database_path = temp_database_path("queue-invalid");
        seed_video(&database_path);
        let job = create_processing_job(&database_path, "video_1").expect("create queue job");

        let error = transition_processing_job(&database_path, &job.id, JobStatus::Completed, None)
            .expect_err("reject invalid transition");

        assert!(matches!(error, JobError::InvalidTransition { .. }));

        std::fs::remove_file(database_path).expect("remove temporary database");
    }

    #[test]
    fn failed_queue_job_stores_error_message_and_retries() {
        let database_path = temp_database_path("queue-failed");
        seed_video(&database_path);
        let job = create_processing_job(&database_path, "video_1").expect("create queue job");

        let failed = transition_processing_job(
            &database_path,
            &job.id,
            JobStatus::Failed,
            Some("ffmpeg exited 1".to_string()),
        )
        .expect("transition to failed");
        assert_eq!(failed.error_message, Some("ffmpeg exited 1".to_string()));

        let retried = transition_processing_job(&database_path, &job.id, JobStatus::Pending, None)
            .expect("retry failed job");
        assert_eq!(retried.status, JobStatus::Pending);
        assert_eq!(retried.error_message, None);
        assert_eq!(retried.attempts, 1);

        std::fs::remove_file(database_path).expect("remove temporary database");
    }

    #[test]
    fn create_queue_job_reuses_active_job_for_video() {
        let database_path = temp_database_path("queue-existing-active");
        seed_video(&database_path);
        let first = create_processing_job(&database_path, "video_1").expect("create queue job");
        let second =
            create_processing_job(&database_path, "video_1").expect("reuse active queue job");

        assert_eq!(first.id, second.id);
        assert_eq!(
            list_processing_jobs(&database_path)
                .expect("list jobs")
                .len(),
            1
        );

        std::fs::remove_file(database_path).expect("remove temporary database");
    }

    #[test]
    fn update_queue_job_step_changes_progress_without_status_transition() {
        let database_path = temp_database_path("queue-step");
        seed_video(&database_path);
        let job = create_processing_job(&database_path, "video_1").expect("create queue job");

        let updated = update_processing_job_step(&database_path, &job.id, "Chunking audio", 35)
            .expect("update job step");

        assert_eq!(updated.status, JobStatus::Pending);
        assert_eq!(updated.current_step, "Chunking audio");
        assert_eq!(updated.progress_percent, 35);

        std::fs::remove_file(database_path).expect("remove temporary database");
    }

    #[test]
    fn active_queue_job_can_be_cancelled_from_processing_states() {
        let database_path = temp_database_path("queue-cancel-active");
        seed_video(&database_path);
        let job = create_processing_job(&database_path, "video_1").expect("create queue job");
        let extracting = transition_processing_job(
            &database_path,
            &job.id,
            JobStatus::ExtractingAudio,
            None,
        )
        .expect("transition to extracting");
        let transcribing = transition_processing_job(
            &database_path,
            &extracting.id,
            JobStatus::Transcribing,
            None,
        )
        .expect("transition to transcribing");

        let cancelled = transition_processing_job(
            &database_path,
            &transcribing.id,
            JobStatus::Cancelled,
            None,
        )
        .expect("cancel active job");

        assert_eq!(cancelled.status, JobStatus::Cancelled);

        std::fs::remove_file(database_path).expect("remove temporary database");
    }
}
