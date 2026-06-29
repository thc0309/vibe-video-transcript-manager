import { useEffect, useState } from "react";

import { listLibraryVideos, type VideoSummary } from "../../lib/tauri";

export interface LibraryApi {
  listLibraryVideos: () => Promise<VideoSummary[]>;
}

interface LibraryScreenProps {
  api?: LibraryApi;
}

const defaultApi: LibraryApi = {
  listLibraryVideos,
};

export function LibraryScreen({ api = defaultApi }: LibraryScreenProps) {
  const [videos, setVideos] = useState<VideoSummary[]>([]);
  const [status, setStatus] = useState("Loading library");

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
          setStatus("Library unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api]);

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 sm:flex-row sm:items-end sm:justify-between">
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

      <section className="overflow-hidden rounded-md border border-stone-300 bg-white shadow-sm">
        <div className="grid grid-cols-[minmax(0,1.4fr)_120px_120px] border-b border-stone-200 bg-stone-50 px-4 py-2 text-xs font-semibold uppercase text-slate-500">
          <p>Video</p>
          <p>Mode</p>
          <p>Status</p>
        </div>
        {videos.length > 0 ? (
          <div className="divide-y divide-stone-200">
            {videos.map((video) => (
              <article
                className="grid grid-cols-[minmax(0,1.4fr)_120px_120px] gap-3 px-4 py-3"
                key={video.id}
              >
                <div className="min-w-0">
                  <p className="truncate text-sm font-semibold text-slate-950">
                    {video.title}
                  </p>
                  <p className="mt-1 truncate text-xs text-slate-500">
                    {video.sourcePath}
                  </p>
                </div>
                <p className="text-sm text-slate-700">{formatMode(video.storageMode)}</p>
                <p className="text-sm font-semibold text-amber-700">
                  {formatStatus(video.status)}
                </p>
              </article>
            ))}
          </div>
        ) : (
          <p className="px-4 py-6 text-sm text-slate-600">No videos</p>
        )}
      </section>
    </section>
  );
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
