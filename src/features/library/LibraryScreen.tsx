import { useEffect, useMemo, useState, type ReactNode } from "react";

import {
  deleteLibraryVideo,
  listLibraryVideos,
  tauriErrorMessage,
  type AppLanguage,
  type VideoSummary,
} from "../../lib/tauri";

export interface LibraryApi {
  listLibraryVideos: () => Promise<VideoSummary[]>;
  deleteLibraryVideo: (videoId: string) => Promise<VideoSummary>;
}

interface LibraryScreenProps {
  api?: LibraryApi;
  language?: AppLanguage;
  onOpenReview?: (videoId: string) => void;
  onOpenDetail?: (videoId: string) => void;
}

type ViewMode = "list" | "grid";
type StorageFilter = "all" | VideoSummary["storageMode"];
type SortMode = "importedDesc" | "titleAsc" | "modeAsc";

const defaultApi: LibraryApi = {
  listLibraryVideos,
  deleteLibraryVideo,
};

export function LibraryScreen({
  api = defaultApi,
  language = "english",
  onOpenReview,
  onOpenDetail,
}: LibraryScreenProps) {
  const isVietnamese = language === "vietnamese";
  const [videos, setVideos] = useState<VideoSummary[]>([]);
  const [status, setStatus] = useState(
    isVietnamese ? "Đang tải thư viện" : "Loading library",
  );
  const [isLoading, setIsLoading] = useState(true);
  const [viewMode, setViewMode] = useState<ViewMode>("list");
  const [statusFilter, setStatusFilter] = useState("all");
  const [storageFilter, setStorageFilter] = useState<StorageFilter>("all");
  const [sortMode, setSortMode] = useState<SortMode>("importedDesc");
  const [deletingVideoId, setDeletingVideoId] = useState<string | null>(null);

  useEffect(() => {
    let isCurrent = true;

    void api
      .listLibraryVideos()
      .then((records) => {
        if (!isCurrent) {
          return;
        }

        setVideos(records);
        setStatus(
          records.length > 0
            ? isVietnamese
              ? "Đã tải thư viện"
              : "Library loaded"
            : isVietnamese
              ? "Thư viện trống"
              : "Library empty",
        );
      })
      .catch(() => {
        if (isCurrent) {
          setVideos([]);
          setStatus(isVietnamese ? "Không thể tải thư viện" : "Library unavailable");
        }
      })
      .finally(() => {
        if (isCurrent) {
          setIsLoading(false);
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api, isVietnamese]);

  const statusOptions = useMemo(
    () => Array.from(new Set(videos.map((video) => video.status))).sort(),
    [videos],
  );
  const visibleVideos = useMemo(
    () => filterAndSortVideos(videos, statusFilter, storageFilter, sortMode),
    [sortMode, statusFilter, storageFilter, videos],
  );

  async function handleDelete(video: VideoSummary) {
    const confirmed = window.confirm(
      isVietnamese
        ? `Xóa video "${video.title}" khỏi thư viện?`
        : `Delete "${video.title}" from the library?`,
    );
    if (!confirmed) {
      return;
    }

    setDeletingVideoId(video.id);
    setStatus(isVietnamese ? "Đang xóa video" : "Deleting video");
    try {
      await api.deleteLibraryVideo(video.id);
      setVideos((current) => current.filter((entry) => entry.id !== video.id));
      setStatus(isVietnamese ? "Đã xóa video khỏi thư viện" : "Video deleted from library");
    } catch (error) {
      setStatus(tauriErrorMessage(error, isVietnamese ? "Xóa video thất bại" : "Delete failed"));
    } finally {
      setDeletingVideoId(null);
    }
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 lg:flex-row lg:items-end lg:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            {isVietnamese ? "Duyệt" : "Browse"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            {isVietnamese ? "Thư viện" : "Library"}
          </h3>
        </div>
        <p className="text-sm font-semibold text-slate-700" role="status">
          {status}
        </p>
      </div>

      <div className="flex flex-wrap items-end gap-2 rounded-md border border-stone-300 bg-white p-3 shadow-sm">
        <div className="flex h-10 overflow-hidden rounded-md border border-stone-300">
          <button
            aria-pressed={viewMode === "list"}
            className={viewModeButtonClass(viewMode === "list")}
            onClick={() => setViewMode("list")}
            type="button"
          >
            {isVietnamese ? "Dạng list" : "List view"}
          </button>
          <button
            aria-pressed={viewMode === "grid"}
            className={viewModeButtonClass(viewMode === "grid")}
            onClick={() => setViewMode("grid")}
            type="button"
          >
            {isVietnamese ? "Dạng grid" : "Grid view"}
          </button>
        </div>

        <SelectControl
          label={isVietnamese ? "Trạng thái" : "Status"}
          onChange={setStatusFilter}
          value={statusFilter}
        >
          <option value="all">{isVietnamese ? "Tất cả" : "All"}</option>
          {statusOptions.map((status) => (
            <option key={status} value={status}>
              {formatStatus(status, language)}
            </option>
          ))}
        </SelectControl>
        <SelectControl
          label={isVietnamese ? "Lưu trữ" : "Storage"}
          onChange={(value) => setStorageFilter(value as StorageFilter)}
          value={storageFilter}
        >
          <option value="all">{isVietnamese ? "Tất cả" : "All"}</option>
          <option value="linked">Linked</option>
          <option value="copied">Copied</option>
        </SelectControl>
        <SelectControl
          label={isVietnamese ? "Sắp xếp" : "Sort"}
          onChange={(value) => setSortMode(value as SortMode)}
          value={sortMode}
        >
          <option value="importedDesc">{isVietnamese ? "Mới nhất" : "Newest"}</option>
          <option value="titleAsc">{isVietnamese ? "Tiêu đề" : "Title"}</option>
          <option value="modeAsc">{isVietnamese ? "Lưu trữ" : "Storage"}</option>
        </SelectControl>
      </div>

      {isLoading && (
        <StatePanel title={isVietnamese ? "Đang tải video" : "Loading videos"} tone="neutral" />
      )}
      {!isLoading && status === (isVietnamese ? "Không thể tải thư viện" : "Library unavailable") && (
        <StatePanel title={isVietnamese ? "Không thể tải thư viện" : "Library unavailable"} tone="danger" />
      )}
      {!isLoading &&
        status !== (isVietnamese ? "Không thể tải thư viện" : "Library unavailable") &&
        videos.length === 0 && (
        <StatePanel title={isVietnamese ? "Không có video" : "No videos"} tone="neutral" />
      )}
      {!isLoading &&
        status !== (isVietnamese ? "Không thể tải thư viện" : "Library unavailable") &&
        videos.length > 0 &&
        visibleVideos.length === 0 && (
          <StatePanel title={isVietnamese ? "Không có video phù hợp" : "No matching videos"} tone="neutral" />
        )}
      {!isLoading &&
        status !== (isVietnamese ? "Không thể tải thư viện" : "Library unavailable") &&
        visibleVideos.length > 0 &&
        (viewMode === "list" ? (
          <VideoList
            deletingVideoId={deletingVideoId}
            language={language}
            onDelete={handleDelete}
            onOpenDetail={onOpenDetail}
            onOpenReview={onOpenReview}
            videos={visibleVideos}
          />
        ) : (
          <VideoGrid
            deletingVideoId={deletingVideoId}
            language={language}
            onDelete={handleDelete}
            onOpenDetail={onOpenDetail}
            onOpenReview={onOpenReview}
            videos={visibleVideos}
          />
        ))} 
    </section>
  );
}

function filterAndSortVideos(
  videos: VideoSummary[],
  statusFilter: string,
  storageFilter: StorageFilter,
  sortMode: SortMode,
) {
  return videos
    .filter((video) => statusFilter === "all" || video.status === statusFilter)
    .filter((video) => storageFilter === "all" || video.storageMode === storageFilter)
    .sort((left, right) => {
      if (sortMode === "titleAsc") {
        return left.title.localeCompare(right.title);
      }

      if (sortMode === "modeAsc") {
        return left.storageMode.localeCompare(right.storageMode);
      }

      return right.importedAt.localeCompare(left.importedAt);
    });
}

function VideoList({
  deletingVideoId,
  language = "english",
  onDelete,
  onOpenDetail,
  onOpenReview,
  videos,
}: {
  deletingVideoId: string | null;
  language?: AppLanguage;
  onDelete: (video: VideoSummary) => void;
  onOpenDetail?: (videoId: string) => void;
  onOpenReview?: (videoId: string) => void;
  videos: VideoSummary[];
}) {
  const isVietnamese = language === "vietnamese";

  return (
    <section className="overflow-hidden rounded-md border border-stone-300 bg-white shadow-sm">
      <div className="grid grid-cols-[minmax(0,1.2fr)_120px_120px_180px] border-b border-stone-200 bg-stone-50 px-4 py-2 text-xs font-semibold uppercase text-slate-500">
        <p>Video</p>
        <p>{isVietnamese ? "Chế độ" : "Mode"}</p>
        <p>{isVietnamese ? "Trạng thái" : "Status"}</p>
        <p>{isVietnamese ? "Thao tác" : "Actions"}</p>
      </div>
      <div className="divide-y divide-stone-200">
        {videos.map((video) => (
          <article
            className="grid grid-cols-[minmax(0,1.2fr)_120px_140px_180px] gap-3 px-4 py-3"
            key={video.id}
          >
            <VideoIdentity video={video} />
            <p className="text-sm text-slate-700">
              {formatMode(video.storageMode, language)}
            </p>
            <p className="text-sm font-semibold text-amber-700">
              {formatStatus(video.status, language)}
            </p>
            <div className="flex flex-wrap gap-2">
              <button
                aria-label={
                  video.status === "waiting_review"
                    ? isVietnamese
                      ? "Mở review video"
                      : "Open review"
                    : isVietnamese
                      ? "Xem chi tiết nội dung"
                      : "View content details"
                }
                className="inline-flex h-9 w-9 items-center justify-center rounded-md border border-stone-300 text-slate-900 transition hover:border-slate-400 hover:bg-stone-50"
                onClick={() =>
                  video.status === "waiting_review"
                    ? onOpenReview?.(video.id)
                    : onOpenDetail?.(video.id)
                }
                type="button"
              >
                <ViewIcon />
              </button>
              <button
                aria-label={isVietnamese ? "Xóa video" : "Delete video"}
                className="inline-flex h-9 w-9 items-center justify-center rounded-md border border-red-200 text-red-700 transition hover:bg-red-50 disabled:cursor-not-allowed disabled:opacity-60"
                disabled={deletingVideoId === video.id}
                onClick={() => onDelete(video)}
                type="button"
              >
                <TrashIcon />
              </button>
            </div>
          </article>
        ))}
      </div>
    </section>
  );
}

function VideoGrid({
  deletingVideoId,
  language = "english",
  onDelete,
  onOpenDetail,
  onOpenReview,
  videos,
}: {
  deletingVideoId: string | null;
  language?: AppLanguage;
  onDelete: (video: VideoSummary) => void;
  onOpenDetail?: (videoId: string) => void;
  onOpenReview?: (videoId: string) => void;
  videos: VideoSummary[];
}) {
  const isVietnamese = language === "vietnamese";

  return (
    <section className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3" aria-label="Video grid">
      {videos.map((video) => (
        <article
          className="min-w-0 rounded-md border border-stone-300 bg-white p-4 shadow-sm"
          key={video.id}
        >
          <VideoIdentity video={video} />
          <div className="mt-3 flex flex-wrap gap-2 text-xs font-semibold">
            <span className="rounded-md bg-stone-100 px-2 py-1 text-slate-700">
              {formatMode(video.storageMode, language)}
            </span>
            <span className="rounded-md bg-amber-100 px-2 py-1 text-amber-800">
              {formatStatus(video.status, language)}
            </span>
          </div>
          <div className="mt-3 flex flex-wrap gap-2">
            <button
              aria-label={
                video.status === "waiting_review"
                  ? isVietnamese
                    ? "Mở review video"
                    : "Open review"
                  : isVietnamese
                    ? "Xem chi tiết nội dung"
                    : "View content details"
              }
              className="inline-flex h-9 w-9 items-center justify-center rounded-md border border-stone-300 text-slate-900 transition hover:border-slate-400 hover:bg-stone-50"
              onClick={() =>
                video.status === "waiting_review"
                  ? onOpenReview?.(video.id)
                  : onOpenDetail?.(video.id)
              }
              type="button"
            >
              <ViewIcon />
            </button>
            <button
              aria-label={isVietnamese ? "Xóa video" : "Delete video"}
              className="inline-flex h-9 w-9 items-center justify-center rounded-md border border-red-200 text-red-700 transition hover:bg-red-50 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={deletingVideoId === video.id}
              onClick={() => onDelete(video)}
              type="button"
            >
              <TrashIcon />
            </button>
          </div>
        </article>
      ))}
    </section>
  );
}

function VideoIdentity({ video }: { video: VideoSummary }) {
  return (
    <div className="min-w-0">
      <p className="truncate text-sm font-semibold text-slate-950">{video.title}</p>
      <p className="mt-1 truncate text-xs text-slate-500">{video.sourcePath}</p>
    </div>
  );
}

function ViewIcon() {
  return (
    <svg aria-hidden="true" className="h-4 w-4" fill="none" viewBox="0 0 24 24">
      <path
        d="M2.25 12s3.75-6.75 9.75-6.75S21.75 12 21.75 12 18 18.75 12 18.75 2.25 12 2.25 12Z"
        stroke="currentColor"
        strokeLinecap="round"
        strokeLinejoin="round"
        strokeWidth="1.7"
      />
      <circle cx="12" cy="12" fill="currentColor" r="3.1" />
    </svg>
  );
}

function TrashIcon() {
  return (
    <svg aria-hidden="true" className="h-4 w-4" fill="none" viewBox="0 0 24 24">
      <path
        d="M4.5 6.75h15M9.75 3.75h4.5M8.25 6.75v11.25m7.5-11.25v11.25m-9 .75h10.5a1.5 1.5 0 0 0 1.5-1.5V6.75H5.25v10.5a1.5 1.5 0 0 0 1.5 1.5Z"
        stroke="currentColor"
        strokeLinecap="round"
        strokeLinejoin="round"
        strokeWidth="1.7"
      />
    </svg>
  );
}

interface SelectControlProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
  children: ReactNode;
}

function SelectControl({ children, label, onChange, value }: SelectControlProps) {
  return (
    <label className="flex h-10 items-center gap-2 rounded-md border border-stone-300 px-3 text-sm font-semibold text-slate-900">
      {label}
      <select
        className="bg-white text-sm font-normal outline-none"
        onChange={(event) => onChange(event.target.value)}
        value={value}
      >
        {children}
      </select>
    </label>
  );
}

function StatePanel({ title, tone }: { title: string; tone: "danger" | "neutral" }) {
  return (
    <section
      className={`rounded-md border p-6 text-sm font-semibold ${
        tone === "danger"
          ? "border-red-200 bg-red-50 text-red-800"
          : "border-stone-300 bg-white text-slate-700"
      }`}
    >
      {title}
    </section>
  );
}

function viewModeButtonClass(isActive: boolean) {
  return `px-3 text-sm font-semibold ${
    isActive ? "bg-slate-950 text-white" : "bg-white text-slate-700"
  }`;
}

function formatMode(mode: VideoSummary["storageMode"], language: AppLanguage = "english") {
  if (language === "vietnamese") {
    return mode === "linked" ? "Linked" : "Copied";
  }

  return mode === "linked" ? "Linked" : "Copied";
}

function formatStatus(status: string, language: AppLanguage = "english") {
  if (language === "vietnamese") {
    const labels: Record<string, string> = {
      pending: "Đang chờ",
      extracting_audio: "Đang tách audio",
      transcribing: "Đang transcribe",
      transcript_draft: "Transcript draft",
      waiting_review: "Chờ review",
      transcript_approved: "Transcript đã duyệt",
      summarizing: "Đang tóm tắt",
      completed: "Hoàn tất",
      failed: "Lỗi",
    };

    return labels[status] ?? status;
  }

  return status
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
