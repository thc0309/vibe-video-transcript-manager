import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { LibraryScreen, type LibraryApi } from "./LibraryScreen";
import type { VideoSummary } from "../../lib/tauri";

const videos: VideoSummary[] = [
  {
    id: "video_1",
    title: "alpha",
    description: null,
    tags: [],
    sourcePath: "C:\\Videos\\alpha.mp4",
    libraryPath: null,
    storageMode: "linked",
    status: "pending",
    importedAt: "2026-06-30 01:00:00",
  },
  {
    id: "video_2",
    title: "beta",
    description: null,
    tags: [],
    sourcePath: "C:\\Videos\\beta.mp4",
    libraryPath: "C:\\Library\\videos\\video_2\\original.mp4",
    storageMode: "copied",
    status: "pending",
    importedAt: "2026-06-30 02:00:00",
  },
  {
    id: "video_3",
    title: "gamma",
    description: null,
    tags: [],
    sourcePath: "C:\\Videos\\gamma.mp4",
    libraryPath: null,
    storageMode: "copied",
    status: "completed",
    importedAt: "2026-06-30 03:00:00",
  },
];

function createApi(records: VideoSummary[] = videos): LibraryApi {
  return {
    deleteLibraryVideo: vi.fn().mockResolvedValue(records[0]),
    listLibraryVideos: vi.fn().mockResolvedValue(records),
  };
}

describe("LibraryScreen", () => {
  it("shows imported videos with pending status", async () => {
    render(<LibraryScreen api={createApi([videos[0]])} />);

    expect(await screen.findByText("Library loaded")).toBeInTheDocument();
    expect(screen.getByText("alpha")).toBeInTheDocument();
    expect(screen.getByText("C:\\Videos\\alpha.mp4")).toBeInTheDocument();
    expect(screen.getAllByText("Linked").length).toBeGreaterThan(0);
    expect(screen.getAllByText("Pending").length).toBeGreaterThan(0);
  });

  it("combines status and storage filters", async () => {
    render(<LibraryScreen api={createApi()} />);

    expect(await screen.findByText("Library loaded")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Status"), {
      target: { value: "pending" },
    });
    fireEvent.change(screen.getByLabelText("Storage"), {
      target: { value: "copied" },
    });

    expect(screen.getByText("beta")).toBeInTheDocument();
    expect(screen.queryByText("alpha")).not.toBeInTheDocument();
    expect(screen.queryByText("gamma")).not.toBeInTheDocument();
  });

  it("switches between list and grid views", async () => {
    render(<LibraryScreen api={createApi()} />);

    expect(await screen.findByText("Library loaded")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Grid view" }));

    expect(screen.getByRole("button", { name: "Grid view" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(screen.getByLabelText("Video grid")).toBeInTheDocument();
  });

  it("renders icon actions and deletes a video after confirmation", async () => {
    const deleteLibraryVideo = vi.fn().mockResolvedValue(videos[0]);
    const confirmSpy = vi.spyOn(window, "confirm").mockReturnValue(true);
    render(
      <LibraryScreen
        api={{
          listLibraryVideos: vi.fn().mockResolvedValue(videos),
          deleteLibraryVideo,
        }}
      />,
    );

    expect(await screen.findByText("Library loaded")).toBeInTheDocument();
    const alphaRow = screen.getByText("alpha").closest("article");
    expect(alphaRow).not.toBeNull();
    fireEvent.click(alphaRow!.querySelector('[aria-label="Delete video"]') as HTMLButtonElement);

    expect(confirmSpy).toHaveBeenCalled();
    expect(deleteLibraryVideo).toHaveBeenCalledWith("video_1");
    expect(await screen.findByText("Video deleted from library")).toBeInTheDocument();
    expect(screen.queryByText("alpha")).not.toBeInTheDocument();

    confirmSpy.mockRestore();
  });

  it("shows empty and failed states", async () => {
    const emptyApi = createApi([]);
    const failedApi: LibraryApi = {
      deleteLibraryVideo: vi.fn().mockResolvedValue(videos[0]),
      listLibraryVideos: vi.fn().mockRejectedValue(new Error("boom")),
    };
    const { rerender } = render(<LibraryScreen api={emptyApi} />);

    expect(await screen.findByText("Library empty")).toBeInTheDocument();
    expect(screen.getByText("No videos")).toBeInTheDocument();

    rerender(<LibraryScreen api={failedApi} />);

    expect((await screen.findAllByText("Library unavailable")).length).toBeGreaterThan(1);
  });
});
