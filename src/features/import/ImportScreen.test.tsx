import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ImportScreen, type ImportApi } from "./ImportScreen";

const videoPath = "C:\\Videos\\sample.mp4";

function createApi(): ImportApi {
  return {
    chooseVideoFile: vi.fn().mockResolvedValue(videoPath),
    importVideo: vi.fn().mockResolvedValue({
      id: "video_1",
      title: "sample",
      sourcePath: videoPath,
      libraryPath: null,
      storageMode: "linked",
      status: "pending",
      importedAt: "2026-06-30 01:00:00",
    }),
  };
}

describe("ImportScreen", () => {
  it("imports a selected video as a linked pending record", async () => {
    const api = createApi();
    render(<ImportScreen api={api} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose video" }));

    expect(await screen.findByText("Video imported")).toBeInTheDocument();
    expect(screen.getByText(videoPath)).toBeInTheDocument();
    expect(screen.getAllByText("Linked").length).toBeGreaterThan(0);
    expect(screen.getByText("Pending")).toBeInTheDocument();
    await waitFor(() => expect(api.importVideo).toHaveBeenCalledWith(videoPath, "linked"));
  });

  it("lets the user choose copied storage mode", async () => {
    const api = createApi();
    vi.mocked(api.importVideo).mockResolvedValue({
      id: "video_2",
      title: "sample",
      sourcePath: videoPath,
      libraryPath: "C:\\Library\\videos\\video_2\\original.mp4",
      storageMode: "copied",
      status: "pending",
      importedAt: "2026-06-30 01:00:00",
    });
    render(<ImportScreen api={api} />);

    fireEvent.change(screen.getByLabelText("Mode"), {
      target: { value: "copied" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Choose video" }));

    expect(await screen.findByText("Video imported")).toBeInTheDocument();
    expect(screen.getAllByText("Copied").length).toBeGreaterThan(0);
    await waitFor(() => expect(api.importVideo).toHaveBeenCalledWith(videoPath, "copied"));
  });
});
