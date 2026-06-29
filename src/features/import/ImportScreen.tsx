import { useState } from "react";

import {
  chooseVideoFile,
  importLinkedVideo,
  type VideoSummary,
} from "../../lib/tauri";

export interface ImportApi {
  chooseVideoFile: () => Promise<string | null>;
  importLinkedVideo: (path: string) => Promise<VideoSummary>;
}

interface ImportScreenProps {
  api?: ImportApi;
}

const defaultApi: ImportApi = {
  chooseVideoFile,
  importLinkedVideo,
};

export function ImportScreen({ api = defaultApi }: ImportScreenProps) {
  const [selectedPath, setSelectedPath] = useState("");
  const [importedVideo, setImportedVideo] = useState<VideoSummary | null>(null);
  const [status, setStatus] = useState("No video selected");
  const [isBusy, setIsBusy] = useState(false);

  async function handleChooseVideo() {
    setIsBusy(true);
    setStatus("Opening file picker");

    try {
      const path = await api.chooseVideoFile();

      if (!path) {
        setStatus(selectedPath ? "Video selected" : "No video selected");
        return;
      }

      setSelectedPath(path);
      setStatus("Importing linked video");

      const video = await api.importLinkedVideo(path);
      setImportedVideo(video);
      setStatus("Video imported");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Import failed");
    } finally {
      setIsBusy(false);
    }
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            Intake
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            Import Video
          </h3>
        </div>
        <button
          className="h-10 shrink-0 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white shadow-sm transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:bg-slate-500"
          disabled={isBusy}
          onClick={handleChooseVideo}
          type="button"
        >
          {isBusy ? "Working" : "Choose video"}
        </button>
      </div>

      <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_320px]">
        <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <p className="text-sm font-semibold text-slate-950">Selected file</p>
          <p className="mt-2 break-all rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-sm text-slate-700">
            {selectedPath || "None"}
          </p>

          {importedVideo && (
            <div className="mt-4 grid gap-2 md:grid-cols-3">
              <ImportMetric label="Title" value={importedVideo.title} />
              <ImportMetric label="Mode" value="Linked" />
              <ImportMetric label="Status" value={formatStatus(importedVideo.status)} />
            </div>
          )}
        </section>

        <aside className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <p className="text-sm font-semibold text-slate-950">Status</p>
          <p className="mt-2 text-sm text-slate-700" role="status">
            {status}
          </p>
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

function formatStatus(status: string) {
  return status
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
