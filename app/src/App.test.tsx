import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeAll, describe, expect, it } from "vitest";
import { App } from "./App";
import { createMockApi } from "./lib/mock";

beforeAll(() => {
  window.matchMedia = ((q: string) => ({
    matches: false, media: q, addEventListener() {}, removeEventListener() {}, onchange: null,
    addListener() {}, removeListener() {}, dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia;
});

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
