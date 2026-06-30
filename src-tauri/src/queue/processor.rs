use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::collections::HashSet;

use crate::db::jobs::{
    load_processing_job, transition_processing_job, update_processing_job_step, JobStatus,
    ProcessingJob,
};
use crate::db::transcripts::{replace_transcript_segments, NewTranscriptSegment};
use crate::db::videos::{
    load_video_by_id, update_video_status, EXTRACTING_AUDIO_STATUS, FAILED_STATUS,
    TRANSCRIBING_STATUS, TRANSCRIPT_DRAFT_STATUS,
};
use crate::media::chunking::{create_audio_chunks, AudioChunk};
use crate::media::ffmpeg::extract_normalized_wav;
use crate::subtitles::{write_subtitle_files, SubtitleFiles};
use crate::transcription::whisper::{transcribe_audio, WhisperSegment};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessingTools {
    pub ffmpeg_path: PathBuf,
    pub whisper_cpp_path: PathBuf,
    pub model_path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessingConfig {
    pub chunk_length_seconds: u32,
    pub chunk_overlap_seconds: u32,
    pub cleanup_temp_files: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessingArtifacts {
    pub audio_path: PathBuf,
    pub chunks_dir: PathBuf,
    pub subtitle_files: SubtitleFiles,
    pub log_path: PathBuf,
}

#[derive(Debug)]
pub enum ProcessingError {
    Queue(String),
    Video(String),
    Cancelled(String),
    ToolValidation(String),
    Io(std::io::Error),
    Ffmpeg(String),
    Chunking(String),
    Whisper(String),
    Transcript(String),
    Subtitle(String),
}

impl fmt::Display for ProcessingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Queue(message) => write!(formatter, "queue processing failed: {message}"),
            Self::Video(message) => write!(formatter, "video processing failed: {message}"),
            Self::Cancelled(message) => write!(formatter, "processing cancelled: {message}"),
            Self::ToolValidation(message) => {
                write!(formatter, "processing tools are not ready: {message}")
            }
            Self::Io(error) => write!(formatter, "processing file operation failed: {error}"),
            Self::Ffmpeg(message) => write!(formatter, "audio extraction failed: {message}"),
            Self::Chunking(message) => write!(formatter, "audio chunking failed: {message}"),
            Self::Whisper(message) => write!(formatter, "local transcription failed: {message}"),
            Self::Transcript(message) => {
                write!(formatter, "transcript persistence failed: {message}")
            }
            Self::Subtitle(message) => write!(formatter, "subtitle export failed: {message}"),
        }
    }
}

impl std::error::Error for ProcessingError {}

impl From<std::io::Error> for ProcessingError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub type ProcessingResult<T> = Result<T, ProcessingError>;

static CANCELLED_JOB_IDS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn cancelled_job_ids() -> &'static Mutex<HashSet<String>> {
    CANCELLED_JOB_IDS.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn request_processing_job_cancellation(job_id: &str) {
    let mut cancelled = cancelled_job_ids()
        .lock()
        .expect("processing cancellation mutex poisoned");
    cancelled.insert(job_id.to_string());
}

fn clear_processing_job_cancellation(job_id: &str) {
    let mut cancelled = cancelled_job_ids()
        .lock()
        .expect("processing cancellation mutex poisoned");
    cancelled.remove(job_id);
}

fn cancellation_requested(job_id: &str) -> bool {
    let cancelled = cancelled_job_ids()
        .lock()
        .expect("processing cancellation mutex poisoned");
    cancelled.contains(job_id)
}

pub fn process_processing_job(
    database_path: impl AsRef<Path>,
    library_root: impl AsRef<Path>,
    job_id: &str,
    tools: &ProcessingTools,
    config: ProcessingConfig,
) -> ProcessingResult<ProcessingJob> {
    let database_path = database_path.as_ref();
    let library_root = library_root.as_ref();
    let log_path = job_log_path(library_root, job_id);
    clear_processing_job_cancellation(job_id);
    reset_log(&log_path)?;

    let result = run_processing_job(
        database_path,
        library_root,
        job_id,
        tools,
        config,
        &log_path,
    );

    match result {
        Ok(job) => {
            clear_processing_job_cancellation(job_id);
            Ok(job)
        }
        Err(ProcessingError::Cancelled(message)) => {
            let _ = append_log(&log_path, &format!("CANCELLED: {message}"));
            clear_processing_job_cancellation(job_id);

            if let Ok(job) = load_processing_job(database_path, job_id) {
                let _ = transition_processing_job(
                    database_path,
                    job_id,
                    JobStatus::Cancelled,
                    None,
                );
                return Ok(ProcessingJob {
                    status: JobStatus::Cancelled,
                    current_step: "Cancelled".to_string(),
                    progress_percent: 0,
                    ..job
                });
            }

            Err(ProcessingError::Cancelled(message))
        }
        Err(error) => {
            let message = error.to_string();
            let _ = append_log(&log_path, &format!("FAILED: {message}"));
            clear_processing_job_cancellation(job_id);

            if let Ok(job) = load_processing_job(database_path, job_id) {
                let _ = update_video_status(database_path, &job.video_id, FAILED_STATUS);
                let _ = transition_processing_job(
                    database_path,
                    job_id,
                    JobStatus::Failed,
                    Some(message.clone()),
                );
            }

            Err(error)
        }
    }
}

pub fn read_job_log(library_root: impl AsRef<Path>, job_id: &str) -> ProcessingResult<String> {
    let path = job_log_path(library_root, job_id);

    if !path.exists() {
        return Ok(String::new());
    }

    fs::read_to_string(path).map_err(Into::into)
}

pub fn job_log_path(library_root: impl AsRef<Path>, job_id: &str) -> PathBuf {
    library_root
        .as_ref()
        .join("logs")
        .join(format!("{job_id}.log"))
}

fn guard_cancellation(database_path: &Path, job_id: &str) -> ProcessingResult<()> {
    if cancellation_requested(job_id) {
        return Err(ProcessingError::Cancelled(format!(
            "job {job_id} cancellation requested",
        )));
    }

    match load_processing_job(database_path, job_id) {
        Ok(job) if job.status == JobStatus::Cancelled => Err(ProcessingError::Cancelled(
            format!("job {job_id} marked as cancelled"),
        )),
        Ok(_) => Ok(()),
        Err(_) => Err(ProcessingError::Cancelled(format!(
            "job {job_id} no longer exists",
        ))),
    }
}

fn run_processing_job(
    database_path: &Path,
    library_root: &Path,
    job_id: &str,
    tools: &ProcessingTools,
    config: ProcessingConfig,
    log_path: &Path,
) -> ProcessingResult<ProcessingJob> {
    validate_tools(tools)?;
    guard_cancellation(database_path, job_id)?;

    let job = load_processing_job(database_path, job_id)
        .map_err(|error| ProcessingError::Queue(error.to_string()))?;

    if job.status != JobStatus::Pending {
        append_log(
            log_path,
            &format!(
                "Job is {}, no processing run needed",
                format_job_status(job.status)
            ),
        )?;
        return Ok(job);
    }

    let video = load_video_by_id(database_path, &job.video_id)
        .map_err(|error| ProcessingError::Video(error.to_string()))?;
    let input_path = video_input_path(&video);
    if !input_path.is_file() {
        return Err(ProcessingError::Video(format!(
            "input video is missing: {}",
            input_path.display()
        )));
    }

    let artifact_dir = library_root
        .join("videos")
        .join(&job.video_id)
        .join("artifacts");
    let chunks_dir = artifact_dir.join("chunks");
    let audio_path = artifact_dir.join("audio.wav");

    append_log(log_path, &format!("Input video: {}", input_path.display()))?;
    append_log(
        log_path,
        &format!("Artifact folder: {}", artifact_dir.display()),
    )?;
    guard_cancellation(database_path, job_id)?;

    transition_processing_job(database_path, job_id, JobStatus::ExtractingAudio, None)
        .map_err(|error| ProcessingError::Queue(error.to_string()))?;
    update_video_status(database_path, &job.video_id, EXTRACTING_AUDIO_STATUS)
        .map_err(|error| ProcessingError::Video(error.to_string()))?;

    append_log(log_path, "Running FFmpeg audio extraction")?;
    let ffmpeg_output = extract_normalized_wav(&tools.ffmpeg_path, &input_path, &audio_path)
        .map_err(|error| ProcessingError::Ffmpeg(error.to_string()))?;
    append_output(log_path, "FFmpeg", &ffmpeg_output)?;
    guard_cancellation(database_path, job_id)?;

    update_processing_job_step(database_path, job_id, "Chunking audio", 35)
        .map_err(|error| ProcessingError::Queue(error.to_string()))?;
    append_log(log_path, "Creating audio chunks")?;
    let chunks = create_audio_chunks(
        &tools.ffmpeg_path,
        &audio_path,
        &chunks_dir,
        config.chunk_length_seconds,
        config.chunk_overlap_seconds,
    )
    .map_err(|error| ProcessingError::Chunking(error.to_string()))?;
    append_log(
        log_path,
        &format!("Created {} audio chunk(s)", chunks.len()),
    )?;
    guard_cancellation(database_path, job_id)?;

    transition_processing_job(database_path, job_id, JobStatus::Transcribing, None)
        .map_err(|error| ProcessingError::Queue(error.to_string()))?;
    update_video_status(database_path, &job.video_id, TRANSCRIBING_STATUS)
        .map_err(|error| ProcessingError::Video(error.to_string()))?;

    let raw_segments = transcribe_chunks(database_path, job_id, tools, &chunks, log_path)?;
    let persisted_segments =
        replace_transcript_segments(database_path, &job.video_id, &raw_segments)
            .map_err(|error| ProcessingError::Transcript(error.to_string()))?;
    append_log(
        log_path,
        &format!(
            "Persisted {} transcript segment(s)",
            persisted_segments.len()
        ),
    )?;

    let subtitle_files = write_subtitle_files(&artifact_dir, &persisted_segments)
        .map_err(|error| ProcessingError::Subtitle(error.to_string()))?;
    append_log(
        log_path,
        &format!(
            "Wrote subtitles: {}, {}",
            subtitle_files.srt_path.display(),
            subtitle_files.vtt_path.display()
        ),
    )?;
    guard_cancellation(database_path, job_id)?;

    cleanup_after_processing(config, &chunks_dir, log_path)?;
    guard_cancellation(database_path, job_id)?;
    update_video_status(database_path, &job.video_id, TRANSCRIPT_DRAFT_STATUS)
        .map_err(|error| ProcessingError::Video(error.to_string()))?;

    let job = transition_processing_job(database_path, job_id, JobStatus::WaitingReview, None)
        .map_err(|error| ProcessingError::Queue(error.to_string()))?;
    append_log(log_path, "Job moved to Waiting Review")?;

    Ok(job)
}

fn validate_tools(tools: &ProcessingTools) -> ProcessingResult<()> {
    if !tools.ffmpeg_path.is_file() {
        return Err(ProcessingError::ToolValidation(format!(
            "FFmpeg file is missing: {}",
            tools.ffmpeg_path.display()
        )));
    }

    if !tools.whisper_cpp_path.is_file() {
        return Err(ProcessingError::ToolValidation(format!(
            "whisper.cpp file is missing: {}",
            tools.whisper_cpp_path.display()
        )));
    }

    if !tools.model_path.is_file() {
        return Err(ProcessingError::ToolValidation(format!(
            "model file is missing: {}",
            tools.model_path.display()
        )));
    }

    Ok(())
}

fn transcribe_chunks(
    database_path: &Path,
    job_id: &str,
    tools: &ProcessingTools,
    chunks: &[AudioChunk],
    log_path: &Path,
) -> ProcessingResult<Vec<NewTranscriptSegment>> {
    let mut segments = Vec::new();

    for (chunk_position, chunk) in chunks.iter().enumerate() {
        guard_cancellation(database_path, job_id)?;
        let current_step = format!(
            "Transcribing chunk {} of {}",
            chunk_position + 1,
            chunks.len()
        );
        let progress = 50 + ((chunk_position as f64 / chunks.len() as f64) * 12.0).round() as u8;
        update_processing_job_step(database_path, job_id, &current_step, progress)
            .map_err(|error| ProcessingError::Queue(error.to_string()))?;
        append_log(log_path, &current_step)?;

        let (chunk_segments, output) =
            transcribe_audio(&tools.whisper_cpp_path, &tools.model_path, &chunk.path)
                .map_err(|error| ProcessingError::Whisper(error.to_string()))?;
        append_output(log_path, "whisper.cpp", &output)?;
        guard_cancellation(database_path, job_id)?;

        for segment in adjust_segments_for_chunk(chunk, &chunk_segments) {
            segments.push(NewTranscriptSegment {
                segment_index: segments.len() as u32,
                start_time_seconds: segment.start_time_seconds,
                end_time_seconds: segment.end_time_seconds,
                raw_text: segment.text,
            });
        }
    }

    Ok(segments)
}

fn adjust_segments_for_chunk(
    chunk: &AudioChunk,
    segments: &[WhisperSegment],
) -> Vec<WhisperSegment> {
    segments
        .iter()
        .map(|segment| WhisperSegment {
            start_time_seconds: chunk.source_start_seconds + segment.start_time_seconds,
            end_time_seconds: (chunk.source_start_seconds + segment.end_time_seconds)
                .min(chunk.source_end_seconds),
            text: segment.text.clone(),
        })
        .collect()
}

fn cleanup_after_processing(
    config: ProcessingConfig,
    chunks_dir: &Path,
    log_path: &Path,
) -> ProcessingResult<()> {
    if !config.cleanup_temp_files {
        append_log(log_path, "Temp cleanup disabled")?;
        return Ok(());
    }

    for entry in fs::read_dir(chunks_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.extension().and_then(|extension| extension.to_str()) == Some("srt") {
            fs::remove_file(path)?;
        }
    }

    append_log(log_path, "Temp cleanup completed")?;
    Ok(())
}

fn video_input_path(video: &crate::db::videos::VideoRecord) -> PathBuf {
    video
        .library_path
        .as_deref()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&video.source_path))
}

fn reset_log(path: &Path) -> ProcessingResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, "Processing log\n")?;
    Ok(())
}

fn append_log(path: &Path, message: &str) -> ProcessingResult<()> {
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
    writeln!(file, "{message}")?;
    Ok(())
}

fn append_output(path: &Path, label: &str, output: &str) -> ProcessingResult<()> {
    if output.trim().is_empty() {
        return Ok(());
    }

    append_log(path, &format!("{label} output:\n{output}"))
}

fn format_job_status(status: JobStatus) -> &'static str {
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let unique_suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-{name}-{unique_suffix}"
        ))
    }

    #[test]
    fn chunk_adjustment_offsets_timestamps_to_source_audio() {
        let chunk = AudioChunk {
            index: 1,
            path: PathBuf::from("chunk.wav"),
            source_start_seconds: 50.0,
            source_end_seconds: 60.0,
        };

        let adjusted = adjust_segments_for_chunk(
            &chunk,
            &[WhisperSegment {
                start_time_seconds: 1.0,
                end_time_seconds: 2.5,
                text: "Xin chao".to_string(),
            }],
        );

        assert_eq!(adjusted[0].start_time_seconds, 51.0);
        assert_eq!(adjusted[0].end_time_seconds, 52.5);
    }

    #[test]
    fn cleanup_removes_whisper_sidecar_srt_files_only() {
        let dir = temp_dir("cleanup");
        let chunks_dir = dir.join("chunks");
        let log_path = dir.join("job.log");
        fs::create_dir_all(&chunks_dir).expect("create chunks dir");
        let sidecar_srt = chunks_dir.join("chunk_0000.srt");
        let chunk_wav = chunks_dir.join("chunk_0000.wav");
        fs::write(&sidecar_srt, b"sidecar").expect("write sidecar");
        fs::write(&chunk_wav, b"wav").expect("write chunk");

        cleanup_after_processing(
            ProcessingConfig {
                chunk_length_seconds: 60,
                chunk_overlap_seconds: 10,
                cleanup_temp_files: true,
            },
            &chunks_dir,
            &log_path,
        )
        .expect("cleanup");

        assert!(!sidecar_srt.exists());
        assert!(chunk_wav.exists());
        assert!(fs::read_to_string(&log_path)
            .expect("read log")
            .contains("Temp cleanup completed"));

        fs::remove_dir_all(dir).expect("remove temp dir");
    }

    #[test]
    fn cancellation_registry_marks_and_clears_jobs() {
        request_processing_job_cancellation("job_123");
        assert!(cancellation_requested("job_123"));

        clear_processing_job_cancellation("job_123");
        assert!(!cancellation_requested("job_123"));
    }
}
