import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { App } from "./App";
import { createMockApi } from "./lib/mock";
import { DesktopOnly } from "./screens/DesktopOnly";

beforeAll(() => {
  window.matchMedia = ((q: string) => ({
    matches: false, media: q, addEventListener() {}, removeEventListener() {}, onchange: null,
    addListener() {}, removeListener() {}, dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia;
});

afterEach(cleanup);

describe("core flow", () => {
  it("shows the permission notice first, then pastes, previews and downloads", async () => {
    render(<App api={createMockApi()} />);

    // First run notice.
    fireEvent.click(await screen.findByRole("button", { name: "I understand" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    // 1. Paste a link.
    const input = screen.getByLabelText("Post link");
    fireEvent.change(input, { target: { value: "https://youtu.be/sample" } });
    expect(await screen.findByText("YouTube")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Preview" }));

    // 2. Preview everything found.
    expect(await screen.findByText("Choose what to save", {}, { timeout: 3000 })).toBeTruthy();
    expect(screen.getByLabelText("Save Thumbnail")).toBeTruthy();
    expect((screen.getByLabelText("Save How we built a cardboard camera") as HTMLInputElement).checked).toBe(true);

    // 3. Tick the thumbnail too, then Download.
    fireEvent.click(screen.getByLabelText("Save Thumbnail"));
    expect(screen.getByText(/2 selected/)).toBeTruthy();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Download" }));
    });

    // 4. The job shows in the queue and finishes.
    expect(await screen.findByRole("heading", { name: "Downloads" })).toBeTruthy();
    expect(await screen.findByRole("button", { name: "Open" }, { timeout: 8000 })).toBeTruthy();
  }, 15000);

  it("explains errors in plain words", async () => {
    render(<App api={createMockApi()} />);
    fireEvent.click(await screen.findByRole("button", { name: "I understand" }));
    fireEvent.change(screen.getByLabelText("Post link"), { target: { value: "https://www.instagram.com/private/post" } });
    fireEvent.click(screen.getByRole("button", { name: "Preview" }));
    expect(await screen.findByText(/This post is private/, {}, { timeout: 3000 })).toBeTruthy();
  });
});

describe("running in a browser", () => {
  it("says when it is showing sample data", async () => {
    render(<App api={createMockApi()} demo />);
    expect(await screen.findByText(/every link shows sample data and nothing is downloaded/)).toBeTruthy();
  });

  it("does not show the demo notice in the desktop app", async () => {
    render(<App api={createMockApi()} />);
    await screen.findByRole("button", { name: "I understand" });
    expect(screen.queryByText(/sample data/)).toBeNull();
  });

  it("points a published web build to the desktop app", () => {
    render(<DesktopOnly />);
    expect(screen.getByRole("heading", { name: "Saathvan is a desktop app" })).toBeTruthy();
    expect(screen.getByRole("link", { name: /Download Saathvan/ }).getAttribute("href")).toBe("https://github.com/yognrg/Saathvan/releases/latest");
  });
});
