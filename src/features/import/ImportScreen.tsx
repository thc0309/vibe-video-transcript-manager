import { useState } from "react";

import {
  chooseVideoFolder,
  chooseVideoFile,
  discoverVideoFolder,
  enqueueProcessingJob,
  importVideo,
  importVideoFolder,
  processProcessingJob,
  updateVideoMetadata,
  type FolderDiscovery,
  type FolderImportSummary,
  type ImportStorageMode,
  type AppLanguage,
  type ProcessingJob,
  type VideoSummary,
} from "../../lib/tauri";

export interface ImportApi {
  chooseVideoFile: () => Promise<string | null>;
  chooseVideoFolder: () => Promise<string | null>;
  discoverVideoFolder: (path: string) => Promise<FolderDiscovery>;
  importVideo: (path: string, storageMode: ImportStorageMode) => Promise<VideoSummary>;
  importVideoFolder: (
    path: string,
    storageMode: ImportStorageMode,
  ) => Promise<FolderImportSummary>;
  updateVideoMetadata: (input: {
    videoId: string;
    title: string;
    description?: string;
    tags: string[];
  }) => Promise<VideoSummary>;
  enqueueProcessingJob: (videoId: string) => Promise<ProcessingJob>;
  processProcessingJob: (jobId: string) => Promise<ProcessingJob>;
}

interface ImportScreenProps {
  api?: ImportApi;
  language?: AppLanguage;
}

const defaultApi: ImportApi = {
  chooseVideoFile,
  chooseVideoFolder,
  discoverVideoFolder,
  importVideo,
  importVideoFolder,
  updateVideoMetadata,
  enqueueProcessingJob,
  processProcessingJob,
};

export function ImportScreen({
  api = defaultApi,
  language = "english",
}: ImportScreenProps) {
  const isVietnamese = language === "vietnamese";
  const [selectedPath, setSelectedPath] = useState("");
  const [storageMode, setStorageMode] = useState<ImportStorageMode>("linked");
  const [importedVideos, setImportedVideos] = useState<VideoSummary[]>([]);
  const [selectedVideoId, setSelectedVideoId] = useState<string | null>(null);
  const [folderDiscovery, setFolderDiscovery] = useState<FolderDiscovery | null>(null);
  const [folderSummary, setFolderSummary] = useState<FolderImportSummary | null>(null);
  const [metadataTitle, setMetadataTitle] = useState("");
  const [metadataDescription, setMetadataDescription] = useState("");
  const [metadataTags, setMetadataTags] = useState("");
  const [queuedJobs, setQueuedJobs] = useState<Record<string, ProcessingJob>>({});
  const [status, setStatus] = useState(
    isVietnamese ? "Chưa chọn video" : "No video selected",
  );
  const [isBusy, setIsBusy] = useState(false);

  const importedVideo =
    importedVideos.find((video) => video.id === selectedVideoId) ?? null;
  const queuedJob = importedVideo ? queuedJobs[importedVideo.id] ?? null : null;

  function applyImportedVideo(video: VideoSummary | null) {
    setSelectedVideoId(video?.id ?? null);
    setMetadataTitle(video?.title ?? "");
    setMetadataDescription(video?.description ?? "");
    setMetadataTags(video?.tags.join(", ") ?? "");
  }

  function replaceImportedVideo(updatedVideo: VideoSummary) {
    setImportedVideos((current) =>
      current.map((video) => (video.id === updatedVideo.id ? updatedVideo : video)),
    );
    setFolderSummary((current) =>
      current
        ? {
            ...current,
            imported: current.imported.map((video) =>
              video.id === updatedVideo.id ? updatedVideo : video,
            ),
          }
        : current,
    );
  }

  async function handleChooseVideo() {
    setIsBusy(true);
    setStatus(isVietnamese ? "Đang mở chọn file" : "Opening file picker");

    try {
      const path = await api.chooseVideoFile();

      if (!path) {
        setStatus(
          selectedPath
            ? isVietnamese
              ? "Đã chọn video"
              : "Video selected"
            : isVietnamese
              ? "Chưa chọn video"
              : "No video selected",
        );
        return;
      }

      setSelectedPath(path);
      setStatus(
        storageMode === "linked"
          ? isVietnamese
            ? "Đang import video linked"
            : "Importing linked video"
          : isVietnamese
            ? "Đang copy video"
            : "Copying video",
      );

      const video = await api.importVideo(path, storageMode);
      setImportedVideos([video]);
      setFolderSummary(null);
      setFolderDiscovery(null);
      setQueuedJobs({});
      applyImportedVideo(video);
      setStatus(isVietnamese ? "Đã import video" : "Video imported");
    } catch (error) {
      setStatus(errorMessage(error, isVietnamese ? "Import lỗi" : "Import failed"));
    } finally {
      setIsBusy(false);
    }
  }

  async function handleChooseFolder() {
    setIsBusy(true);
    setStatus(isVietnamese ? "Đang mở chọn folder" : "Opening folder picker");

    try {
      const path = await api.chooseVideoFolder();

      if (!path) {
        setStatus(isVietnamese ? "Chưa chọn folder" : "No folder selected");
        return;
      }

      setSelectedPath(path);
      setStatus(isVietnamese ? "Đang scan folder" : "Scanning folder");

      const discovery = await api.discoverVideoFolder(path);
      setFolderDiscovery(discovery);
      setStatus(isVietnamese ? "Đang import folder" : "Importing folder");

      const summary = await api.importVideoFolder(path, storageMode);
      setFolderSummary(summary);
      setImportedVideos(summary.imported);
      setQueuedJobs({});
      applyImportedVideo(summary.imported[0] ?? null);
      setStatus(isVietnamese ? "Đã import folder" : "Folder imported");
    } catch (error) {
      setStatus(errorMessage(error, isVietnamese ? "Import folder lỗi" : "Folder import failed"));
    } finally {
      setIsBusy(false);
    }
  }

  async function handleSaveDetails() {
    if (!importedVideo) {
      return;
    }

    setIsBusy(true);
    setStatus(isVietnamese ? "Đang lưu thông tin" : "Saving details");

    try {
      const updatedVideo = await api.updateVideoMetadata({
        videoId: importedVideo.id,
        title: metadataTitle,
        description: metadataDescription,
        tags: parseTags(metadataTags),
      });

      replaceImportedVideo(updatedVideo);
      applyImportedVideo(updatedVideo);
      setStatus(isVietnamese ? "Đã lưu thông tin" : "Details saved");
    } catch (error) {
      setStatus(errorMessage(error, isVietnamese ? "Lưu thông tin lỗi" : "Details save failed"));
    } finally {
      setIsBusy(false);
    }
  }

  async function handleStartProcessing() {
    if (!importedVideo) {
      return;
    }

    setIsBusy(true);
    setStatus(isVietnamese ? "Đang đưa vào hàng đợi" : "Queueing processing");

    try {
      const job = await api.enqueueProcessingJob(importedVideo.id);
      setQueuedJobs((current) => ({ ...current, [importedVideo.id]: job }));
      setStatus(isVietnamese ? "Đang xử lý job" : "Processing job");
      const processedJob = await api.processProcessingJob(job.id);

      setQueuedJobs((current) => ({ ...current, [importedVideo.id]: processedJob }));
      setStatus(isVietnamese ? "Xử lý hoàn tất" : "Processing complete");
    } catch (error) {
      setStatus(errorMessage(error, isVietnamese ? "Xử lý lỗi" : "Processing failed"));
    } finally {
      setIsBusy(false);
    }
  }

  async function handleStartProcessingAll() {
    if (importedVideos.length === 0) {
      return;
    }

    setIsBusy(true);
    setStatus(
      isVietnamese ? "Đang xử lý tất cả video đã import" : "Processing all imported videos",
    );

    try {
      const nextJobs: Record<string, ProcessingJob> = {};

      for (const video of importedVideos) {
        const job = await api.enqueueProcessingJob(video.id);
        nextJobs[video.id] = job;
        setQueuedJobs((current) => ({ ...current, [video.id]: job }));

        const processedJob = await api.processProcessingJob(job.id);
        nextJobs[video.id] = processedJob;
        setQueuedJobs((current) => ({ ...current, [video.id]: processedJob }));
      }

      setStatus(isVietnamese ? "Đã xử lý tất cả video" : "All imported videos processed");
    } catch (error) {
      setStatus(
        errorMessage(error, isVietnamese ? "Xử lý hàng loạt lỗi" : "Batch processing failed"),
      );
    } finally {
      setIsBusy(false);
    }
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            {isVietnamese ? "Nạp dữ liệu" : "Intake"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            Import Video
          </h3>
        </div>
        <div className="flex flex-wrap gap-2">
          <label
            className="flex h-10 items-center gap-2 rounded-md border border-stone-300 bg-white px-3 text-sm font-semibold text-slate-900"
            htmlFor="import-storage-mode"
          >
            Mode
            <select
              className="bg-white text-sm font-normal outline-none"
              id="import-storage-mode"
              onChange={(event) =>
                setStorageMode(event.target.value as ImportStorageMode)
              }
              value={storageMode}
            >
              <option value="linked">Linked</option>
              <option value="copied">Copied</option>
            </select>
          </label>
          <button
            className="h-10 shrink-0 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white shadow-sm transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:bg-slate-500"
            disabled={isBusy}
            onClick={handleChooseVideo}
            type="button"
          >
            {isBusy ? (isVietnamese ? "Đang chạy" : "Working") : isVietnamese ? "Chọn video" : "Choose video"}
          </button>
          <button
            className="h-10 shrink-0 rounded-md border border-slate-300 bg-white px-4 text-sm font-semibold text-slate-900 shadow-sm transition hover:bg-slate-50 disabled:cursor-not-allowed disabled:text-slate-500"
            disabled={isBusy}
            onClick={handleChooseFolder}
            type="button"
          >
            {isVietnamese ? "Chọn folder" : "Choose folder"}
          </button>
        </div>
      </div>

      <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_320px]">
        <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <p className="text-sm font-semibold text-slate-950">
            {isVietnamese ? "File đã chọn" : "Selected file"}
          </p>
          <p className="mt-2 break-all rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-sm text-slate-700">
            {selectedPath || (isVietnamese ? "Không có" : "None")}
          </p>

          {importedVideo && (
            <div className="mt-4 flex flex-col gap-3">
              <p className="text-sm font-semibold text-slate-700">
                {isVietnamese ? "Đang chỉnh" : "Editing"}: {importedVideo.title}
              </p>
              <div className="grid gap-3 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
                <TextField
                  id="video-title"
                  label="Title"
                  onChange={setMetadataTitle}
                  value={metadataTitle}
                />
                <TextField
                  id="video-tags"
                  label="Tags"
                  onChange={setMetadataTags}
                  value={metadataTags}
                />
              </div>
              <TextAreaField
                id="video-description"
                label="Description"
                onChange={setMetadataDescription}
                value={metadataDescription}
              />
              <div className="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
                <div className="grid flex-1 gap-2 md:grid-cols-2">
                  <ImportMetric
                    label="Mode"
                    value={formatMode(importedVideo.storageMode)}
                  />
                  <ImportMetric
                    label="Status"
                    value={formatStatus(importedVideo.status)}
                  />
                  {queuedJob && (
                    <ImportMetric
                      label="Queue"
                      value={formatStatus(queuedJob.status, language)}
                    />
                  )}
                </div>
                <div className="flex flex-wrap gap-2">
                  {importedVideos.length > 1 && (
                    <button
                      className="h-10 shrink-0 rounded-md border border-emerald-300 bg-emerald-50 px-4 text-sm font-semibold text-emerald-800 shadow-sm transition hover:bg-emerald-100 disabled:cursor-not-allowed disabled:border-stone-300 disabled:bg-stone-100 disabled:text-slate-500"
                      disabled={isBusy}
                      onClick={handleStartProcessingAll}
                      type="button"
                    >
                      {isVietnamese ? "Xử lý tất cả" : "Process all"}
                    </button>
                  )}
                  <button
                    className="h-10 shrink-0 rounded-md border border-slate-300 bg-white px-4 text-sm font-semibold text-slate-900 shadow-sm transition hover:bg-slate-50 disabled:cursor-not-allowed disabled:text-slate-500"
                    disabled={isBusy || Boolean(queuedJob)}
                    onClick={handleStartProcessing}
                    type="button"
                  >
                    {queuedJob
                      ? formatStatus(queuedJob.status, language)
                      : isVietnamese
                        ? "Bắt đầu xử lý"
                        : "Start processing"}
                  </button>
                  <button
                    className="h-10 shrink-0 rounded-md bg-emerald-700 px-4 text-sm font-semibold text-white shadow-sm transition hover:bg-emerald-800 disabled:cursor-not-allowed disabled:bg-slate-500"
                    disabled={isBusy || !metadataTitle.trim()}
                    onClick={handleSaveDetails}
                    type="button"
                  >
                  {isVietnamese ? "Lưu thông tin" : "Save details"}
                  </button>
                </div>
              </div>
            </div>
          )}

          {folderSummary && (
            <div className="mt-4 rounded-md border border-stone-200 bg-stone-50 p-3">
              <p className="text-sm font-semibold text-slate-950">
                {folderSummary.imported.length}{" "}
                {isVietnamese ? "đã import" : "imported"},{" "}
                {folderSummary.skipped.length} {isVietnamese ? "bỏ qua" : "skipped"}
              </p>
              {folderDiscovery && (
                <p className="mt-1 text-xs text-slate-600">
                  {folderDiscovery.supported.length}{" "}
                  {isVietnamese ? "file hỗ trợ được tìm thấy" : "supported files found"}
                </p>
              )}
              <div className="mt-3 grid gap-2 lg:grid-cols-2">
                {folderSummary.imported.map((video) => (
                  <ImportMetric
                    key={video.id}
                    label={`${formatMode(video.storageMode)} · ${formatStatus(video.status, language)}`}
                    value={video.title}
                  />
                ))}
                {folderSummary.skipped.map((file) => (
                  <ImportMetric
                    key={file.path}
                    label={isVietnamese ? "Bỏ qua" : "Skipped"}
                    value={`${file.reason}: ${file.path}`}
                  />
                ))}
              </div>
            </div>
          )}
        </section>

        <aside className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <p className="text-sm font-semibold text-slate-950">
            {isVietnamese ? "Danh sách nội dung" : "Content list"}
          </p>
          <p className="mt-1 text-xs text-slate-600">
            {isVietnamese
              ? "Nơi chứa tất cả nội dung import. Chọn một mục để chỉnh sửa ở khung bên trái."
              : "Contains all imported items. Select one to edit in the left panel."}
          </p>
          <p className="mt-3 text-sm text-slate-700" role="status">
            {status}
          </p>
          <div className="mt-4 grid gap-2">
            {importedVideos.length === 0 ? (
              <div className="rounded-md border border-dashed border-stone-300 bg-stone-50 px-3 py-4 text-sm text-slate-600">
                {isVietnamese ? "Chưa có nội dung nào được import" : "No imported items yet"}
              </div>
            ) : (
              importedVideos.map((video) => {
                const isSelected = video.id === importedVideo?.id;
                const videoJob = queuedJobs[video.id];

                return (
                  <button
                    key={video.id}
                    className={`rounded-md border px-3 py-3 text-left transition ${
                      isSelected
                        ? "border-emerald-500 bg-emerald-50"
                        : "border-stone-200 bg-stone-50 hover:border-stone-300 hover:bg-white"
                    }`}
                    onClick={() => applyImportedVideo(video)}
                    type="button"
                  >
                    <p className="text-sm font-semibold text-slate-950">{video.title}</p>
                    <p className="mt-1 text-xs text-slate-600">
                      {formatMode(video.storageMode)} · {formatStatus(video.status, language)}
                    </p>
                    {videoJob && (
                      <p className="mt-1 text-xs font-semibold text-emerald-700">
                        {isVietnamese ? "Hàng đợi" : "Queue"}:{" "}
                        {formatStatus(videoJob.status, language)}
                      </p>
                    )}
                  </button>
                );
              })
            )}
          </div>
        </aside>
      </div>
    </section>
  );
}

interface ImportMetricProps {
  label: string;
  value: string;
}

function ImportMetric({ label, value }: ImportMetricProps) {
  return (
    <div className="min-w-0 rounded-md border border-stone-200 bg-stone-50 px-3 py-2">
      <p className="text-xs font-semibold uppercase text-slate-500">{label}</p>
      <p className="mt-1 break-all text-sm font-semibold text-slate-900">
        {value}
      </p>
    </div>
  );
}

interface TextFieldProps {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
}

function TextField({ id, label, onChange, value }: TextFieldProps) {
  return (
    <label className="flex min-w-0 flex-col gap-1 text-sm font-semibold text-slate-950" htmlFor={id}>
      {label}
      <input
        className="h-10 rounded-md border border-stone-300 px-3 text-sm font-normal text-slate-800 outline-none transition focus:border-emerald-600"
        id={id}
        onChange={(event) => onChange(event.target.value)}
        value={value}
      />
    </label>
  );
}

function TextAreaField({ id, label, onChange, value }: TextFieldProps) {
  return (
    <label className="flex min-w-0 flex-col gap-1 text-sm font-semibold text-slate-950" htmlFor={id}>
      {label}
      <textarea
        className="min-h-24 resize-y rounded-md border border-stone-300 px-3 py-2 text-sm font-normal text-slate-800 outline-none transition focus:border-emerald-600"
        id={id}
        onChange={(event) => onChange(event.target.value)}
        value={value}
      />
    </label>
  );
}

function formatMode(mode: ImportStorageMode) {
  return mode === "linked" ? "Linked" : "Copied";
}

function formatStatus(status: string, language: AppLanguage = "english") {
  if (language === "vietnamese") {
    const labels: Record<string, string> = {
      pending: "Đang chờ",
      extracting_audio: "Đang tách audio",
      transcribing: "Đang transcribe",
      waiting_review: "Chờ review",
      transcript_draft: "Transcript draft",
      failed: "Lỗi",
      completed: "Hoàn tất",
    };

    return labels[status] ?? status;
  }

  return status
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}

function errorMessage(error: unknown, fallback: string) {
  if (error instanceof Error) {
    return error.message;
  }

  if (typeof error === "string" && error.trim()) {
    return error;
  }

  return fallback;
}

function parseTags(tags: string) {
  const parsedTags: string[] = [];

  for (const tag of tags.split(",")) {
    const trimmed = tag.trim();

    if (trimmed && !parsedTags.some((existing) => existing.toLowerCase() === trimmed.toLowerCase())) {
      parsedTags.push(trimmed);
    }
  }

  return parsedTags;
}
