import { useState } from "react";

import {
  chooseVideoFolder,
  chooseVideoFile,
  discoverVideoFolder,
  importVideo,
  importVideoFolder,
  type FolderDiscovery,
  type FolderImportSummary,
  type ImportStorageMode,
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
}

interface ImportScreenProps {
  api?: ImportApi;
}

const defaultApi: ImportApi = {
  chooseVideoFile,
  chooseVideoFolder,
  discoverVideoFolder,
  importVideo,
  importVideoFolder,
};

export function ImportScreen({ api = defaultApi }: ImportScreenProps) {
  const [selectedPath, setSelectedPath] = useState("");
  const [storageMode, setStorageMode] = useState<ImportStorageMode>("linked");
  const [importedVideo, setImportedVideo] = useState<VideoSummary | null>(null);
  const [folderDiscovery, setFolderDiscovery] = useState<FolderDiscovery | null>(null);
  const [folderSummary, setFolderSummary] = useState<FolderImportSummary | null>(null);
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
      setStatus(storageMode === "linked" ? "Importing linked video" : "Copying video");

      const video = await api.importVideo(path, storageMode);
      setImportedVideo(video);
      setStatus("Video imported");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Import failed");
    } finally {
      setIsBusy(false);
    }
  }

  async function handleChooseFolder() {
    setIsBusy(true);
    setStatus("Opening folder picker");

    try {
      const path = await api.chooseVideoFolder();

      if (!path) {
        setStatus("No folder selected");
        return;
      }

      setSelectedPath(path);
      setStatus("Scanning folder");

      const discovery = await api.discoverVideoFolder(path);
      setFolderDiscovery(discovery);
      setStatus("Importing folder");

      const summary = await api.importVideoFolder(path, storageMode);
      setFolderSummary(summary);
      setImportedVideo(summary.imported[0] ?? null);
      setStatus("Folder imported");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Folder import failed");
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
            {isBusy ? "Working" : "Choose video"}
          </button>
          <button
            className="h-10 shrink-0 rounded-md border border-slate-300 bg-white px-4 text-sm font-semibold text-slate-900 shadow-sm transition hover:bg-slate-50 disabled:cursor-not-allowed disabled:text-slate-500"
            disabled={isBusy}
            onClick={handleChooseFolder}
            type="button"
          >
            Choose folder
          </button>
        </div>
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
              <ImportMetric
                label="Mode"
                value={formatMode(importedVideo.storageMode)}
              />
              <ImportMetric
                label="Status"
                value={formatStatus(importedVideo.status)}
              />
            </div>
          )}

          {folderSummary && (
            <div className="mt-4 rounded-md border border-stone-200 bg-stone-50 p-3">
              <p className="text-sm font-semibold text-slate-950">
                {folderSummary.imported.length} imported, {folderSummary.skipped.length} skipped
              </p>
              {folderDiscovery && (
                <p className="mt-1 text-xs text-slate-600">
                  {folderDiscovery.supported.length} supported files found
                </p>
              )}
              <div className="mt-3 grid gap-2 lg:grid-cols-2">
                {folderSummary.imported.map((video) => (
                  <ImportMetric
                    key={video.id}
                    label={formatMode(video.storageMode)}
                    value={video.title}
                  />
                ))}
                {folderSummary.skipped.map((file) => (
                  <ImportMetric
                    key={file.path}
                    label="Skipped"
                    value={`${file.reason}: ${file.path}`}
                  />
                ))}
              </div>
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

function formatMode(mode: ImportStorageMode) {
  return mode === "linked" ? "Linked" : "Copied";
}

function formatStatus(status: string) {
  return status
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
