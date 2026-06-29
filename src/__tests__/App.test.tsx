import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import App from "../App";

describe("App", () => {
  it("renders the first library screen", () => {
    render(<App />);

    expect(
      screen.getByRole("heading", {
        name: "Personal Video Knowledge Library",
      }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Import video" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Tailwind ready")).toBeInTheDocument();
  });
});
