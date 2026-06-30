pub mod ai;
pub mod db;
pub mod export;
pub mod media;
pub mod process;
pub mod queue;
pub mod search;
pub mod secrets;
pub mod settings;
pub mod storage;
pub mod subtitles;
pub mod transcription;

use std::fs;
use std::path::{Path, PathBuf};

use ai::summarize_transcript;
use db::categories::{
    list_categories as list_database_categories, set_video_category, update_category_name,
    CategoryRecord,
};
use db::jobs::{
    create_processing_job as create_database_processing_job,
    list_processing_jobs as list_database_processing_jobs,
    load_processing_job as load_database_processing_job,
    transition_processing_job as transition_database_processing_job, JobStatus, ProcessingJob,
};
use db::notes::{list_recent_notes, load_video_note, save_video_note, VideoNote};
use db::summaries::{load_summary, save_summary, NewSummary, SummaryRecord};
use db::tags::{
    list_tags as list_database_tags, merge_tags, update_tag_name, upsert_ai_keywords,
    upsert_ai_tags, TagRecord,
};
use db::transcripts::{
    approved_transcript_text, list_transcript_segments, save_reviewed_transcript_segments,
    transcript_has_saved_review, ReviewedTranscriptSegmentInput, TranscriptSegment,
};
use db::videos::{
    delete_video as delete_database_video,
    discover_video_folder as discover_database_video_folder,
    import_copied_video as insert_copied_video, import_linked_video as insert_linked_video,
    import_video_folder as import_database_video_folder, list_videos as list_database_videos,
    load_video_by_id as load_database_video_by_id,
    update_video_metadata as update_database_video_metadata,
    update_video_status as update_database_video_status, FolderDiscovery, FolderImportSummary, VideoRecord,
    FAILED_STATUS, TRANSCRIPT_APPROVED_STATUS, COMPLETED_STATUS, SUMMARIZING_STATUS,
};
use export::export_bundle;
use queue::processor::{
    job_log_path, process_processing_job as run_processing_job,
    read_job_log, request_processing_job_cancellation, ProcessingConfig, ProcessingTools,
};
use search::search_library as search_database_library;
use secrets::{ApiKeyStatus, ApiKeyUpdate, FileSecretStore, SecretProvider, SecretStore};
use serde::{Deserialize, Serialize};
use settings::app::{
    bundled_processing_tools, bundled_processing_tools_from_project_dir,
    load_app_settings as load_settings_file, save_app_settings as save_settings_file,
    validate_processing_settings_with_bundled_tools, AppLanguage, AppSettings,
    BundledProcessingTools, DefaultProvider, SettingsValidation, StorageMode, ToolSetupMode,
};
use storage::library::{initialize_library_folder as prepare_library_folder, LibraryFolders};
use tauri::Manager;

pub const APP_DISPLAY_NAME: &str = "Personal Video Knowledge Library";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFolderSummary {
    pub root: String,
    pub database: String,
    pub videos: String,
    pub exports: String,
    pub models: String,
    pub whisper_models: String,
    pub temp: String,
    pub logs: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySettingsSummary {
    pub library_folder: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsSummary {
    pub library_folder: Option<String>,
    pub ffmpeg_path: Option<String>,
    pub ffmpeg_setup_mode: ToolSetupMode,
    pub whisper_cpp_path: Option<String>,
    pub model_path: Option<String>,
    pub whisper_cpp_setup_mode: ToolSetupMode,
    pub model_setup_mode: ToolSetupMode,
    pub default_provider: DefaultProvider,
    pub allow_cloud_summarization: bool,
    pub storage_mode: StorageMode,
    pub app_language: AppLanguage,
    pub cleanup_temp_files: bool,
    pub chunk_length_seconds: u32,
    pub chunk_overlap_seconds: u32,
    pub api_keys: ApiKeyStatusSummary,
    pub validation: SettingsValidation,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyStatusSummary {
    pub openai_configured: bool,
    pub gemini_configured: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsInput {
    pub library_folder: Option<String>,
    pub ffmpeg_path: Option<String>,
    pub ffmpeg_setup_mode: ToolSetupMode,
    pub whisper_cpp_path: Option<String>,
    pub model_path: Option<String>,
    pub whisper_cpp_setup_mode: ToolSetupMode,
    pub model_setup_mode: ToolSetupMode,
    pub default_provider: DefaultProvider,
    pub allow_cloud_summarization: bool,
    pub storage_mode: StorageMode,
    pub app_language: AppLanguage,
    pub cleanup_temp_files: bool,
    pub chunk_length_seconds: u32,
    pub chunk_overlap_seconds: u32,
    pub api_keys: Option<ApiKeyInput>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyInput {
    pub openai: Option<String>,
    pub gemini: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ImportStorageMode {
    Linked,
    Copied,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueueTransitionInput {
    job_id: String,
    next_status: JobStatus,
    error_message: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EnqueueProcessingInput {
    video_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProcessProcessingInput {
    job_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReadProcessingLogInput {
    job_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VideoMetadataInput {
    video_id: String,
    title: String,
    description: Option<String>,
    tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TranscriptReviewSegmentInput {
    id: i64,
    reviewed_text: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveTranscriptReviewInput {
    video_id: String,
    segments: Vec<TranscriptReviewSegmentInput>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VideoIdInput {
    video_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportVideoInput {
    video_id: String,
    destination_path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchInput {
    query: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveNoteInput {
    video_id: String,
    markdown: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateCategoryInput {
    category_id: i64,
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateTagInput {
    tag_id: i64,
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MergeTagInput {
    source_tag_id: i64,
    target_tag_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetVideoCategoryInput {
    video_id: String,
    category_id: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VideoDetail {
    video: VideoRecord,
    transcript_segments: Vec<TranscriptSegment>,
    summary: Option<SummaryRecord>,
    note: VideoNote,
}

#[tauri::command]
fn initialize_library_folder(
    app: tauri::AppHandle,
    path: String,
) -> Result<LibraryFolderSummary, String> {
    let library_path = PathBuf::from(path);
    let folders = prepare_library_folder(&library_path).map_err(|error| error.to_string())?;
    let settings_path = settings_file_path(&app)?;
    let mut settings = load_settings_file(&settings_path).map_err(|error| error.to_string())?;
    settings.library_folder = Some(library_path);

    save_settings_file(&settings_path, &settings).map_err(|error| error.to_string())?;

    Ok(folders.into())
}

#[tauri::command]
fn load_library_settings(app: tauri::AppHandle) -> Result<Option<LibrarySettingsSummary>, String> {
    load_settings_file(settings_file_path(&app)?)
        .map(|settings| settings.library_folder.map(LibrarySettingsSummary::from))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn load_app_settings(app: tauri::AppHandle) -> Result<AppSettingsSummary, String> {
    let bundled_tools = bundled_processing_tools_for_app(&app);
    let secret_store = FileSecretStore::from_path(secrets_file_path(&app)?);

    load_settings_file(settings_file_path(&app)?)
        .map(|settings| {
            AppSettingsSummary::from_settings(
                settings,
                secret_store.status(),
                bundled_tools.as_ref(),
            )
        })
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn save_app_settings(
    app: tauri::AppHandle,
    input: AppSettingsInput,
) -> Result<AppSettingsSummary, String> {
    let settings_path = settings_file_path(&app)?;
    let mut existing = load_settings_file(&settings_path).map_err(|error| error.to_string())?;

    existing.library_folder =
        normalize_optional_path(input.library_folder).or(existing.library_folder);
    existing.ffmpeg_path = normalize_optional_path(input.ffmpeg_path);
    existing.ffmpeg_setup_mode = input.ffmpeg_setup_mode;
    existing.whisper_cpp_path = normalize_optional_path(input.whisper_cpp_path);
    existing.model_path = normalize_optional_path(input.model_path);
    existing.whisper_cpp_setup_mode = input.whisper_cpp_setup_mode;
    existing.model_setup_mode = input.model_setup_mode;
    existing.default_provider = input.default_provider;
    existing.allow_cloud_summarization = input.allow_cloud_summarization;
    existing.storage_mode = input.storage_mode;
    existing.app_language = input.app_language;
    existing.cleanup_temp_files = input.cleanup_temp_files;
    existing.chunk_length_seconds = input.chunk_length_seconds;
    existing.chunk_overlap_seconds = input.chunk_overlap_seconds;

    let key_status = save_api_key_inputs(&app, input.api_keys);
    save_settings_file(&settings_path, &existing).map_err(|error| error.to_string())?;

    let bundled_tools = bundled_processing_tools_for_app(&app);

    Ok(AppSettingsSummary::from_settings(
        existing,
        key_status,
        bundled_tools.as_ref(),
    ))
}

#[tauri::command]
fn load_video_detail(app: tauri::AppHandle, input: VideoIdInput) -> Result<VideoDetail, String> {
    load_video_detail_by_id(&app, &input.video_id)
}

fn load_video_detail_by_id(app: &tauri::AppHandle, video_id: &str) -> Result<VideoDetail, String> {
    let database_path = library_database_path(&app)?;
    Ok(VideoDetail {
        video: load_database_video_by_id(&database_path, video_id)
            .map_err(|error| error.to_string())?,
        transcript_segments: list_transcript_segments(&database_path, video_id)
            .map_err(|error| error.to_string())?,
        summary: load_summary(&database_path, video_id).map_err(|error| error.to_string())?,
        note: load_video_note(&database_path, video_id).map_err(|error| error.to_string())?,
    })
}

#[tauri::command]
fn save_transcript_review(
    app: tauri::AppHandle,
    input: SaveTranscriptReviewInput,
) -> Result<Vec<TranscriptSegment>, String> {
    let reviewed_segments = input
        .segments
        .into_iter()
        .map(|segment| ReviewedTranscriptSegmentInput {
            id: segment.id,
            reviewed_text: segment.reviewed_text,
        })
        .collect::<Vec<_>>();
    save_reviewed_transcript_segments(
        library_database_path(&app)?,
        &input.video_id,
        &reviewed_segments,
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn approve_transcript(app: tauri::AppHandle, input: VideoIdInput) -> Result<VideoRecord, String> {
    let database_path = library_database_path(&app)?;
    if !transcript_has_saved_review(&database_path, &input.video_id)
        .map_err(|error| error.to_string())?
    {
        return Err("Save the reviewed transcript before approval".to_string());
    }

    let _ = transition_job_for_video(&database_path, &input.video_id, JobStatus::TranscriptApproved);
    update_database_video_status(&database_path, &input.video_id, TRANSCRIPT_APPROVED_STATUS)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn generate_video_summary(
    app: tauri::AppHandle,
    input: VideoIdInput,
) -> Result<VideoDetail, String> {
    let app_handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        generate_video_summary_blocking(&app_handle, input)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn generate_video_summary_blocking(
    app: &tauri::AppHandle,
    input: VideoIdInput,
) -> Result<VideoDetail, String> {
    let settings = load_settings_file(settings_file_path(&app)?).map_err(|error| error.to_string())?;
    if !settings.allow_cloud_summarization {
        return Err("Cloud summarization is disabled in Settings".to_string());
    }
    if matches!(settings.default_provider, DefaultProvider::Unset) {
        return Err("Choose an AI provider before summarizing".to_string());
    }

    let database_path = library_database_path(&app)?;
    let video = load_database_video_by_id(&database_path, &input.video_id)
        .map_err(|error| error.to_string())?;
    if video.status != TRANSCRIPT_APPROVED_STATUS {
        return Err("Transcript must be approved before summarizing".to_string());
    }

    let transcript = approved_transcript_text(&database_path, &input.video_id)
        .map_err(|error| error.to_string())?;
    let api_key = load_api_key_for_provider(&app, settings.default_provider)?;

    let _ = transition_job_for_video(&database_path, &input.video_id, JobStatus::Summarizing);
    let _ = update_database_video_status(&database_path, &input.video_id, SUMMARIZING_STATUS);

    let (summary_output, model, prompt_version) = summarize_transcript(
        settings.default_provider,
        &api_key,
        &video.title,
        &transcript,
    )
    .map_err(|error| {
        restore_summary_ready_state(&database_path, &input.video_id);
        error
    })?;

    save_summary(
        &database_path,
        &input.video_id,
        &NewSummary {
            title_suggestion: Some(summary_output.title_suggestion.clone()),
            description_suggestion: Some(summary_output.description_suggestion.clone()),
            short_summary: summary_output.short_summary.clone(),
            detailed_summary: summary_output.detailed_summary.clone(),
            key_points: summary_output.key_points.clone(),
            chapters: summary_output.chapters.clone(),
            provider: match settings.default_provider {
                DefaultProvider::Openai => "openai".to_string(),
                DefaultProvider::Gemini => "gemini".to_string(),
                DefaultProvider::Unset => "unset".to_string(),
            },
            model,
            prompt_version,
        },
    )
    .map_err(|error| {
        restore_summary_ready_state(&database_path, &input.video_id);
        error.to_string()
    })?;
    upsert_ai_tags(&database_path, &input.video_id, &summary_output.tags)
        .map_err(|error| {
            restore_summary_ready_state(&database_path, &input.video_id);
            error.to_string()
        })?;
    upsert_ai_keywords(&database_path, &input.video_id, &summary_output.keywords)
        .map_err(|error| {
            restore_summary_ready_state(&database_path, &input.video_id);
            error.to_string()
        })?;
    let category_id = {
        let connection = db::migrations::create_empty_library_database(&database_path)
            .map_err(|error| error.to_string())?;
        db::categories::find_category_id_by_name(&connection, &summary_output.category)
            .map_err(|error| error.to_string())?
    };
    set_video_category(&database_path, &input.video_id, category_id).map_err(|error| {
        restore_summary_ready_state(&database_path, &input.video_id);
        error.to_string()
    })?;
    let _ = transition_job_for_video(&database_path, &input.video_id, JobStatus::Completed);
    update_database_video_status(&database_path, &input.video_id, COMPLETED_STATUS)
        .map_err(|error| error.to_string())?;

    load_video_detail_by_id(app, &input.video_id)
}

#[tauri::command]
fn search_library(app: tauri::AppHandle, input: SearchInput) -> Result<Vec<search::SearchResult>, String> {
    search_database_library(library_database_path(&app)?, &input.query).map_err(|error| error.to_string())
}

#[tauri::command]
fn save_video_note_command(
    app: tauri::AppHandle,
    input: SaveNoteInput,
) -> Result<VideoNote, String> {
    save_video_note(library_database_path(&app)?, &input.video_id, &input.markdown)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn list_recent_video_notes(app: tauri::AppHandle) -> Result<Vec<VideoNote>, String> {
    list_recent_notes(library_database_path(&app)?, 6).map_err(|error| error.to_string())
}

#[tauri::command]
fn list_categories(app: tauri::AppHandle) -> Result<Vec<CategoryRecord>, String> {
    list_database_categories(library_database_path(&app)?).map_err(|error| error.to_string())
}

#[tauri::command]
fn update_category(app: tauri::AppHandle, input: UpdateCategoryInput) -> Result<CategoryRecord, String> {
    update_category_name(library_database_path(&app)?, input.category_id, &input.name)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn list_tags(app: tauri::AppHandle) -> Result<Vec<TagRecord>, String> {
    list_database_tags(library_database_path(&app)?).map_err(|error| error.to_string())
}

#[tauri::command]
fn update_tag(app: tauri::AppHandle, input: UpdateTagInput) -> Result<TagRecord, String> {
    update_tag_name(library_database_path(&app)?, input.tag_id, &input.name)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn merge_tag(app: tauri::AppHandle, input: MergeTagInput) -> Result<TagRecord, String> {
    merge_tags(
        library_database_path(&app)?,
        input.source_tag_id,
        input.target_tag_id,
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn set_video_category_command(
    app: tauri::AppHandle,
    input: SetVideoCategoryInput,
) -> Result<(), String> {
    set_video_category(library_database_path(&app)?, &input.video_id, input.category_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn export_video_artifacts(
    app: tauri::AppHandle,
    input: ExportVideoInput,
) -> Result<(), String> {
    let library_root = library_root_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        export_bundle(
            library_root.join("database.sqlite"),
            &library_root,
            &input.video_id,
            PathBuf::from(input.destination_path),
        )
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn import_linked_video(app: tauri::AppHandle, path: String) -> Result<VideoRecord, String> {
    insert_linked_video(library_database_path(&app)?, PathBuf::from(path))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn import_video(
    app: tauri::AppHandle,
    path: String,
    storage_mode: ImportStorageMode,
) -> Result<VideoRecord, String> {
    let source_path = PathBuf::from(path);

    match storage_mode {
        ImportStorageMode::Linked => insert_linked_video(library_database_path(&app)?, source_path)
            .map_err(|error| error.to_string()),
        ImportStorageMode::Copied => {
            let library_root = library_root_path(&app)?;
            insert_copied_video(
                library_root.join("database.sqlite"),
                library_root,
                source_path,
            )
            .map_err(|error| error.to_string())
        }
    }
}

#[tauri::command]
fn discover_video_folder(path: String) -> Result<FolderDiscovery, String> {
    discover_database_video_folder(PathBuf::from(path)).map_err(|error| error.to_string())
}

#[tauri::command]
fn import_video_folder(
    app: tauri::AppHandle,
    path: String,
    storage_mode: ImportStorageMode,
) -> Result<FolderImportSummary, String> {
    let library_root = library_root_path(&app)?;
    let storage_mode = match storage_mode {
        ImportStorageMode::Linked => db::videos::LINKED_STORAGE_MODE,
        ImportStorageMode::Copied => db::videos::COPIED_STORAGE_MODE,
    };

    import_database_video_folder(
        library_root.join("database.sqlite"),
        &library_root,
        PathBuf::from(path),
        storage_mode,
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn update_video_metadata(
    app: tauri::AppHandle,
    input: VideoMetadataInput,
) -> Result<VideoRecord, String> {
    update_database_video_metadata(
        library_database_path(&app)?,
        &input.video_id,
        &input.title,
        input.description.as_deref(),
        &input.tags,
    )
    .map_err(|error| error.to_string())
}

#[tauri::command]
fn list_library_videos(app: tauri::AppHandle) -> Result<Vec<VideoRecord>, String> {
    list_database_videos(library_database_path(&app)?).map_err(|error| error.to_string())
}

#[tauri::command]
fn delete_library_video(app: tauri::AppHandle, input: VideoIdInput) -> Result<VideoRecord, String> {
    let database_path = library_database_path(&app)?;
    let library_root = library_root_path(&app)?;
    let jobs = list_database_processing_jobs(&database_path).map_err(|error| error.to_string())?;
    for job in jobs
        .iter()
        .filter(|job| job.video_id == input.video_id)
        .filter(|job| !matches!(job.status, JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled))
    {
        request_processing_job_cancellation(&job.id);
        let _ = transition_database_processing_job(&database_path, &job.id, JobStatus::Cancelled, None);
    }
    let deleted = delete_database_video(&database_path, &input.video_id)
        .map_err(|error| error.to_string())?;

    let video_folder = library_root.join("videos").join(&input.video_id);
    if video_folder.exists() {
        fs::remove_dir_all(&video_folder).map_err(|error| error.to_string())?;
    }

    for job in jobs.into_iter().filter(|job| job.video_id == input.video_id) {
        let log_path = job_log_path(&library_root, &job.id);
        if log_path.exists() {
            fs::remove_file(log_path).map_err(|error| error.to_string())?;
        }
    }

    Ok(deleted)
}

#[tauri::command]
fn list_processing_jobs(app: tauri::AppHandle) -> Result<Vec<ProcessingJob>, String> {
    list_database_processing_jobs(library_database_path(&app)?).map_err(|error| error.to_string())
}

#[tauri::command]
fn enqueue_processing_job(
    app: tauri::AppHandle,
    input: EnqueueProcessingInput,
) -> Result<ProcessingJob, String> {
    create_database_processing_job(library_database_path(&app)?, &input.video_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn process_processing_job(
    app: tauri::AppHandle,
    input: ProcessProcessingInput,
) -> Result<ProcessingJob, String> {
    let settings_path = settings_file_path(&app)?;
    let settings = load_settings_file(&settings_path).map_err(|error| error.to_string())?;
    let bundled_tools = bundled_processing_tools_for_app(&app);
    let validation =
        validate_processing_settings_with_bundled_tools(&settings, bundled_tools.as_ref());
    let library_root = library_root_path(&app)?;
    let database_path = library_root.join("database.sqlite");

    if !validation.can_process {
        let message = validation.errors.join("; ");
        mark_processing_job_failed(&database_path, &library_root, &input.job_id, &message);
        return Err(message);
    }

    let tools = effective_processing_tools(&settings, bundled_tools.as_ref()).map_err(|error| {
        mark_processing_job_failed(&database_path, &library_root, &input.job_id, &error);
        error
    })?;
    let config = ProcessingConfig {
        chunk_length_seconds: settings.chunk_length_seconds,
        chunk_overlap_seconds: settings.chunk_overlap_seconds,
        cleanup_temp_files: settings.cleanup_temp_files,
    };
    let job_id = input.job_id;

    tauri::async_runtime::spawn_blocking(move || {
        run_processing_job(&database_path, &library_root, &job_id, &tools, config)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn read_processing_log(
    app: tauri::AppHandle,
    input: ReadProcessingLogInput,
) -> Result<String, String> {
    read_job_log(library_root_path(&app)?, &input.job_id).map_err(|error| error.to_string())
}

#[tauri::command]
fn transition_processing_job(
    app: tauri::AppHandle,
    input: QueueTransitionInput,
) -> Result<ProcessingJob, String> {
    transition_database_processing_job(
        library_database_path(&app)?,
        &input.job_id,
        input.next_status,
        input.error_message,
    )
    .map_err(|error| error.to_string())
}

fn secrets_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app_config_root_path(app)?.join("secrets.json"))
}

fn settings_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app_config_root_path(app)?.join("settings.json"))
}

fn app_config_root_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    if let Ok(path) = app.path().app_config_dir() {
        return Ok(path);
    }

    if let Ok(path) = app.path().app_data_dir() {
        return Ok(path);
    }

    std::env::current_dir()
        .map(|path| path.join(".tauri-local-state"))
        .map_err(|error| error.to_string())
}

fn library_database_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(library_root_path(app)?.join("database.sqlite"))
}

fn library_root_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let settings =
        load_settings_file(settings_file_path(app)?).map_err(|error| error.to_string())?;
    settings
        .library_folder
        .ok_or_else(|| "Choose a library folder before importing videos".to_string())
}

impl From<LibraryFolders> for LibraryFolderSummary {
    fn from(folders: LibraryFolders) -> Self {
        Self {
            root: display_path(folders.root),
            database: display_path(folders.database),
            videos: display_path(folders.videos),
            exports: display_path(folders.exports),
            models: display_path(folders.models),
            whisper_models: display_path(folders.whisper_models),
            temp: display_path(folders.temp),
            logs: display_path(folders.logs),
        }
    }
}

impl From<PathBuf> for LibrarySettingsSummary {
    fn from(library_folder: PathBuf) -> Self {
        Self {
            library_folder: display_path(library_folder),
        }
    }
}

fn display_path(path: PathBuf) -> String {
    path.display().to_string()
}

impl AppSettingsSummary {
    fn from_settings(
        settings: AppSettings,
        api_key_status: ApiKeyStatus,
        bundled_tools: Option<&BundledProcessingTools>,
    ) -> Self {
        Self {
            library_folder: settings.library_folder.clone().map(display_path),
            ffmpeg_path: settings.ffmpeg_path.clone().map(display_path),
            ffmpeg_setup_mode: settings.ffmpeg_setup_mode,
            whisper_cpp_path: settings.whisper_cpp_path.clone().map(display_path),
            model_path: settings.model_path.clone().map(display_path),
            whisper_cpp_setup_mode: settings.whisper_cpp_setup_mode,
            model_setup_mode: settings.model_setup_mode,
            default_provider: settings.default_provider,
            allow_cloud_summarization: settings.allow_cloud_summarization,
            storage_mode: settings.storage_mode,
            app_language: settings.app_language,
            cleanup_temp_files: settings.cleanup_temp_files,
            chunk_length_seconds: settings.chunk_length_seconds,
            chunk_overlap_seconds: settings.chunk_overlap_seconds,
            api_keys: api_key_status.into(),
            validation: validate_processing_settings_with_bundled_tools(&settings, bundled_tools),
        }
    }
}

fn bundled_processing_tools_for_app(app: &tauri::AppHandle) -> Option<BundledProcessingTools> {
    let release_tools = app.path().resource_dir().ok().map(bundled_processing_tools);

    let dev_tools =
        bundled_processing_tools_from_project_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")));

    match release_tools {
        Some(tools) if bundled_tools_have_any_file(&tools) => Some(tools),
        _ => Some(dev_tools),
    }
}

fn bundled_tools_have_any_file(tools: &BundledProcessingTools) -> bool {
    tools.ffmpeg_path.is_file() || tools.whisper_cpp_path.is_file() || tools.model_path.is_file()
}

fn effective_processing_tools(
    settings: &AppSettings,
    bundled_tools: Option<&BundledProcessingTools>,
) -> Result<ProcessingTools, String> {
    Ok(ProcessingTools {
        ffmpeg_path: effective_tool_path(
            settings.ffmpeg_setup_mode,
            &settings.ffmpeg_path,
            bundled_tools.map(|tools| tools.ffmpeg_path.as_path()),
            "FFmpeg",
        )?,
        whisper_cpp_path: effective_tool_path(
            settings.whisper_cpp_setup_mode,
            &settings.whisper_cpp_path,
            bundled_tools.map(|tools| tools.whisper_cpp_path.as_path()),
            "whisper.cpp",
        )?,
        model_path: effective_tool_path(
            settings.model_setup_mode,
            &settings.model_path,
            bundled_tools.map(|tools| tools.model_path.as_path()),
            "Model",
        )?,
    })
}

fn effective_tool_path(
    setup_mode: ToolSetupMode,
    chosen_path: &Option<PathBuf>,
    bundled_path: Option<&Path>,
    label: &str,
) -> Result<PathBuf, String> {
    match setup_mode {
        ToolSetupMode::Choose => chosen_path
            .clone()
            .filter(|path| path.is_file())
            .ok_or_else(|| format!("{label} path must point to an existing file")),
        ToolSetupMode::Download => Err(format!("Download {label} before processing")),
        ToolSetupMode::Bundled => bundled_path
            .map(Path::to_path_buf)
            .filter(|path| path.is_file())
            .ok_or_else(|| format!("Bundled {label} file is missing from app resources")),
    }
}

fn mark_processing_job_failed(
    database_path: &Path,
    library_root: &Path,
    job_id: &str,
    message: &str,
) {
    let log_path = job_log_path(library_root, job_id);

    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let _ = fs::write(&log_path, format!("Processing log\nFAILED: {message}\n"));

    if let Ok(job) = load_database_processing_job(database_path, job_id) {
        let _ = update_database_video_status(database_path, &job.video_id, FAILED_STATUS);
        let _ = transition_database_processing_job(
            database_path,
            job_id,
            JobStatus::Failed,
            Some(message.to_string()),
        );
    }
}

impl From<ApiKeyStatus> for ApiKeyStatusSummary {
    fn from(status: ApiKeyStatus) -> Self {
        Self {
            openai_configured: status.openai_configured,
            gemini_configured: status.gemini_configured,
        }
    }
}

fn normalize_optional_path(path: Option<String>) -> Option<PathBuf> {
    path.and_then(|path| {
        let trimmed = path.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(PathBuf::from(trimmed))
        }
    })
}

fn save_api_key_inputs(app: &tauri::AppHandle, input: Option<ApiKeyInput>) -> ApiKeyStatus {
    let mut store = FileSecretStore::from_path(
        secrets_file_path(app)
            .unwrap_or_else(|_| std::env::current_dir().unwrap_or_default().join("secrets.json")),
    );

    if let Some(input) = input {
        if let Some(secret) = input.openai {
            store.save_api_key(ApiKeyUpdate {
                provider: SecretProvider::Openai,
                secret,
            });
        }

        if let Some(secret) = input.gemini {
            store.save_api_key(ApiKeyUpdate {
                provider: SecretProvider::Gemini,
                secret,
            });
        }
    }

    store.status()
}

fn load_api_key_for_provider(
    app: &tauri::AppHandle,
    provider: DefaultProvider,
) -> Result<String, String> {
    let store = FileSecretStore::from_path(secrets_file_path(app)?);
    let secret = match provider {
        DefaultProvider::Openai => store
            .load_api_key(SecretProvider::Openai)
            .or_else(|| std::env::var("OPENAI_API_KEY").ok()),
        DefaultProvider::Gemini => store
            .load_api_key(SecretProvider::Gemini)
            .or_else(|| std::env::var("GEMINI_API_KEY").ok()),
        DefaultProvider::Unset => None,
    };

    secret.ok_or_else(|| "API key is not configured for the selected provider".to_string())
}

fn transition_job_for_video(
    database_path: &Path,
    video_id: &str,
    next_status: JobStatus,
) -> Result<(), String> {
    let jobs = list_database_processing_jobs(database_path).map_err(|error| error.to_string())?;
    if let Some(job) = jobs.into_iter().find(|job| job.video_id == video_id) {
        transition_database_processing_job(database_path, &job.id, next_status, None)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn restore_summary_ready_state(database_path: &Path, video_id: &str) {
    let _ = transition_job_for_video(database_path, video_id, JobStatus::TranscriptApproved);
    let _ = update_database_video_status(database_path, video_id, TRANSCRIPT_APPROVED_STATUS);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            initialize_library_folder,
            load_library_settings,
            load_app_settings,
            save_app_settings,
            import_linked_video,
            import_video,
            discover_video_folder,
            import_video_folder,
            update_video_metadata,
            list_library_videos,
            delete_library_video,
            list_processing_jobs,
            enqueue_processing_job,
            process_processing_job,
            read_processing_log,
            transition_processing_job,
            load_video_detail,
            save_transcript_review,
            approve_transcript,
            generate_video_summary,
            search_library,
            save_video_note_command,
            list_recent_video_notes,
            list_categories,
            update_category,
            list_tags,
            update_tag,
            merge_tag,
            set_video_category_command,
            export_video_artifacts
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_display_name_matches_desktop_product() {
        assert_eq!(APP_DISPLAY_NAME, "Personal Video Knowledge Library");
    }
}
