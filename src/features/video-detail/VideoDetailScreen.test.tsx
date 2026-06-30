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
      status: "transcript_approved",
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
    saveVideoNote: vi.fn().mockResolvedValue({
      videoId: "video_1",
      markdown: "updated note",
      updatedAt: "",
    }),
    generateVideoSummary: vi.fn().mockResolvedValue({
      ...detail,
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
    exportVideoArtifacts: vi.fn().mockResolvedValue({
      markdownPath: "/tmp/export.md",
      jsonPath: "/tmp/export.json",
      docxPath: "/tmp/export.docx",
      srtPath: "/tmp/export.srt",
      vttPath: "/tmp/export.vtt",
    }),
  };
}

describe("VideoDetailScreen", () => {
  it("saves notes, generates summary, and exports artifacts", async () => {
    const api = createApi();
    render(<VideoDetailScreen api={api} videoId="video_1" />);

    expect(await screen.findByText("Video detail loaded")).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("General notes"), {
      target: { value: "updated note" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save note" }));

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
      expect(api.exportVideoArtifacts).toHaveBeenCalledWith("video_1"),
    );
  });
});
