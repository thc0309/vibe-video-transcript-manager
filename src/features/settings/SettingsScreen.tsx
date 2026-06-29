import { useEffect, useMemo, useState } from "react";

import {
  chooseLibraryFolder,
  initializeLibraryFolder,
  loadLibrarySettings,
  type LibraryFolderSummary,
  type LibrarySettingsSummary,
} from "../../lib/tauri";

export interface LibraryFolderApi {
  chooseLibraryFolder: () => Promise<string | null>;
  initializeLibraryFolder: (path: string) => Promise<LibraryFolderSummary>;
  loadLibrarySettings: () => Promise<LibrarySettingsSummary | null>;
}

interface SettingsScreenProps {
  api?: LibraryFolderApi;
}

const defaultApi: LibraryFolderApi = {
  chooseLibraryFolder,
  initializeLibraryFolder,
  loadLibrarySettings,
};

const folderRows: Array<{
  label: string;
  getPath: (folders: LibraryFolderSummary) => string;
}> = [
  { label: "Database", getPath: (folders) => folders.database },
  { label: "Videos", getPath: (folders) => folders.videos },
  { label: "Exports", getPath: (folders) => folders.exports },
  { label: "Models", getPath: (folders) => folders.models },
  { label: "Whisper", getPath: (folders) => folders.whisperModels },
  { label: "Temp", getPath: (folders) => folders.temp },
  { label: "Logs", getPath: (folders) => folders.logs },
];

export function SettingsScreen({ api }: SettingsScreenProps) {
  const libraryApi = useMemo(() => api ?? defaultApi, [api]);
  const [selectedPath, setSelectedPath] = useState("");
  const [libraryFolders, setLibraryFolders] =
    useState<LibraryFolderSummary | null>(null);
  const [status, setStatus] = useState("No library folder selected");
  const [isBusy, setIsBusy] = useState(false);

  useEffect(() => {
    let isCurrent = true;

    void libraryApi
      .loadLibrarySettings()
      .then((settings) => {
        if (!isCurrent || !settings) {
          return;
        }

        setSelectedPath(settings.libraryFolder);
        setStatus("Library folder saved");
      })
      .catch(() => {
        if (isCurrent) {
          setStatus("Settings unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [libraryApi]);

  async function handleChooseFolder() {
    setIsBusy(true);
    setStatus("Opening folder picker");

    try {
      const path = await libraryApi.chooseLibraryFolder();

      if (!path) {
        setStatus(selectedPath ? "Library folder saved" : "No library folder selected");
        return;
      }

      setSelectedPath(path);
      setStatus("Checking folder");

      const folders = await libraryApi.initializeLibraryFolder(path);
      setLibraryFolders(folders);
      setStatus("Library initialized");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Library setup failed");
    } finally {
      setIsBusy(false);
    }
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            Controls
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">Settings</h3>
        </div>
        <button
          className="h-10 shrink-0 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white shadow-sm transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:bg-slate-500"
          disabled={isBusy}
          onClick={handleChooseFolder}
          type="button"
        >
          {isBusy ? "Working" : "Choose folder"}
        </button>
      </div>

      <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_360px]">
        <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <div className="flex flex-col gap-3">
            <div>
              <p className="text-sm font-semibold text-slate-950">Library folder</p>
              <p className="mt-2 break-all rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-sm text-slate-700">
                {selectedPath || "None"}
              </p>
            </div>

            <div className="grid gap-2 sm:grid-cols-2">
              {folderRows.map((row) => (
                <div
                  className="min-w-0 rounded-md border border-stone-200 bg-stone-50 px-3 py-2"
                  key={row.label}
                >
                  <p className="text-xs font-semibold uppercase text-slate-500">
                    {row.label}
                  </p>
                  <p className="mt-1 break-all text-sm text-slate-800">
                    {libraryFolders ? row.getPath(libraryFolders) : "Pending"}
                  </p>
                </div>
              ))}
            </div>
          </div>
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
