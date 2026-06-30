import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { SearchScreen, type SearchApi } from "./SearchScreen";

function createApi(): SearchApi {
  return {
    searchLibrary: vi.fn().mockResolvedValue([
      {
        videoId: "video_1",
        title: "Search result",
        matchKind: "transcript",
        snippet: "machine learning basics",
        timestampSeconds: 75,
      },
    ]),
  };
}

describe("SearchScreen", () => {
  it("runs search and opens timestamped results", async () => {
    const api = createApi();
    const onOpenResult = vi.fn();
    render(<SearchScreen api={api} onOpenResult={onOpenResult} />);

    fireEvent.change(screen.getByLabelText("Search query"), {
      target: { value: "learning" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Search" }));

    expect(await screen.findByText("Results loaded")).toBeInTheDocument();
    expect(screen.getByText("machine learning basics")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Open at 01:15" }));

    await waitFor(() =>
      expect(onOpenResult).toHaveBeenCalledWith("video_1", 75),
    );
  });
});
