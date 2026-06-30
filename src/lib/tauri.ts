import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

export interface LibraryFolderSummary {
  root: string;
  database: string;
  videos: string;
  exports: string;
  models: string;
  whisperModels: string;
  temp: string;
  logs: string;
}

export interface LibrarySettingsSummary {
  libraryFolder: string;
}

export type DefaultProvider = "unset" | "openai" | "gemini";
export type StorageMode = "link" | "copy";
export type ToolSetupMode = "choose" | "download" | "bundled";
export type AppLanguage = "english" | "vietnamese";

export interface SettingsValidation {
  ffmpegPathValid: boolean;
  whisperCppPathValid: boolean;
  modelPathValid: boolean;
  canProcess: boolean;
  errors: string[];
}

export interface ApiKeyStatusSummary {
  openaiConfigured: boolean;
  geminiConfigured: boolean;
}

export interface AppSettingsSummary {
  libraryFolder: string | null;
  ffmpegPath: string | null;
  ffmpegSetupMode: ToolSetupMode;
  whisperCppPath: string | null;
  modelPath: string | null;
  whisperCppSetupMode: ToolSetupMode;
  modelSetupMode: ToolSetupMode;
  defaultProvider: DefaultProvider;
  allowCloudSummarization: boolean;
  storageMode: StorageMode;
  appLanguage: AppLanguage;
  cleanupTempFiles: boolean;
  chunkLengthSeconds: number;
  chunkOverlapSeconds: number;
  apiKeys: ApiKeyStatusSummary;
  validation: SettingsValidation;
}

export interface AppSettingsInput {
  libraryFolder?: string;
  ffmpegPath?: string;
  ffmpegSetupMode: ToolSetupMode;
  whisperCppPath?: string;
  modelPath?: string;
  whisperCppSetupMode: ToolSetupMode;
  modelSetupMode: ToolSetupMode;
  defaultProvider: DefaultProvider;
  allowCloudSummarization: boolean;
  storageMode: StorageMode;
  appLanguage: AppLanguage;
  cleanupTempFiles: boolean;
  chunkLengthSeconds: number;
  chunkOverlapSeconds: number;
  apiKeys?: {
    openai?: string;
    gemini?: string;
  };
}

export interface VideoSummary {
  id: string;
  title: string;
  description: string | null;
  tags: string[];
  sourcePath: string;
  libraryPath: string | null;
  storageMode: "linked" | "copied";
  status: string;
  importedAt: string;
}

export interface TranscriptSegment {
  id: number;
  videoId: string;
  segmentIndex: number;
  startTimeSeconds: number;
  endTimeSeconds: number;
  rawText: string;
  reviewedText: string | null;
  needsReview: boolean;
}

export interface ChapterRecord {
  title: string;
  startTimeSeconds: number;
  endTimeSeconds: number;
}

export interface SummaryRecord {
  videoId: string;
  titleSuggestion: string | null;
  descriptionSuggestion: string | null;
  shortSummary: string | null;
  detailedSummary: string | null;
  keyPoints: string[];
  chapters: ChapterRecord[];
  provider: string | null;
  model: string | null;
  promptVersion: string | null;
}

export interface VideoNote {
  videoId: string;
  markdown: string;
  updatedAt: string;
}

export interface VideoDetail {
  video: VideoSummary;
  transcriptSegments: TranscriptSegment[];
  summary: SummaryRecord | null;
  note: VideoNote;
}

export interface SearchResult {
  videoId: string;
  title: string;
  matchKind: string;
  snippet: string;
  timestampSeconds: number | null;
}

export interface CategoryRecord {
  id: number;
  name: string;
  videoCount: number;
}

export interface TagRecord {
  id: number;
  name: string;
  videoCount: number;
}

export interface ExportPaths {
  markdownPath: string;
  jsonPath: string;
  docxPath: string;
  srtPath: string;
  vttPath: string;
}

export type ImportStorageMode = VideoSummary["storageMode"];

export interface DiscoveredVideoFile {
  path: string;
  title: string;
}

export interface SkippedImportFile {
  path: string;
  reason: string;
}

export interface FolderDiscovery {
  supported: DiscoveredVideoFile[];
  skipped: SkippedImportFile[];
}

export interface FolderImportSummary {
  imported: VideoSummary[];
  skipped: SkippedImportFile[];
}

export type JobStatus =
  | "pending"
  | "extracting_audio"
  | "transcribing"
  | "waiting_review"
  | "transcript_approved"
  | "summarizing"
  | "completed"
  | "failed"
  | "cancelled";

export interface ProcessingJob {
  id: string;
  videoId: string;
  status: JobStatus;
  currentStep: string;
  progressPercent: number;
  errorMessage: string | null;
  attempts: number;
  updatedAt: string;
}

export function loadVideoDetail(videoId: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<VideoDetail>("load_video_detail", {
    input: { videoId },
  });
}

export function saveTranscriptReview(input: {
  videoId: string;
  segments: Array<{ id: number; reviewedText: string }>;
}) {
  if (!isTauriAvailable()) {
    return Promise.resolve([] satisfies TranscriptSegment[]);
  }

  return invoke<TranscriptSegment[]>("save_transcript_review", { input });
}

export function approveTranscript(videoId: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<VideoSummary>("approve_transcript", {
    input: { videoId },
  });
}

export function generateVideoSummary(videoId: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<VideoDetail>("generate_video_summary", {
    input: { videoId },
  });
}

export function searchLibrary(query: string) {
  if (!isTauriAvailable()) {
    return Promise.resolve([] satisfies SearchResult[]);
  }

  return invoke<SearchResult[]>("search_library", {
    input: { query },
  });
}

export function saveVideoNote(input: { videoId: string; markdown: string }) {
  if (!isTauriAvailable()) {
    return Promise.resolve({
      videoId: input.videoId,
      markdown: input.markdown,
      updatedAt: "",
    } satisfies VideoNote);
  }

  return invoke<VideoNote>("save_video_note_command", { input });
}

export function listRecentVideoNotes() {
  if (!isTauriAvailable()) {
    return Promise.resolve([] satisfies VideoNote[]);
  }

  return invoke<VideoNote[]>("list_recent_video_notes");
}

export function listCategories() {
  if (!isTauriAvailable()) {
    return Promise.resolve([] satisfies CategoryRecord[]);
  }

  return invoke<CategoryRecord[]>("list_categories");
}

export function updateCategory(categoryId: number, name: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<CategoryRecord>("update_category", {
    input: { categoryId, name },
  });
}

export function listTags() {
  if (!isTauriAvailable()) {
    return Promise.resolve([] satisfies TagRecord[]);
  }

  return invoke<TagRecord[]>("list_tags");
}

export function updateTag(tagId: number, name: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<TagRecord>("update_tag", {
    input: { tagId, name },
  });
}

export function mergeTag(sourceTagId: number, targetTagId: number) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<TagRecord>("merge_tag", {
    input: { sourceTagId, targetTagId },
  });
}

export function setVideoCategory(videoId: string, categoryId: number | null) {
  if (!isTauriAvailable()) {
    return Promise.resolve();
  }

  return invoke<void>("set_video_category_command", {
    input: { videoId, categoryId },
  });
}

export async function exportVideoArtifacts(videoId: string, suggestedName?: string) {
  if (!isTauriAvailable()) {
    throw new Error("Desktop runtime unavailable");
  }

  const destinationPath = await save({
    title: "Export Video Workspace",
    defaultPath: `${sanitizeExportName(suggestedName ?? videoId)}.zip`,
    filters: [{ name: "ZIP Archive", extensions: ["zip"] }],
  });

  if (!destinationPath) {
    return false;
  }

  await invoke("export_video_artifacts", {
    input: { videoId, destinationPath },
  });

  return true;
}

export async function chooseLibraryFolder() {
  if (!isTauriAvailable()) {
    return null;
  }

  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select library folder",
  });

  return typeof selected === "string" ? selected : null;
}

export async function chooseVideoFile() {
  if (!isTauriAvailable()) {
    return null;
  }

  const selected = await open({
    multiple: false,
    title: "Select video",
    filters: [
      {
        name: "Video",
        extensions: ["mp4", "mov", "mkv", "webm", "m4v", "avi"],
      },
    ],
  });

  return typeof selected === "string" ? selected : null;
}

export async function chooseVideoFolder() {
  if (!isTauriAvailable()) {
    return null;
  }

  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select video folder",
  });

  return typeof selected === "string" ? selected : null;
}

export async function chooseFfmpegFile() {
  return chooseToolFile("Select FFmpeg executable");
}

export async function chooseWhisperCppFile() {
  return chooseToolFile("Select whisper.cpp executable");
}

export async function chooseModelFile() {
  return chooseToolFile("Select whisper model", [
    {
      name: "Whisper model",
      extensions: ["bin"],
    },
  ]);
}

export function initializeLibraryFolder(path: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<LibraryFolderSummary>("initialize_library_folder", { path });
}

export function loadLibrarySettings() {
  if (!isTauriAvailable()) {
    return Promise.resolve(null);
  }

  return invoke<LibrarySettingsSummary | null>("load_library_settings");
}

export function loadAppSettings() {
  if (!isTauriAvailable()) {
    return Promise.resolve(defaultAppSettings());
  }

  return invoke<AppSettingsSummary>("load_app_settings");
}

export function saveAppSettings(settings: AppSettingsInput) {
  if (!isTauriAvailable()) {
    return Promise.resolve({
      ...defaultAppSettings(),
      ...settings,
      libraryFolder: settings.libraryFolder ?? null,
      ffmpegPath: settings.ffmpegPath || null,
      whisperCppPath: settings.whisperCppPath || null,
      modelPath: settings.modelPath || null,
      apiKeys: {
        openaiConfigured: Boolean(settings.apiKeys?.openai?.trim()),
        geminiConfigured: Boolean(settings.apiKeys?.gemini?.trim()),
      },
    });
  }

  return invoke<AppSettingsSummary>("save_app_settings", { input: settings });
}

export function importLinkedVideo(path: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<VideoSummary>("import_linked_video", { path });
}

export function importVideo(path: string, storageMode: ImportStorageMode) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<VideoSummary>("import_video", { path, storageMode });
}

export function discoverVideoFolder(path: string) {
  if (!isTauriAvailable()) {
    return Promise.resolve({ supported: [], skipped: [] } satisfies FolderDiscovery);
  }

  return invoke<FolderDiscovery>("discover_video_folder", { path });
}

export function importVideoFolder(path: string, storageMode: ImportStorageMode) {
  if (!isTauriAvailable()) {
    return Promise.resolve({ imported: [], skipped: [] } satisfies FolderImportSummary);
  }

  return invoke<FolderImportSummary>("import_video_folder", {
    path,
    storageMode,
  });
}

export function updateVideoMetadata(input: {
  videoId: string;
  title: string;
  description?: string;
  tags: string[];
}) {
  if (!isTauriAvailable()) {
    return Promise.resolve({
      id: input.videoId,
      title: input.title,
      description: input.description?.trim() || null,
      tags: input.tags,
      sourcePath: "",
      libraryPath: null,
      storageMode: "linked",
      status: "pending",
      importedAt: "",
    } satisfies VideoSummary);
  }

  return invoke<VideoSummary>("update_video_metadata", { input });
}

export function listLibraryVideos() {
  if (!isTauriAvailable()) {
    return Promise.resolve([] satisfies VideoSummary[]);
  }

  return invoke<VideoSummary[]>("list_library_videos");
}

export function deleteLibraryVideo(videoId: string) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<VideoSummary>("delete_library_video", {
    input: { videoId },
  });
}

export function listProcessingJobs() {
  if (!isTauriAvailable()) {
    return Promise.resolve([] satisfies ProcessingJob[]);
  }

  return invoke<ProcessingJob[]>("list_processing_jobs");
}

export function enqueueProcessingJob(videoId: string) {
  if (!isTauriAvailable()) {
    return Promise.resolve({
      id: `job_${videoId}`,
      videoId,
      status: "pending",
      currentStep: "Queued",
      progressPercent: 0,
      errorMessage: null,
      attempts: 0,
      updatedAt: "",
    } satisfies ProcessingJob);
  }

  return invoke<ProcessingJob>("enqueue_processing_job", {
    input: { videoId },
  });
}

export function processProcessingJob(jobId: string) {
  if (!isTauriAvailable()) {
    return Promise.resolve({
      id: jobId,
      videoId: "",
      status: "waiting_review",
      currentStep: "Waiting review",
      progressPercent: 65,
      errorMessage: null,
      attempts: 0,
      updatedAt: "",
    } satisfies ProcessingJob);
  }

  return invoke<ProcessingJob>("process_processing_job", {
    input: { jobId },
  });
}

export function readProcessingLog(jobId: string) {
  if (!isTauriAvailable()) {
    return Promise.resolve("");
  }

  return invoke<string>("read_processing_log", {
    input: { jobId },
  });
}

export function transitionProcessingJob(
  jobId: string,
  nextStatus: JobStatus,
  errorMessage?: string,
) {
  if (!isTauriAvailable()) {
    return Promise.reject(new Error("Desktop runtime unavailable"));
  }

  return invoke<ProcessingJob>("transition_processing_job", {
    input: { jobId, nextStatus, errorMessage },
  });
}

function isTauriAvailable() {
  return "__TAURI_INTERNALS__" in window;
}

function sanitizeExportName(value: string) {
  const normalized = value.trim().replace(/[<>:"/\\|?*\u0000-\u001F]+/g, "-");
  return normalized.length > 0 ? normalized : "video-export";
}

export function tauriErrorMessage(error: unknown, fallback: string) {
  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }

  if (typeof error === "string" && error.trim()) {
    return error;
  }

  if (
    typeof error === "object" &&
    error !== null &&
    "message" in error &&
    typeof error.message === "string" &&
    error.message.trim()
  ) {
    return error.message;
  }

  return fallback;
}

async function chooseToolFile(
  title: string,
  filters?: Array<{ name: string; extensions: string[] }>,
) {
  if (!isTauriAvailable()) {
    return null;
  }

  const selected = await open({
    filters,
    multiple: false,
    title,
  });

  return typeof selected === "string" ? selected : null;
}

function defaultAppSettings(): AppSettingsSummary {
  return {
    libraryFolder: null,
    ffmpegPath: null,
    ffmpegSetupMode: "bundled",
    whisperCppPath: null,
    modelPath: null,
    whisperCppSetupMode: "bundled",
    modelSetupMode: "bundled",
    defaultProvider: "unset",
    allowCloudSummarization: false,
    storageMode: "link",
    appLanguage: "english",
    cleanupTempFiles: true,
    chunkLengthSeconds: 600,
    chunkOverlapSeconds: 10,
    apiKeys: {
      openaiConfigured: false,
      geminiConfigured: false,
    },
    validation: {
      ffmpegPathValid: false,
      whisperCppPathValid: false,
      modelPathValid: false,
      canProcess: false,
      errors: [],
    },
  };
}
