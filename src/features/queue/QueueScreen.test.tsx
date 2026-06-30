import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { QueueScreen, type QueueApi } from "./QueueScreen";

function createApi(): QueueApi {
  return {
    listProcessingJobs: vi.fn().mockResolvedValue([
      {
        id: "job_0",
        videoId: "video_0",
        status: "pending",
        currentStep: "Queued",
        progressPercent: 0,
        errorMessage: null,
        attempts: 0,
        updatedAt: "2026-06-30 01:00:00",
      },
      {
        id: "job_1",
        videoId: "video_1",
        status: "failed",
        currentStep: "Failed",
        progressPercent: 0,
        errorMessage: "ffmpeg exited 1",
        attempts: 0,
        updatedAt: "2026-06-30 01:00:00",
      },
      {
        id: "job_2",
        videoId: "video_2",
        status: "extracting_audio",
        currentStep: "Extracting audio",
        progressPercent: 15,
        errorMessage: null,
        attempts: 0,
        updatedAt: "2026-06-30 01:00:00",
      },
    ]),
    transitionProcessingJob: vi.fn().mockResolvedValue({
      id: "job_1",
      videoId: "video_1",
      status: "pending",
      currentStep: "Queued",
      progressPercent: 0,
      errorMessage: null,
      attempts: 1,
        updatedAt: "2026-06-30 01:01:00",
      }),
    processProcessingJob: vi.fn().mockResolvedValue({
      id: "job_0",
      videoId: "video_0",
      status: "waiting_review",
      currentStep: "Waiting review",
      progressPercent: 65,
      errorMessage: null,
      attempts: 0,
      updatedAt: "2026-06-30 01:02:00",
    }),
    readProcessingLog: vi.fn().mockResolvedValue("Processing log\nDone"),
  };
}

describe("QueueScreen", () => {
  it("shows queue jobs with retry, cancel, progress, and logs controls", async () => {
    const api = createApi();
    render(<QueueScreen api={api} />);

    expect(await screen.findByText("Queue loaded")).toBeInTheDocument();
    expect(screen.getByText("Extracting audio")).toBeInTheDocument();
    expect(screen.getByText("ffmpeg exited 1")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Run" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Retry" })).toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: "Cancel" })).toHaveLength(2);
    expect(screen.getAllByRole("button", { name: "Logs" })).toHaveLength(3);

    fireEvent.click(screen.getByRole("button", { name: "Run" }));

    await waitFor(() => expect(api.processProcessingJob).toHaveBeenCalledWith("job_0"));
    expect(await screen.findByText("Processing complete")).toBeInTheDocument();
    expect(screen.getByText("Waiting review")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Retry" }));

    await waitFor(() =>
      expect(api.transitionProcessingJob).toHaveBeenCalledWith("job_1", "pending"),
    );
    expect(await screen.findByText("Queue updated")).toBeInTheDocument();

    fireEvent.click(screen.getAllByRole("button", { name: "Logs" })[0]);

    expect(await screen.findByText(/Done/)).toBeInTheDocument();
  });
});
