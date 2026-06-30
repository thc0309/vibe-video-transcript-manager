import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import {
  TranscriptReviewScreen,
} from "./TranscriptReviewScreen";
import type { VideoDetailApi } from "../video-detail/VideoDetailScreen";

function createApi(): VideoDetailApi {
  return {
    loadVideoDetail: vi.fn().mockResolvedValue({
      video: {
        id: "video_1",
        title: "Review video",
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
          startTimeSeconds: 12,
          endTimeSeconds: 18,
          rawText: "raw transcript",
          reviewedText: null,
          needsReview: true,
        },
      ],
      summary: null,
      note: {
        videoId: "video_1",
        markdown: "",
        updatedAt: "",
      },
    }),
    saveTranscriptReview: vi.fn().mockResolvedValue([
      {
        id: 10,
        videoId: "video_1",
        segmentIndex: 0,
        startTimeSeconds: 12,
        endTimeSeconds: 18,
        rawText: "raw transcript",
        reviewedText: "reviewed transcript",
        needsReview: false,
      },
    ]),
    approveTranscript: vi.fn().mockResolvedValue(undefined),
    saveVideoNote: vi.fn().mockResolvedValue({
      videoId: "video_1",
      markdown: "",
      updatedAt: "",
    }),
    generateVideoSummary: vi.fn().mockResolvedValue({
      video: {
        id: "video_1",
        title: "Review video",
        description: null,
        tags: [],
        sourcePath: "/tmp/video.mp4",
        libraryPath: null,
        storageMode: "linked",
        status: "transcript_approved",
        importedAt: "2026-06-30 01:00:00",
      },
      transcriptSegments: [
        {
          id: 10,
          videoId: "video_1",
          segmentIndex: 0,
          startTimeSeconds: 12,
          endTimeSeconds: 18,
          rawText: "raw transcript",
          reviewedText: "reviewed transcript",
          needsReview: false,
        },
      ],
      summary: null,
      note: {
        videoId: "video_1",
        markdown: "",
        updatedAt: "",
      },
    }),
    exportVideoArtifacts: vi.fn().mockResolvedValue(true),
  };
}

describe("TranscriptReviewScreen", () => {
  it("loads and saves reviewed text through the unified save action", async () => {
    const api = createApi();
    render(
      <TranscriptReviewScreen
        api={api}
        videoId="video_1"
      />,
    );

    expect(await screen.findByText("Video detail loaded")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Reviewed transcript 1"), {
      target: { value: "reviewed transcript" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() =>
      expect(api.saveTranscriptReview).toHaveBeenCalledWith({
        videoId: "video_1",
        segments: [{ id: 10, reviewedText: "reviewed transcript" }],
      }),
    );

    await waitFor(() => expect(api.approveTranscript).toHaveBeenCalledWith("video_1"));
  });
});
