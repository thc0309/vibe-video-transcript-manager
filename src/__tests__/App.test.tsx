import { fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import App from "../App";

describe("App", () => {
  it("opens directly to the dashboard", () => {
    render(<App />);

    expect(
      screen.getByRole("heading", {
        level: 2,
        name: "Dashboard",
      }),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Import video" })).toBeVisible();
  });

  it.each([
    ["Import", "Import Video"],
    ["Queue", "Processing Queue"],
    ["Library", "Library"],
    ["Search", "Search"],
    ["Categories/Tags", "Categories & Tags"],
    ["Transcript Review", "Transcript Review"],
    ["Video Detail", "Video Detail"],
    ["Settings", "Settings"],
  ])("navigates to %s", (navLabel, heading) => {
    render(<App />);

    const navigation = screen.getByRole("navigation", {
      name: "Primary navigation",
    });

    fireEvent.click(within(navigation).getByRole("button", { name: navLabel }));

    expect(
      screen.getByRole("heading", {
        level: 2,
        name: heading,
      }),
    ).toBeInTheDocument();
  });
});
