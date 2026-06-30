import { useEffect, useMemo, useState, type ReactNode } from "react";

import {
  chooseLibraryFolder,
  initializeLibraryFolder,
  loadAppSettings,
  loadLibrarySettings,
  saveAppSettings,
  type AppSettingsInput,
  type AppSettingsSummary,
  type AppLanguage,
  type ApiKeyStatusSummary,
  type DefaultProvider,
  type LibraryFolderSummary,
  type LibrarySettingsSummary,
  type StorageMode,
  type ToolSetupMode,
  chooseFfmpegFile,
  chooseModelFile,
  chooseWhisperCppFile,
} from "../../lib/tauri";

export interface SettingsApi {
  chooseLibraryFolder: () => Promise<string | null>;
  initializeLibraryFolder: (path: string) => Promise<LibraryFolderSummary>;
  loadLibrarySettings: () => Promise<LibrarySettingsSummary | null>;
  loadAppSettings: () => Promise<AppSettingsSummary>;
  saveAppSettings: (settings: AppSettingsInput) => Promise<AppSettingsSummary>;
  chooseFfmpegFile: () => Promise<string | null>;
  chooseWhisperCppFile: () => Promise<string | null>;
  chooseModelFile: () => Promise<string | null>;
}

interface SettingsScreenProps {
  api?: SettingsApi;
  language?: AppLanguage;
  onLanguageChange?: (language: AppLanguage) => void;
}

const defaultApi: SettingsApi = {
  chooseLibraryFolder,
  initializeLibraryFolder,
  loadLibrarySettings,
  loadAppSettings,
  saveAppSettings,
  chooseFfmpegFile,
  chooseWhisperCppFile,
  chooseModelFile,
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

export function SettingsScreen({
  api,
  language = "english",
  onLanguageChange,
}: SettingsScreenProps) {
  const isVietnamese = language === "vietnamese";
  const settingsApi = useMemo(() => api ?? defaultApi, [api]);
  const [libraryPath, setLibraryPath] = useState("");
  const [libraryFolders, setLibraryFolders] =
    useState<LibraryFolderSummary | null>(null);
  const [ffmpegPath, setFfmpegPath] = useState("");
  const [ffmpegSetupMode, setFfmpegSetupMode] =
    useState<ToolSetupMode>("bundled");
  const [whisperCppPath, setWhisperCppPath] = useState("");
  const [modelPath, setModelPath] = useState("");
  const [whisperCppSetupMode, setWhisperCppSetupMode] =
    useState<ToolSetupMode>("bundled");
  const [modelSetupMode, setModelSetupMode] =
    useState<ToolSetupMode>("bundled");
  const [defaultProvider, setDefaultProvider] =
    useState<DefaultProvider>("unset");
  const [storageMode, setStorageMode] = useState<StorageMode>("link");
  const [appLanguage, setAppLanguage] = useState<AppLanguage>(language);
  const [allowCloudSummarization, setAllowCloudSummarization] = useState(false);
  const [cleanupTempFiles, setCleanupTempFiles] = useState(true);
  const [chunkLengthSeconds, setChunkLengthSeconds] = useState(600);
  const [chunkOverlapSeconds, setChunkOverlapSeconds] = useState(10);
  const [openaiKey, setOpenaiKey] = useState("");
  const [geminiKey, setGeminiKey] = useState("");
  const [apiKeyStatus, setApiKeyStatus] = useState<ApiKeyStatusSummary>({
    openaiConfigured: false,
    geminiConfigured: false,
  });
  const [validationErrors, setValidationErrors] = useState<string[]>([]);
  const [status, setStatus] = useState(
    isVietnamese ? "Chưa chọn thư mục thư viện" : "No library folder selected",
  );
  const [isBusy, setIsBusy] = useState(false);

  function applySettings(settings: AppSettingsSummary) {
    setLibraryPath(settings.libraryFolder ?? "");
    setFfmpegPath(settings.ffmpegPath ?? "");
    setFfmpegSetupMode(settings.ffmpegSetupMode);
    setWhisperCppPath(settings.whisperCppPath ?? "");
    setModelPath(settings.modelPath ?? "");
    setWhisperCppSetupMode(settings.whisperCppSetupMode);
    setModelSetupMode(settings.modelSetupMode);
    setDefaultProvider(settings.defaultProvider);
    setStorageMode(settings.storageMode);
    setAppLanguage(settings.appLanguage);
    setAllowCloudSummarization(settings.allowCloudSummarization);
    setCleanupTempFiles(settings.cleanupTempFiles);
    setChunkLengthSeconds(settings.chunkLengthSeconds);
    setChunkOverlapSeconds(settings.chunkOverlapSeconds);
    setApiKeyStatus(settings.apiKeys);
    setValidationErrors(settings.validation.errors);
  }

  useEffect(() => {
    let isCurrent = true;

    void settingsApi
      .loadAppSettings()
      .then((settings) => {
        if (!isCurrent) {
          return;
        }

        applySettings(settings);
        if (!settings.libraryFolder) {
          setLibraryFolders(null);
          setStatus(isVietnamese ? "Chưa chọn thư mục thư viện" : "No library folder selected");
          return;
        }

        setStatus(isVietnamese ? "Đang tải thư mục thư viện" : "Loading library folders");
        return settingsApi
          .initializeLibraryFolder(settings.libraryFolder)
          .then((folders) => {
            if (!isCurrent) {
              return;
            }

            setLibraryFolders(folders);
            setStatus(isVietnamese ? "Đã tải cài đặt" : "Settings loaded");
          });
      })
      .catch(() => {
        if (isCurrent) {
          setStatus(isVietnamese ? "Không thể tải cài đặt" : "Settings unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [isVietnamese, settingsApi]);

  async function handleChooseFolder() {
    setIsBusy(true);
    setStatus(isVietnamese ? "Đang mở chọn folder" : "Opening folder picker");

    try {
      const path = await settingsApi.chooseLibraryFolder();

      if (!path) {
        setStatus(
          libraryPath
            ? isVietnamese
              ? "Đã tải cài đặt"
              : "Settings loaded"
            : isVietnamese
              ? "Chưa chọn thư mục thư viện"
              : "No library folder selected",
        );
        return;
      }

      setLibraryPath(path);
      setStatus(isVietnamese ? "Đang kiểm tra folder" : "Checking folder");

      const folders = await settingsApi.initializeLibraryFolder(path);
      setLibraryFolders(folders);
      setStatus(isVietnamese ? "Đã khởi tạo thư viện" : "Library initialized");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : isVietnamese ? "Thiết lập thư viện lỗi" : "Library setup failed");
    } finally {
      setIsBusy(false);
    }
  }

  async function handleSaveSettings() {
    setIsBusy(true);
    setStatus(isVietnamese ? "Đang lưu cài đặt" : "Saving settings");

    try {
      const savedSettings = await settingsApi.saveAppSettings({
        libraryFolder: libraryPath,
        ffmpegPath,
        ffmpegSetupMode,
        whisperCppPath,
        modelPath,
        whisperCppSetupMode,
        modelSetupMode,
        defaultProvider,
        allowCloudSummarization,
        storageMode,
        appLanguage,
        cleanupTempFiles,
        chunkLengthSeconds,
        chunkOverlapSeconds,
        apiKeys: {
          openai: openaiKey,
          gemini: geminiKey,
        },
      });

      applySettings(savedSettings);
      onLanguageChange?.(savedSettings.appLanguage);
      setOpenaiKey("");
      setGeminiKey("");
      setStatus(isVietnamese ? "Đã lưu cài đặt" : "Settings saved");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : isVietnamese ? "Lưu cài đặt lỗi" : "Settings save failed");
    } finally {
      setIsBusy(false);
    }
  }

  async function choosePath(
    label: string,
    picker: () => Promise<string | null>,
    onChange: (value: string) => void,
  ) {
    setIsBusy(true);
    setStatus(`${isVietnamese ? "Đang chọn" : "Choosing"} ${label}`);

    try {
      const path = await picker();

      if (path) {
        onChange(path);
        setStatus(`${label} ${isVietnamese ? "đã chọn" : "selected"}`);
      } else {
        setStatus(isVietnamese ? "Đã tải cài đặt" : "Settings loaded");
      }
    } catch (error) {
      setStatus(error instanceof Error ? error.message : isVietnamese ? "Chọn file lỗi" : "File selection failed");
    } finally {
      setIsBusy(false);
    }
  }

function markDownloadPending(label: string) {
    setStatus(`${label} ${isVietnamese ? "chưa hỗ trợ tải" : "download pending"}`);
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 sm:flex-row sm:items-end sm:justify-between">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase text-emerald-700">
            {isVietnamese ? "Điều khiển" : "Controls"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            {isVietnamese ? "Cài đặt" : "Settings"}
          </h3>
        </div>
        <div className="flex flex-wrap gap-2">
          <button
            className="h-10 shrink-0 rounded-md border border-slate-300 bg-white px-4 text-sm font-semibold text-slate-900 shadow-sm transition hover:bg-slate-50 disabled:cursor-not-allowed disabled:text-slate-500"
            disabled={isBusy}
            onClick={handleChooseFolder}
            type="button"
          >
            {isBusy ? (isVietnamese ? "Đang chạy" : "Working") : isVietnamese ? "Chọn folder" : "Choose folder"}
          </button>
          <button
            className="h-10 shrink-0 rounded-md bg-slate-950 px-4 text-sm font-semibold text-white shadow-sm transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:bg-slate-500"
            disabled={isBusy}
            onClick={handleSaveSettings}
            type="button"
          >
            {isVietnamese ? "Lưu cài đặt" : "Save settings"}
          </button>
        </div>
      </div>

      <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_360px]">
        <div className="flex min-w-0 flex-col gap-4">
          <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
            <div className="flex flex-col gap-3">
              <div>
                <p className="text-sm font-semibold text-slate-950">
                  {isVietnamese ? "Thư mục thư viện" : "Library folder"}
                </p>
                <p className="mt-2 break-all rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-sm text-slate-700">
                  {libraryPath || (isVietnamese ? "Không có" : "None")}
                </p>
              </div>

              <div className="grid gap-2 sm:grid-cols-2">
                {folderRows.map((row) => (
                  <div
                    className="min-w-0 rounded-md border border-stone-200 bg-stone-50 px-3 py-2"
                    key={row.label}
                  >
                    <p className="text-xs font-semibold uppercase text-slate-500">
                      {isVietnamese ? folderLabelVi(row.label) : row.label}
                    </p>
                    <p className="mt-1 break-all text-sm text-slate-800">
                      {libraryFolders
                        ? row.getPath(libraryFolders)
                        : isVietnamese
                          ? "Đang chờ"
                          : "Pending"}
                    </p>
                  </div>
                ))}
              </div>
            </div>
          </section>

          <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
            <div className="grid gap-3 lg:grid-cols-3">
              <ToolSetupField
                id="ffmpeg-path"
                label="FFmpeg"
                mode={ffmpegSetupMode}
                onChoose={() =>
                  void choosePath("FFmpeg", settingsApi.chooseFfmpegFile, setFfmpegPath)
                }
                onDownload={() => markDownloadPending("FFmpeg")}
                onModeChange={setFfmpegSetupMode}
                onPathChange={setFfmpegPath}
                path={ffmpegPath}
              />
              <ToolSetupField
                id="whisper-path"
                label="whisper.cpp"
                mode={whisperCppSetupMode}
                onChoose={() =>
                  void choosePath(
                    "whisper.cpp",
                    settingsApi.chooseWhisperCppFile,
                    setWhisperCppPath,
                  )
                }
                onDownload={() => markDownloadPending("whisper.cpp")}
                onModeChange={setWhisperCppSetupMode}
                onPathChange={setWhisperCppPath}
                path={whisperCppPath}
              />
              <ToolSetupField
                id="model-path"
                label="Model"
                mode={modelSetupMode}
                onChoose={() =>
                  void choosePath("model", settingsApi.chooseModelFile, setModelPath)
                }
                onDownload={() => markDownloadPending("Model")}
                onModeChange={setModelSetupMode}
                onPathChange={setModelPath}
                path={modelPath}
              />
            </div>
          </section>

          <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
            <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-4">
              <SelectField
                id="app-language"
                label={isVietnamese ? "Ngôn ngữ ứng dụng" : "App language"}
                onChange={(value) => setAppLanguage(value as AppLanguage)}
                value={appLanguage}
              >
                <option value="english">English</option>
                <option value="vietnamese">Tiếng Việt</option>
              </SelectField>
              <SelectField
                id="default-provider"
                label={isVietnamese ? "Provider mặc định" : "Default provider"}
                onChange={(value) => setDefaultProvider(value as DefaultProvider)}
                value={defaultProvider}
              >
                <option value="unset">Unset</option>
                <option value="openai">OpenAI</option>
                <option value="gemini">Gemini</option>
              </SelectField>
              <SelectField
                id="storage-mode"
                label={isVietnamese ? "Chế độ lưu trữ" : "Storage mode"}
                onChange={(value) => setStorageMode(value as StorageMode)}
                value={storageMode}
              >
                <option value="link">Link</option>
                <option value="copy">Copy</option>
              </SelectField>
              <NumberField
                id="chunk-length"
                label={isVietnamese ? "Độ dài chunk" : "Chunk length"}
                onChange={setChunkLengthSeconds}
                value={chunkLengthSeconds}
              />
              <NumberField
                id="chunk-overlap"
                label={isVietnamese ? "Overlap" : "Overlap"}
                onChange={setChunkOverlapSeconds}
                value={chunkOverlapSeconds}
              />
            </div>

            <div className="mt-4 grid gap-2 sm:grid-cols-2">
              <CheckboxField
                checked={allowCloudSummarization}
                id="cloud-summary"
                label={isVietnamese ? "Cho phép summary cloud" : "Allow cloud summaries"}
                onChange={setAllowCloudSummarization}
              />
              <CheckboxField
                checked={cleanupTempFiles}
                id="temp-cleanup"
                label={isVietnamese ? "Dọn file tạm" : "Clean temp files"}
                onChange={setCleanupTempFiles}
              />
            </div>
          </section>

          <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
            <div className="grid gap-3 md:grid-cols-2">
              <PasswordField
                id="openai-key"
                label="OpenAI API key"
                onChange={setOpenaiKey}
                value={openaiKey}
              />
              <PasswordField
                id="gemini-key"
                label="Gemini API key"
                onChange={setGeminiKey}
                value={geminiKey}
              />
            </div>
            <div className="mt-3 flex flex-wrap gap-2 text-sm">
              <span
                className={`rounded-md px-2.5 py-1 font-semibold ${
                  apiKeyStatus.openaiConfigured
                    ? "bg-emerald-100 text-emerald-800"
                    : "bg-stone-100 text-stone-600"
                }`}
              >
                OpenAI {apiKeyStatus.openaiConfigured ? "configured" : "not configured"}
              </span>
              <span
                className={`rounded-md px-2.5 py-1 font-semibold ${
                  apiKeyStatus.geminiConfigured
                    ? "bg-emerald-100 text-emerald-800"
                    : "bg-stone-100 text-stone-600"
                }`}
              >
                Gemini {apiKeyStatus.geminiConfigured ? "configured" : "not configured"}
              </span>
            </div>
          </section>
        </div>

        <aside className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <p className="text-sm font-semibold text-slate-950">
            {isVietnamese ? "Trạng thái" : "Status"}
          </p>
          <p className="mt-2 text-sm text-slate-700" role="status">
            {status}
          </p>

          <div className="mt-4 border-t border-stone-200 pt-4">
            <p className="text-sm font-semibold text-slate-950">Validation</p>
            {validationErrors.length > 0 ? (
              <ul className="mt-2 space-y-2 text-sm text-amber-800">
                {validationErrors.map((error) => (
                  <li key={error}>{error}</li>
                ))}
              </ul>
            ) : (
              <p className="mt-2 text-sm text-emerald-700">
                {isVietnamese ? "Sẵn sàng" : "Ready"}
              </p>
            )}
          </div>
        </aside>
      </div>
    </section>
  );
}

function folderLabelVi(label: string) {
  const labels: Record<string, string> = {
    Database: "Database",
    Videos: "Videos",
    Exports: "Exports",
    Models: "Models",
    Whisper: "Whisper",
    Temp: "Temp",
    Logs: "Logs",
  };

  return labels[label] ?? label;
}

interface TextFieldProps {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  onChoose?: () => void;
}

function PathInput({ id, label, onChange, onChoose, value }: TextFieldProps) {
  return (
    <div className="flex min-w-0 flex-col gap-1">
      <label className="text-sm font-semibold text-slate-950" htmlFor={id}>
        {label}
      </label>
      <div className="flex gap-2">
        <input
          className="h-10 min-w-0 flex-1 rounded-md border border-stone-300 px-3 text-sm font-normal text-slate-800 outline-none transition focus:border-emerald-600"
          id={id}
          onChange={(event) => onChange(event.target.value)}
          value={value}
        />
        {onChoose && (
          <button
            className="h-10 shrink-0 rounded-md border border-stone-300 px-3 text-sm font-semibold text-slate-900"
            onClick={onChoose}
            type="button"
          >
            Browse
          </button>
        )}
      </div>
    </div>
  );
}

interface ToolSetupFieldProps {
  id: string;
  label: string;
  mode: ToolSetupMode;
  path: string;
  onModeChange: (mode: ToolSetupMode) => void;
  onPathChange: (path: string) => void;
  onChoose: () => void;
  onDownload: () => void;
}

function ToolSetupField({
  id,
  label,
  mode,
  onChoose,
  onDownload,
  onModeChange,
  onPathChange,
  path,
}: ToolSetupFieldProps) {
  return (
    <div className="flex min-w-0 flex-col gap-2">
      <SelectField
        id={`${id}-mode`}
        label={`${label} mode`}
        onChange={(value) => onModeChange(value as ToolSetupMode)}
        value={mode}
      >
        <option value="bundled">Bundled</option>
        <option value="choose">Choose file</option>
        <option value="download">Download</option>
      </SelectField>
      {mode === "choose" ? (
        <PathInput
          id={id}
          label={`${label} path`}
          onChange={onPathChange}
          onChoose={onChoose}
          value={path}
        />
      ) : mode === "download" ? (
        <button
          className="h-10 rounded-md border border-stone-300 bg-stone-50 px-3 text-sm font-semibold text-slate-900"
          onClick={onDownload}
          type="button"
        >
          Download
        </button>
      ) : (
        <p className="min-h-10 rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-sm font-normal text-slate-700">
          Included with packaged app
        </p>
      )}
    </div>
  );
}

function PasswordField({ id, label, onChange, value }: TextFieldProps) {
  return (
    <label className="flex min-w-0 flex-col gap-1 text-sm font-semibold text-slate-950" htmlFor={id}>
      {label}
      <input
        className="h-10 rounded-md border border-stone-300 px-3 text-sm font-normal text-slate-800 outline-none transition focus:border-emerald-600"
        id={id}
        onChange={(event) => onChange(event.target.value)}
        type="password"
        value={value}
      />
    </label>
  );
}

interface SelectFieldProps {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  children: ReactNode;
}

function SelectField({ children, id, label, onChange, value }: SelectFieldProps) {
  return (
    <label className="flex min-w-0 flex-col gap-1 text-sm font-semibold text-slate-950" htmlFor={id}>
      {label}
      <select
        className="h-10 rounded-md border border-stone-300 bg-white px-3 text-sm font-normal text-slate-800 outline-none transition focus:border-emerald-600"
        id={id}
        onChange={(event) => onChange(event.target.value)}
        value={value}
      >
        {children}
      </select>
    </label>
  );
}

interface NumberFieldProps {
  id: string;
  label: string;
  value: number;
  onChange: (value: number) => void;
}

function NumberField({ id, label, onChange, value }: NumberFieldProps) {
  return (
    <label className="flex min-w-0 flex-col gap-1 text-sm font-semibold text-slate-950" htmlFor={id}>
      {label}
      <input
        className="h-10 rounded-md border border-stone-300 px-3 text-sm font-normal text-slate-800 outline-none transition focus:border-emerald-600"
        id={id}
        min={1}
        onChange={(event) => onChange(Number(event.target.value))}
        type="number"
        value={value}
      />
    </label>
  );
}

interface CheckboxFieldProps {
  checked: boolean;
  id: string;
  label: string;
  onChange: (value: boolean) => void;
}

function CheckboxField({ checked, id, label, onChange }: CheckboxFieldProps) {
  return (
    <label className="flex min-h-10 items-center gap-2 rounded-md border border-stone-300 px-3 text-sm font-semibold text-slate-950" htmlFor={id}>
      <input
        checked={checked}
        className="size-4"
        id={id}
        onChange={(event) => onChange(event.target.checked)}
        type="checkbox"
      />
      {label}
    </label>
  );
}
