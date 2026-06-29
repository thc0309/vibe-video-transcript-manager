import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ImportScreen, type ImportApi } from "./ImportScreen";

const videoPath = "C:\\Videos\\sample.mp4";

function createApi(): ImportApi {
  return {
    chooseVideoFile: vi.fn().mockResolvedValue(videoPath),
    importLinkedVideo: vi.fn().mockResolvedValue({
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
    expect(screen.getByText("Linked")).toBeInTheDocument();
    expect(screen.getByText("Pending")).toBeInTheDocument();
    await waitFor(() => expect(api.importLinkedVideo).toHaveBeenCalledWith(videoPath));
  });
});
