import { describe, expect, it } from "vitest";
import { buildSelections, defaultSelected, formatBytes, formatDuration, pickFormat, pickQuality } from "./format";
import { detectLink } from "./detect";
import type { MediaItem, ProbeResult } from "./types";

const item = (over: Partial<MediaItem>): MediaItem => ({
  id: "video", kind: "video", title: "t", previewUrl: null, qualities: [], formats: ["mp4"], languages: [],
  sizeBytes: null, width: null, height: null, duration: null, index: null, engine: "yt-dlp", sourceUrl: "", ...over,
});

const q = (h: number) => ({ id: String(h), label: `${h}p`, height: h, sizeBytes: h * 1000 });

describe("format helpers", () => {
  it("formats sizes and durations", () => {
    expect(formatBytes(96_400_000)).toBe("96.4 MB");
    expect(formatBytes(0)).toBeNull();
    expect(formatDuration(754)).toBe("12:34");
    expect(formatDuration(3725)).toBe("1:02:05");
  });

  it("picks the default quality or the best one below it", () => {
    const v = item({ qualities: [q(2160), q(1080), q(720)] });
    expect(pickQuality(v, "best")).toBe("2160");
    expect(pickQuality(v, "1080")).toBe("1080");
    expect(pickQuality(v, "1440")).toBe("1080");
    expect(pickQuality(v, "480")).toBe("720");
    expect(pickQuality(item({}), "best")).toBeNull();
  });

  it("honours audio and subtitle format settings", () => {
    const s = { audioFormat: "m4a" as const, subtitleFormat: "vtt" as const };
    expect(pickFormat(item({ kind: "audio", formats: ["mp3", "m4a"] }), s)).toBe("m4a");
    expect(pickFormat(item({ kind: "subtitles", formats: ["srt", "vtt"] }), s)).toBe("vtt");
    expect(pickFormat(item({ formats: ["mp4", "gif"] }), s)).toBe("mp4");
  });
});

describe("selection", () => {
  const link = detectLink("https://youtu.be/abc")!;
  const probe = (items: MediaItem[], isCollection = false): ProbeResult => ({
    link, title: "x", creator: null, creatorUrl: null, caption: null, sourceUrl: link.url, isCollection, items,
  });

  it("preselects the main video, or every item of a carousel", () => {
    const single = probe([item({ id: "video" }), item({ id: "audio", kind: "audio" }), item({ id: "caption", kind: "caption" })]);
    expect([...defaultSelected(single)]).toEqual(["video"]);
    const carousel = probe([item({ id: "f1", kind: "image" }), item({ id: "f2", kind: "image" }), item({ id: "caption", kind: "caption" })], true);
    expect([...defaultSelected(carousel)]).toEqual(["f1", "f2"]);
  });

  it("builds selections with user choices over defaults", () => {
    const p = probe([item({ id: "video", qualities: [q(1080), q(720)] }), item({ id: "subs", kind: "subtitles", formats: ["srt", "vtt"], languages: ["en", "hi"] })]);
    const sel = buildSelections(p, new Set(["video", "subs"]), { subs: { language: "hi" } }, { audioFormat: "mp3", subtitleFormat: "srt", defaultQuality: "720" });
    expect(sel).toEqual([
      { itemId: "video", format: "mp4", quality: "720", language: null },
      { itemId: "subs", format: "srt", quality: null, language: "hi" },
    ]);
  });
});

describe("link detection (browser mock)", () => {
  it("matches the Rust rules for common links", () => {
    expect(detectLink("youtu.be/abc")?.platform).toBe("youtube");
    expect(detectLink("https://in.pinterest.com/pin/1/")?.platform).toBe("pinterest");
    expect(detectLink("https://x.com.evil.example/a")?.platform).toBe("other");
    expect(detectLink("no link here")).toBeNull();
    expect(detectLink("http://127.0.0.1:8080/clip.mp4")?.url).toBe("http://127.0.0.1:8080/clip.mp4");
    expect(detectLink("https://www.instagram.com/stories/a/1/")?.note).toMatch(/login/);
  });
});
