import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { VideoDetailScreen, type VideoDetailApi } from "./VideoDetailScreen";

function createApi(): VideoDetailApi {
  const detail = {
    video: {
      id: "video_1",
      title: "Approved video",
      description: null,
      tags: [],
      sourcePath: "/tmp/video.mp4",
      libraryPath: null,
      storageMode: "linked",
      status: "waiting_review",
      importedAt: "2026-06-30 01:00:00",
    },
    transcriptSegments: [
      {
        id: 10,
        videoId: "video_1",
        segmentIndex: 0,
        startTimeSeconds: 0,
        endTimeSeconds: 10,
        rawText: "hello",
        reviewedText: "hello world",
        needsReview: false,
      },
    ],
    summary: null,
    note: {
      videoId: "video_1",
      markdown: "initial note",
      updatedAt: "",
    },
  };

  return {
    loadVideoDetail: vi.fn().mockResolvedValue(detail),
    saveTranscriptReview: vi.fn().mockResolvedValue([
      {
        id: 10,
        videoId: "video_1",
        segmentIndex: 0,
        startTimeSeconds: 0,
        endTimeSeconds: 10,
        rawText: "hello",
        reviewedText: "hello world",
        needsReview: false,
      },
    ]),
    approveTranscript: vi.fn().mockResolvedValue(undefined),
    saveVideoNote: vi.fn().mockResolvedValue({
      videoId: "video_1",
      markdown: "updated note",
      updatedAt: "",
    }),
    generateVideoSummary: vi.fn().mockResolvedValue({
      ...detail,
      video: {
        ...detail.video,
        status: "transcript_approved",
      },
      summary: {
        videoId: "video_1",
        titleSuggestion: "AI title",
        descriptionSuggestion: "AI desc",
        shortSummary: "AI short",
        detailedSummary: "AI detailed",
        keyPoints: ["One", "Two", "Three"],
        chapters: [],
        provider: "openai",
        model: "gpt-5-mini",
        promptVersion: "2026-06-30.v1",
      },
    }),
    exportVideoArtifacts: vi.fn().mockResolvedValue(true),
  };
}

describe("VideoDetailScreen", () => {
  it("saves review and notes together, generates summary, and exports artifacts", async () => {
    const api = createApi();
    render(<VideoDetailScreen api={api} videoId="video_1" />);

    expect(await screen.findByText("Video detail loaded")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Reviewed transcript 1"), {
      target: { value: "hello world" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(api.saveTranscriptReview).toHaveBeenCalledWith({
        videoId: "video_1",
        segments: [{ id: 10, reviewedText: "hello world" }],
      }),
    );
    await waitFor(() => expect(api.approveTranscript).toHaveBeenCalledWith("video_1"));

    fireEvent.change(screen.getByLabelText("General notes"), {
      target: { value: "updated note" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(api.saveVideoNote).toHaveBeenCalledWith({
        videoId: "video_1",
        markdown: "updated note",
      }),
    );

    fireEvent.click(screen.getByRole("button", { name: "Generate summary" }));
    expect(await screen.findByText("AI short")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Export" }));
    await waitFor(() =>
      expect(api.exportVideoArtifacts).toHaveBeenCalledWith("video_1", "Approved video"),
    );
  });
});
