import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { SettingsScreen, type SettingsApi } from "./SettingsScreen";
import type { AppSettingsSummary } from "../../lib/tauri";

const libraryPath = "C:\\VideoKnowledgeLibrary";

function defaultSettings(): AppSettingsSummary {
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

function createApi(): SettingsApi {
  return {
    chooseLibraryFolder: vi.fn().mockResolvedValue(libraryPath),
    initializeLibraryFolder: vi.fn().mockResolvedValue({
      root: libraryPath,
      database: `${libraryPath}\\database.sqlite`,
      videos: `${libraryPath}\\videos`,
      exports: `${libraryPath}\\exports`,
      models: `${libraryPath}\\models`,
      whisperModels: `${libraryPath}\\models\\whisper`,
      temp: `${libraryPath}\\temp`,
      logs: `${libraryPath}\\logs`,
    }),
    loadLibrarySettings: vi.fn().mockResolvedValue(null),
    loadAppSettings: vi.fn().mockResolvedValue(defaultSettings()),
    chooseFfmpegFile: vi.fn().mockResolvedValue("C:\\tools\\ffmpeg.exe"),
    chooseWhisperCppFile: vi.fn().mockResolvedValue("C:\\tools\\whisper-cli.exe"),
    chooseModelFile: vi.fn().mockResolvedValue("C:\\models\\ggml-large-v3.bin"),
    saveAppSettings: vi.fn().mockImplementation((settings) =>
      Promise.resolve({
        ...defaultSettings(),
        ...settings,
        libraryFolder: settings.libraryFolder || null,
        apiKeys: {
          openaiConfigured: Boolean(settings.apiKeys?.openai),
          geminiConfigured: Boolean(settings.apiKeys?.gemini),
        },
      }),
    ),
  };
}

describe("SettingsScreen", () => {
  it("selects and initializes a library folder", async () => {
    const api = createApi();
    render(<SettingsScreen api={api} />);

    await waitFor(() => expect(api.loadAppSettings).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));

    expect(await screen.findByText("Library initialized")).toBeInTheDocument();
    expect(screen.getByText(libraryPath)).toBeInTheDocument();
    expect(screen.getByText(`${libraryPath}\\videos`)).toBeInTheDocument();
    expect(screen.getByText(`${libraryPath}\\exports`)).toBeInTheDocument();
    expect(api.initializeLibraryFolder).toHaveBeenCalledWith(libraryPath);
  });

  it("loads saved settings", async () => {
    const api = createApi();
    vi.mocked(api.loadAppSettings).mockResolvedValue({
      ...defaultSettings(),
      libraryFolder: libraryPath,
      ffmpegPath: "C:\\tools\\ffmpeg.exe",
      ffmpegSetupMode: "choose",
      defaultProvider: "openai",
      allowCloudSummarization: true,
    });

    render(<SettingsScreen api={api} />);

    expect(await screen.findByText("Settings loaded")).toBeInTheDocument();
    expect(screen.getByText(libraryPath)).toBeInTheDocument();
    expect(screen.getByLabelText("FFmpeg path")).toHaveValue("C:\\tools\\ffmpeg.exe");
    expect(screen.getByLabelText("Allow cloud summaries")).toBeChecked();
    expect(api.initializeLibraryFolder).toHaveBeenCalledWith(libraryPath);
    expect(screen.getByText(`${libraryPath}\\database.sqlite`)).toBeInTheDocument();
    expect(screen.getByText(`${libraryPath}\\models\\whisper`)).toBeInTheDocument();
  });

  it("saves tool, privacy, and secret fields without keeping key text visible", async () => {
    const api = createApi();
    render(<SettingsScreen api={api} />);

    await waitFor(() => expect(api.loadAppSettings).toHaveBeenCalled());

    fireEvent.change(screen.getByLabelText("FFmpeg mode"), {
      target: { value: "choose" },
    });
    fireEvent.change(screen.getByLabelText("FFmpeg path"), {
      target: { value: "C:\\tools\\ffmpeg.exe" },
    });
    fireEvent.change(screen.getByLabelText("whisper.cpp mode"), {
      target: { value: "choose" },
    });
    fireEvent.change(screen.getByLabelText("whisper.cpp path"), {
      target: { value: "C:\\tools\\whisper-cli.exe" },
    });
    fireEvent.change(screen.getByLabelText("Model mode"), {
      target: { value: "choose" },
    });
    fireEvent.change(screen.getByLabelText("Model path"), {
      target: { value: "C:\\models\\ggml-large-v3.bin" },
    });
    fireEvent.change(screen.getByLabelText("Default provider"), {
      target: { value: "openai" },
    });
    fireEvent.click(screen.getByLabelText("Allow cloud summaries"));
    fireEvent.change(screen.getByLabelText("OpenAI API key"), {
      target: { value: "sk-test-secret" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save settings" }));

    expect(await screen.findByText("Settings saved")).toBeInTheDocument();
    expect(api.saveAppSettings).toHaveBeenCalledWith(
      expect.objectContaining({
        ffmpegPath: "C:\\tools\\ffmpeg.exe",
        ffmpegSetupMode: "choose",
        whisperCppPath: "C:\\tools\\whisper-cli.exe",
        modelPath: "C:\\models\\ggml-large-v3.bin",
        whisperCppSetupMode: "choose",
        modelSetupMode: "choose",
        defaultProvider: "openai",
        allowCloudSummarization: true,
        appLanguage: "english",
        apiKeys: expect.objectContaining({
          openai: "sk-test-secret",
        }),
      }),
    );
    expect(screen.getByLabelText("OpenAI API key")).toHaveValue("");
    expect(screen.queryByDisplayValue("sk-test-secret")).not.toBeInTheDocument();
  });

  it("browses tool files and saves download modes", async () => {
    const api = createApi();
    render(<SettingsScreen api={api} />);

    await waitFor(() => expect(api.loadAppSettings).toHaveBeenCalled());
    fireEvent.change(screen.getByLabelText("FFmpeg mode"), {
      target: { value: "choose" },
    });
    fireEvent.click(screen.getByLabelText("FFmpeg path").parentElement?.querySelector("button") as HTMLButtonElement);
    expect(await screen.findByText("FFmpeg selected")).toBeInTheDocument();
    expect(screen.getByLabelText("FFmpeg path")).toHaveValue("C:\\tools\\ffmpeg.exe");

    fireEvent.change(screen.getByLabelText("whisper.cpp mode"), {
      target: { value: "choose" },
    });
    fireEvent.click(screen.getByLabelText("whisper.cpp path").parentElement?.querySelector("button") as HTMLButtonElement);
    expect(await screen.findByText("whisper.cpp selected")).toBeInTheDocument();
    expect(screen.getByLabelText("whisper.cpp path")).toHaveValue("C:\\tools\\whisper-cli.exe");

    fireEvent.change(screen.getByLabelText("whisper.cpp mode"), {
      target: { value: "download" },
    });
    fireEvent.change(screen.getByLabelText("Model mode"), {
      target: { value: "download" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save settings" }));

    expect(await screen.findByText("Settings saved")).toBeInTheDocument();
    expect(api.saveAppSettings).toHaveBeenCalledWith(
      expect.objectContaining({
        ffmpegPath: "C:\\tools\\ffmpeg.exe",
        ffmpegSetupMode: "choose",
        whisperCppSetupMode: "download",
        modelSetupMode: "download",
      }),
    );
  });
});
