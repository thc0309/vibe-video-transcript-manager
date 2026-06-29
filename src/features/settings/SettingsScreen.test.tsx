import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import {
  SettingsScreen,
  type LibraryFolderApi,
} from "./SettingsScreen";

const libraryPath = "C:\\VideoKnowledgeLibrary";

function createApi(): LibraryFolderApi {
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
  };
}

describe("SettingsScreen", () => {
  it("selects and initializes a library folder", async () => {
    const api = createApi();
    render(<SettingsScreen api={api} />);

    await waitFor(() => expect(api.loadLibrarySettings).toHaveBeenCalled());
    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));

    expect(await screen.findByText("Library initialized")).toBeInTheDocument();
    expect(screen.getByText(libraryPath)).toBeInTheDocument();
    expect(screen.getByText(`${libraryPath}\\videos`)).toBeInTheDocument();
    expect(screen.getByText(`${libraryPath}\\exports`)).toBeInTheDocument();
    expect(api.initializeLibraryFolder).toHaveBeenCalledWith(libraryPath);
  });

  it("loads a saved library folder", async () => {
    const api = createApi();
    vi.mocked(api.loadLibrarySettings).mockResolvedValue({
      libraryFolder: libraryPath,
    });

    render(<SettingsScreen api={api} />);

    expect(await screen.findByText("Library folder saved")).toBeInTheDocument();
    expect(screen.getByText(libraryPath)).toBeInTheDocument();
  });
});
