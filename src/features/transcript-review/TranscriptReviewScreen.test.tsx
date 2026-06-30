import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import {
  TranscriptReviewScreen,
  type TranscriptReviewApi,
} from "./TranscriptReviewScreen";

function createApi(): TranscriptReviewApi {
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
  };
}

describe("TranscriptReviewScreen", () => {
  it("loads, saves reviewed text, and approves transcript", async () => {
    const api = createApi();
    const onOpenDetail = vi.fn();
    render(
      <TranscriptReviewScreen
        api={api}
        onOpenDetail={onOpenDetail}
        videoId="video_1"
      />,
    );

    expect(await screen.findByText("Transcript loaded")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Reviewed transcript 1"), {
      target: { value: "reviewed transcript" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save edits" }));

    await waitFor(() =>
      expect(api.saveTranscriptReview).toHaveBeenCalledWith({
        videoId: "video_1",
        segments: [{ id: 10, reviewedText: "reviewed transcript" }],
      }),
    );

    fireEvent.click(screen.getByRole("button", { name: "Approve transcript" }));

    await waitFor(() => expect(api.approveTranscript).toHaveBeenCalledWith("video_1"));
    await waitFor(() => expect(onOpenDetail).toHaveBeenCalledWith("video_1"));
  });
});
