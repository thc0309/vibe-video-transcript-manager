import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ImportScreen, type ImportApi } from "./ImportScreen";

const videoPath = "C:\\Videos\\sample.mp4";
const secondVideoPath = "C:\\Videos\\episode-2.mp4";

function createApi(): ImportApi {
  return {
    chooseVideoFile: vi.fn().mockResolvedValue(videoPath),
    chooseVideoFolder: vi.fn().mockResolvedValue("C:\\Videos"),
    discoverVideoFolder: vi.fn().mockResolvedValue({
      supported: [{ path: videoPath, title: "sample" }],
      skipped: [{ path: "C:\\Videos\\notes.txt", reason: "Unsupported file type" }],
    }),
    importVideo: vi.fn().mockResolvedValue({
      id: "video_1",
      title: "sample",
      description: null,
      tags: [],
      sourcePath: videoPath,
      libraryPath: null,
      storageMode: "linked",
      status: "pending",
      importedAt: "2026-06-30 01:00:00",
    }),
    importVideoFolder: vi.fn().mockResolvedValue({
      imported: [
        {
          id: "video_1",
          title: "sample",
          description: null,
          tags: [],
          sourcePath: videoPath,
          libraryPath: null,
          storageMode: "linked",
          status: "pending",
          importedAt: "2026-06-30 01:00:00",
        },
        {
          id: "video_2",
          title: "episode-2",
          description: null,
          tags: [],
          sourcePath: secondVideoPath,
          libraryPath: null,
          storageMode: "linked",
          status: "pending",
          importedAt: "2026-06-30 01:01:00",
        },
      ],
      skipped: [{ path: "C:\\Videos\\notes.txt", reason: "Unsupported file type" }],
    }),
    updateVideoMetadata: vi.fn().mockImplementation((input) =>
      Promise.resolve({
        id: input.videoId,
        title: input.title.trim(),
        description: input.description?.trim() || null,
        tags: input.tags,
        sourcePath: videoPath,
        libraryPath: null,
        storageMode: "linked",
        status: "pending",
        importedAt: "2026-06-30 01:00:00",
      }),
    ),
    enqueueProcessingJob: vi.fn().mockResolvedValue({
      id: "job_1",
      videoId: "video_1",
      status: "pending",
      currentStep: "Queued",
      progressPercent: 0,
      errorMessage: null,
      attempts: 0,
      updatedAt: "2026-06-30 01:00:00",
    }),
    processProcessingJob: vi.fn().mockResolvedValue({
      id: "job_1",
      videoId: "video_1",
      status: "waiting_review",
      currentStep: "Waiting review",
      progressPercent: 65,
      errorMessage: null,
      attempts: 0,
      updatedAt: "2026-06-30 01:02:00",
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
    expect(screen.getByLabelText("Title")).toHaveValue("sample");
    expect(screen.getByLabelText("Description")).toHaveValue("");
    expect(screen.getByLabelText("Tags")).toHaveValue("");
    await waitFor(() => expect(api.importVideo).toHaveBeenCalledWith(videoPath, "linked"));
  });

  it("lets the user choose copied storage mode", async () => {
    const api = createApi();
    vi.mocked(api.importVideo).mockResolvedValue({
      id: "video_2",
      title: "sample",
      description: null,
      tags: [],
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

  it("imports a folder and shows skipped unsupported files", async () => {
    const api = createApi();
    render(<ImportScreen api={api} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));

    expect(await screen.findByText("Folder imported")).toBeInTheDocument();
    expect(screen.getByText("2 imported, 1 skipped")).toBeInTheDocument();
    expect(screen.getByText("1 supported files found")).toBeInTheDocument();
    expect(screen.getByText("Unsupported file type: C:\\Videos\\notes.txt")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /sample/i })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /episode-2/i })).toBeInTheDocument();
    await waitFor(() => expect(api.discoverVideoFolder).toHaveBeenCalledWith("C:\\Videos"));
    expect(api.importVideoFolder).toHaveBeenCalledWith("C:\\Videos", "linked");
  });

  it("keeps folder imports as separate editable items", async () => {
    const api = createApi();
    render(<ImportScreen api={api} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));
    expect(await screen.findByText("Folder imported")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /episode-2/i }));
    expect(screen.getByLabelText("Title")).toHaveValue("episode-2");

    fireEvent.change(screen.getByLabelText("Title"), {
      target: { value: "Episode 2 refined" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save details" }));

    expect(await screen.findByText("Details saved")).toBeInTheDocument();
    expect(api.updateVideoMetadata).toHaveBeenCalledWith({
      videoId: "video_2",
      title: "Episode 2 refined",
      description: "",
      tags: [],
    });
    expect(screen.getByRole("button", { name: /Episode 2 refined/i })).toBeInTheDocument();
  });

  it("processes all imported videos from a folder", async () => {
    const api = createApi();
    vi.mocked(api.enqueueProcessingJob)
      .mockResolvedValueOnce({
        id: "job_1",
        videoId: "video_1",
        status: "pending",
        currentStep: "Queued",
        progressPercent: 0,
        errorMessage: null,
        attempts: 0,
        updatedAt: "2026-06-30 01:00:00",
      })
      .mockResolvedValueOnce({
        id: "job_2",
        videoId: "video_2",
        status: "pending",
        currentStep: "Queued",
        progressPercent: 0,
        errorMessage: null,
        attempts: 0,
        updatedAt: "2026-06-30 01:01:00",
      });
    vi.mocked(api.processProcessingJob)
      .mockResolvedValueOnce({
        id: "job_1",
        videoId: "video_1",
        status: "waiting_review",
        currentStep: "Waiting review",
        progressPercent: 65,
        errorMessage: null,
        attempts: 0,
        updatedAt: "2026-06-30 01:02:00",
      })
      .mockResolvedValueOnce({
        id: "job_2",
        videoId: "video_2",
        status: "waiting_review",
        currentStep: "Waiting review",
        progressPercent: 65,
        errorMessage: null,
        attempts: 0,
        updatedAt: "2026-06-30 01:03:00",
      });

    render(<ImportScreen api={api} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose folder" }));
    expect(await screen.findByText("Folder imported")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Process all" }));

    expect(await screen.findByText("All imported videos processed")).toBeInTheDocument();
    expect(api.enqueueProcessingJob).toHaveBeenNthCalledWith(1, "video_1");
    expect(api.enqueueProcessingJob).toHaveBeenNthCalledWith(2, "video_2");
    expect(api.processProcessingJob).toHaveBeenNthCalledWith(1, "job_1");
    expect(api.processProcessingJob).toHaveBeenNthCalledWith(2, "job_2");
  });

  it("saves edited title, description, and tags for the imported video", async () => {
    const api = createApi();
    render(<ImportScreen api={api} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose video" }));
    expect(await screen.findByText("Video imported")).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText("Title"), {
      target: { value: "Chip manufacturing notes" },
    });
    fireEvent.change(screen.getByLabelText("Description"), {
      target: { value: "A short description for later search." },
    });
    fireEvent.change(screen.getByLabelText("Tags"), {
      target: { value: "chips, manufacturing, Chips" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save details" }));

    expect(await screen.findByText("Details saved")).toBeInTheDocument();
    expect(api.updateVideoMetadata).toHaveBeenCalledWith({
      videoId: "video_1",
      title: "Chip manufacturing notes",
      description: "A short description for later search.",
      tags: ["chips", "manufacturing"],
    });
    expect(screen.getByLabelText("Title")).toHaveValue("Chip manufacturing notes");
    expect(screen.getByLabelText("Tags")).toHaveValue("chips, manufacturing");
  });

  it("starts processing for the imported video", async () => {
    const api = createApi();
    render(<ImportScreen api={api} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose video" }));
    expect(await screen.findByText("Video imported")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Start processing" }));

    expect(await screen.findByText("Processing complete")).toBeInTheDocument();
    expect(api.enqueueProcessingJob).toHaveBeenCalledWith("video_1");
    expect(api.processProcessingJob).toHaveBeenCalledWith("job_1");
    expect(screen.getByRole("button", { name: "Waiting Review" })).toBeDisabled();
  });

  it("shows string errors returned by the desktop import command", async () => {
    const api = createApi();
    vi.mocked(api.importVideo).mockRejectedValue(
      "Choose a library folder before importing videos",
    );
    render(<ImportScreen api={api} />);

    fireEvent.click(screen.getByRole("button", { name: "Choose video" }));

    expect(
      await screen.findByText("Choose a library folder before importing videos"),
    ).toBeInTheDocument();
  });
});
