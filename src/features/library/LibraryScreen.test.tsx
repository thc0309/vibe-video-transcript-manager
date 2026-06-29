import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { LibraryScreen, type LibraryApi } from "./LibraryScreen";

describe("LibraryScreen", () => {
  it("shows imported videos with pending status", async () => {
    const api: LibraryApi = {
      listLibraryVideos: vi.fn().mockResolvedValue([
        {
          id: "video_1",
          title: "sample",
          sourcePath: "C:\\Videos\\sample.mp4",
          libraryPath: null,
          storageMode: "linked",
          status: "pending",
          importedAt: "2026-06-30 01:00:00",
        },
      ]),
    };

    render(<LibraryScreen api={api} />);

    expect(await screen.findByText("Library loaded")).toBeInTheDocument();
    expect(screen.getByText("sample")).toBeInTheDocument();
    expect(screen.getByText("C:\\Videos\\sample.mp4")).toBeInTheDocument();
    expect(screen.getByText("Linked")).toBeInTheDocument();
    expect(screen.getByText("Pending")).toBeInTheDocument();
  });
});
