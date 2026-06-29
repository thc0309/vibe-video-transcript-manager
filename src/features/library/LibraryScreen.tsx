import { useEffect, useMemo, useState, type ReactNode } from "react";

import { listLibraryVideos, type VideoSummary } from "../../lib/tauri";

export interface LibraryApi {
  listLibraryVideos: () => Promise<VideoSummary[]>;
}

interface LibraryScreenProps {
  api?: LibraryApi;
}

type ViewMode = "list" | "grid";
type StorageFilter = "all" | VideoSummary["storageMode"];
type SortMode = "importedDesc" | "titleAsc" | "modeAsc";

const defaultApi: LibraryApi = {
  listLibraryVideos,
};

export function LibraryScreen({ api = defaultApi }: LibraryScreenProps) {
  const [videos, setVideos] = useState<VideoSummary[]>([]);
  const [status, setStatus] = useState("Loading library");
  const [isLoading, setIsLoading] = useState(true);
  const [viewMode, setViewMode] = useState<ViewMode>("list");
  const [statusFilter, setStatusFilter] = useState("all");
  const [storageFilter, setStorageFilter] = useState<StorageFilter>("all");
  const [sortMode, setSortMode] = useState<SortMode>("importedDesc");

  useEffect(() => {
    let isCurrent = true;

    void api
      .listLibraryVideos()
      .then((records) => {
        if (!isCurrent) {
          return;
        }

        setVideos(records);
        setStatus(records.length > 0 ? "Library loaded" : "Library empty");
      })
      .catch(() => {
        if (isCurrent) {
          setVideos([]);
          setStatus("Library unavailable");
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
  }, [api]);

  const statusOptions = useMemo(
    () => Array.from(new Set(videos.map((video) => video.status))).sort(),
    [videos],
  );
  const visibleVideos = useMemo(
    () => filterAndSortVideos(videos, statusFilter, storageFilter, sortMode),
    [sortMode, statusFilter, storageFilter, videos],
  );

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 lg:flex-row lg:items-end lg:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            Browse
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">Library</h3>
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
            List view
          </button>
          <button
            aria-pressed={viewMode === "grid"}
            className={viewModeButtonClass(viewMode === "grid")}
            onClick={() => setViewMode("grid")}
            type="button"
          >
            Grid view
          </button>
        </div>

        <SelectControl
          label="Status"
          onChange={setStatusFilter}
          value={statusFilter}
        >
          <option value="all">All</option>
          {statusOptions.map((status) => (
            <option key={status} value={status}>
              {formatStatus(status)}
            </option>
          ))}
        </SelectControl>
        <SelectControl
          label="Storage"
          onChange={(value) => setStorageFilter(value as StorageFilter)}
          value={storageFilter}
        >
          <option value="all">All</option>
          <option value="linked">Linked</option>
          <option value="copied">Copied</option>
        </SelectControl>
        <SelectControl
          label="Sort"
          onChange={(value) => setSortMode(value as SortMode)}
          value={sortMode}
        >
          <option value="importedDesc">Newest</option>
          <option value="titleAsc">Title</option>
          <option value="modeAsc">Storage</option>
        </SelectControl>
      </div>

      {isLoading && (
        <StatePanel title="Loading videos" tone="neutral" />
      )}
      {!isLoading && status === "Library unavailable" && (
        <StatePanel title="Library unavailable" tone="danger" />
      )}
      {!isLoading && status !== "Library unavailable" && videos.length === 0 && (
        <StatePanel title="No videos" tone="neutral" />
      )}
      {!isLoading &&
        status !== "Library unavailable" &&
        videos.length > 0 &&
        visibleVideos.length === 0 && (
          <StatePanel title="No matching videos" tone="neutral" />
        )}
      {!isLoading &&
        status !== "Library unavailable" &&
        visibleVideos.length > 0 &&
        (viewMode === "list" ? (
          <VideoList videos={visibleVideos} />
        ) : (
          <VideoGrid videos={visibleVideos} />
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

function VideoList({ videos }: { videos: VideoSummary[] }) {
  return (
    <section className="overflow-hidden rounded-md border border-stone-300 bg-white shadow-sm">
      <div className="grid grid-cols-[minmax(0,1.4fr)_120px_120px] border-b border-stone-200 bg-stone-50 px-4 py-2 text-xs font-semibold uppercase text-slate-500">
        <p>Video</p>
        <p>Mode</p>
        <p>Status</p>
      </div>
      <div className="divide-y divide-stone-200">
        {videos.map((video) => (
          <article
            className="grid grid-cols-[minmax(0,1.4fr)_120px_120px] gap-3 px-4 py-3"
            key={video.id}
          >
            <VideoIdentity video={video} />
            <p className="text-sm text-slate-700">{formatMode(video.storageMode)}</p>
            <p className="text-sm font-semibold text-amber-700">
              {formatStatus(video.status)}
            </p>
          </article>
        ))}
      </div>
    </section>
  );
}

function VideoGrid({ videos }: { videos: VideoSummary[] }) {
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
              {formatMode(video.storageMode)}
            </span>
            <span className="rounded-md bg-amber-100 px-2 py-1 text-amber-800">
              {formatStatus(video.status)}
            </span>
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

function formatMode(mode: VideoSummary["storageMode"]) {
  return mode === "linked" ? "Linked" : "Copied";
}

function formatStatus(status: string) {
  return status
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
