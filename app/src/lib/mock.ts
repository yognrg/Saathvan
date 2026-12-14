// Browser-only stand-in for the Rust side. Uses made-up posts and neutral
// placeholder art: never real or copyrighted media.

import type { Api } from "./api";
import { detectLink } from "./detect";
import type { AppError, EngineStatus, HistoryEntry, Job, MediaItem, ProbeResult, Settings } from "./types";

const tile = (label: string, w = 640, h = 360, shade = "#d9d9d9") =>
  "data:image/svg+xml;utf8," +
  encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}"><rect width="100%" height="100%" fill="${shade}"/>` +
      `<text x="50%" y="50%" fill="#545454" font-family="sans-serif" font-size="${Math.round(h / 9)}" text-anchor="middle" dominant-baseline="middle">${label}</text></svg>`,
  );

const base = (over: Partial<MediaItem>): MediaItem => ({
  id: "x",
  kind: "video",
  title: "",
  previewUrl: null,
  qualities: [],
  formats: [],
  languages: [],
  sizeBytes: null,
  width: null,
  height: null,
  duration: null,
  index: null,
  engine: "yt-dlp",
  sourceUrl: "",
  ...over,
});

function sampleProbe(text: string): ProbeResult {
  const link = detectLink(text)!;
  if (["instagram", "pinterest", "x", "threads"].includes(link.platform)) {
    const items: MediaItem[] = [1, 2, 3, 4].map((n) =>
      base({
        id: `f${n}`,
        kind: n === 3 ? "video" : "image",
        title: `${n === 3 ? "Video" : "Photo"} ${n}`,
        previewUrl: tile(`${n}`, 1080, 1350, ["#d9d9d9", "#cfcfcf", "#c4c4c4", "#e2e2e2"][n - 1]),
        formats: n === 3 ? ["mp4"] : ["jpg"],
        width: 1080,
        height: 1350,
        index: n,
        engine: "gallery-dl",
        sourceUrl: link.url,
      }),
    );
    items.splice(3, 0, base({ id: "f3-cover", kind: "thumbnail", title: "Cover of video 3", previewUrl: tile("cover", 1080, 1350, "#bdbdbd"), formats: ["jpg"], engine: "gallery-dl" }));
    items.push(base({ id: "caption", kind: "caption", title: "Caption and details", formats: ["txt"], engine: "local" }));
    return {
      link,
      title: "Studio sketches, part two",
      creator: "sample.creator",
      creatorUrl: null,
      caption: "Studio sketches, part two. Made with pencil and a lot of coffee.",
      sourceUrl: link.url,
      isCollection: true,
      items,
    };
  }
  const q = (h: number, mb: number) => ({ id: String(h), label: h >= 2160 ? `${h}p 4K` : h >= 720 ? `${h}p HD` : `${h}p`, height: h, sizeBytes: mb * 1e6 });
  const qualities = [q(2160, 412), q(1080, 96.4), q(720, 48.1), q(480, 22.7), q(360, 14.2)];
  return {
    link,
    title: "How we built a cardboard camera",
    creator: "Sample Maker Channel",
    creatorUrl: null,
    caption: "A short build log of a pinhole camera made from cardboard.",
    sourceUrl: link.url,
    isCollection: false,
    items: [
      base({ id: "video", kind: "video", title: "How we built a cardboard camera", previewUrl: tile("16:9 video"), qualities, formats: ["mp4"], sizeBytes: qualities[0].sizeBytes, duration: 754, width: 3840, height: 2160, sourceUrl: link.url }),
      base({ id: "audio", kind: "audio", title: "Audio only", previewUrl: tile("audio"), formats: ["mp3", "m4a"], duration: 754, sourceUrl: link.url }),
      base({ id: "thumbnail", kind: "thumbnail", title: "Thumbnail", previewUrl: tile("thumbnail", 1280, 720, "#cfcfcf"), formats: ["jpg"], width: 1280, height: 720, sourceUrl: link.url }),
      base({ id: "subtitles", kind: "subtitles", title: "Subtitles", formats: ["srt", "vtt"], languages: ["en", "hi", "mr"], sourceUrl: link.url }),
      base({ id: "caption", kind: "caption", title: "Caption and details", formats: ["txt"], engine: "local", sourceUrl: link.url }),
    ],
  };
}

export function createMockApi(): Api {
  let settings: Settings = {
    saveFolder: "/Users/you/Downloads/Saathvan",
    defaultQuality: "1080",
    audioFormat: "mp3",
    subtitleFormat: "srt",
    autoUpdateEngines: true,
    clipboardSuggestion: false,
    saveCredit: true,
    historyEnabled: true,
    cookiesBrowser: null,
    firstRunAccepted: new URLSearchParams(location.search).has("returning"),
    theme: (new URLSearchParams(location.search).get("theme") as Settings["theme"]) ?? "system",
  };
  const jobs: Job[] = [];
  let history: HistoryEntry[] = [
    { id: "h1", title: "Morning light timelapse", platform: "youtube", sourceUrl: "https://youtu.be/sample1", creator: "Sample Creator", files: [], folder: settings.saveFolder, finishedAt: Date.now() - 86_400_000 },
    { id: "h2", title: "Pottery wheel basics", platform: "instagram", sourceUrl: "https://www.instagram.com/p/sample2/", creator: "sample.studio", files: [], folder: settings.saveFolder, finishedAt: Date.now() - 3 * 86_400_000 },
  ];
  const listeners = new Set<(j: Job) => void>();
  const emit = (j: Job) => listeners.forEach((cb) => cb({ ...j }));
  const pending = new Map<string, () => void>();
  const delay = (ms: number) => new Promise((r) => setTimeout(r, ms));

  const run = (job: Job, failFirst: boolean) => {
    job.status = "running";
    job.stage = "Saving video";
    emit(job);
    const timer = setInterval(() => {
      if (job.status !== "running") return clearInterval(timer);
      job.progress = Math.min(1, job.progress + 0.07);
      job.speed = 4.2e6;
      job.eta = Math.round((1 - job.progress) * 20);
      if (failFirst && job.progress > 0.4) {
        clearInterval(timer);
        job.status = "failed";
        job.error = { kind: "network", message: "Couldn't reach the platform. Check your connection and retry.", detail: "Unable to download webpage: timed out" };
        job.stage = null;
      } else if (job.progress >= 1) {
        clearInterval(timer);
        job.status = "done";
        job.stage = null;
        job.speed = null;
        job.eta = null;
        job.finishedAt = Date.now();
        job.files = [`${settings.saveFolder}/${job.title} [sample].mp4`, `${settings.saveFolder}/${job.title} - details.txt`];
        history = [{ id: job.id, title: job.title, platform: job.platform, sourceUrl: job.sourceUrl, creator: null, files: job.files, folder: job.folder, finishedAt: Date.now() }, ...history];
      }
      emit(job);
    }, 250);
  };

  const engines: EngineStatus[] = [
    { name: "yt-dlp", label: "yt-dlp", version: "2026.12.01", path: "~/Library/Application Support/app.saathvan.desktop/engines/yt-dlp", source: "managed", canUpdate: true, hint: null },
    { name: "gallery-dl", label: "gallery-dl", version: "1.31.0", path: "/opt/homebrew/bin/gallery-dl", source: "system", canUpdate: false, hint: null },
    { name: "ffmpeg", label: "FFmpeg", version: "7.1", path: "/opt/homebrew/bin/ffmpeg", source: "system", canUpdate: false, hint: null },
  ];

  return {
    detectLink: async (text) => detectLink(text),
    probeLink: async (text, requestId) => {
      const cancelled = new Promise<never>((_, reject) => pending.set(requestId, () => reject({ kind: "cancelled", message: "Cancelled", detail: null } satisfies AppError)));
      await Promise.race([delay(900), cancelled]);
      pending.delete(requestId);
      const link = detectLink(text);
      if (!link) throw { kind: "unsupported", message: "That doesn't look like a link. Copy the post's link and paste it here.", detail: null } satisfies AppError;
      if (/private/.test(text)) throw { kind: "private", message: "This post is private. Saathvan only saves public posts.", detail: "[instagram] Account is private" } satisfies AppError;
      if (/removed/.test(text)) throw { kind: "removed", message: "This post has been removed or the link is wrong.", detail: "HTTP Error 404" } satisfies AppError;
      return sampleProbe(text);
    },
    cancelProbe: async (id) => pending.get(id)?.(),
    startDownload: async (req) => {
      const job: Job = { id: crypto.randomUUID(), title: req.probe.title, platform: req.probe.link.platform, sourceUrl: req.probe.sourceUrl, status: "queued", progress: 0, stage: "Waiting", speed: null, eta: null, files: [], folder: settings.saveFolder, error: null, createdAt: Date.now(), finishedAt: null };
      jobs.unshift(job);
      emit(job);
      setTimeout(() => run(job, /fail/.test(req.probe.link.url)), 300);
      return { ...job };
    },
    listJobs: async () => jobs.map((j) => ({ ...j })),
    cancelJob: async (id) => {
      const j = jobs.find((x) => x.id === id);
      if (j && (j.status === "running" || j.status === "queued")) {
        j.status = "cancelled";
        j.stage = null;
        j.error = { kind: "cancelled", message: "Download cancelled.", detail: null };
        emit(j);
      }
    },
    retryJob: async (id) => {
      const j = jobs.find((x) => x.id === id);
      if (!j) return null;
      Object.assign(j, { status: "queued", progress: 0, error: null, stage: "Waiting" });
      emit(j);
      setTimeout(() => run(j, false), 300);
      return { ...j };
    },
    clearFinishedJobs: async () => {
      for (let i = jobs.length - 1; i >= 0; i--) if (!["queued", "running"].includes(jobs[i].status)) jobs.splice(i, 1);
    },
    getSettings: async () => ({ ...settings }),
    saveSettings: async (s) => (settings = { ...s }),
    searchHistory: async (q) => {
      const words = q.toLowerCase().split(/\s+/).filter(Boolean);
      return history.filter((h) => words.every((w) => `${h.title} ${h.sourceUrl} ${h.creator ?? ""} ${h.platform}`.toLowerCase().includes(w)));
    },
    removeHistory: async (id) => void (history = history.filter((h) => h.id !== id)),
    clearHistory: async () => void (history = []),
    engineStatus: async () => engines,
    updateEngines: async () => (await delay(1200), engines),
    openPath: async (p) => console.info("open", p),
    revealPath: async (p) => console.info("reveal", p),
    openSaveFolder: async () => console.info("open folder", settings.saveFolder),
    openUrl: async (u) => void window.open(u, "_blank", "noopener"),
    pickFolder: async (current) => window.prompt("Save folder", current),
    readClipboard: async () => {
      try {
        return await navigator.clipboard.readText();
      } catch {
        return null;
      }
    },
    onJobUpdate: async (cb) => {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
    onEnginesUpdated: async () => () => {},
  };
}
