// Mirrors src-tauri/src/model.rs, errors.rs, settings.rs and engines.rs.

export type Platform =
  | "youtube"
  | "instagram"
  | "x"
  | "pinterest"
  | "facebook"
  | "reddit"
  | "threads"
  | "linkedin"
  | "snapchat"
  | "vimeo"
  | "twitch"
  | "soundcloud"
  | "tumblr"
  | "tiktok"
  | "other";

export type Release = "v1" | "v1.1" | "v1.2";

export interface LinkInfo {
  url: string;
  platform: Platform;
  platformName: string;
  release: Release;
  note: string | null;
}

export type ItemKind = "video" | "audio" | "image" | "gif" | "thumbnail" | "subtitles" | "caption";
export type EngineKind = "yt-dlp" | "gallery-dl" | "local";

export interface QualityOption {
  id: string;
  label: string;
  height: number | null;
  sizeBytes: number | null;
}

export interface MediaItem {
  id: string;
  kind: ItemKind;
  title: string;
  previewUrl: string | null;
  qualities: QualityOption[];
  formats: string[];
  languages: string[];
  sizeBytes: number | null;
  width: number | null;
  height: number | null;
  duration: number | null;
  index: number | null;
  engine: EngineKind;
  sourceUrl: string;
}

export interface ProbeResult {
  link: LinkInfo;
  title: string;
  creator: string | null;
  creatorUrl: string | null;
  caption: string | null;
  sourceUrl: string;
  isCollection: boolean;
  items: MediaItem[];
}

export interface Selection {
  itemId: string;
  format: string;
  quality: string | null;
  language: string | null;
}

export interface DownloadRequest {
  probe: ProbeResult;
  selections: Selection[];
}

export type ErrorKind =
  | "private"
  | "login_required"
  | "removed"
  | "region_locked"
  | "unsupported"
  | "drm"
  | "rate_limited"
  | "network"
  | "no_media"
  | "engine_missing"
  | "disk"
  | "cancelled"
  | "unknown";

export interface AppError {
  kind: ErrorKind;
  message: string;
  detail: string | null;
}

export type JobStatus = "queued" | "running" | "done" | "failed" | "cancelled";

export interface Job {
  id: string;
  title: string;
  platform: Platform;
  sourceUrl: string;
  status: JobStatus;
  progress: number;
  stage: string | null;
  speed: number | null;
  eta: number | null;
  files: string[];
  folder: string | null;
  error: AppError | null;
  createdAt: number;
  finishedAt: number | null;
}

export interface HistoryEntry {
  id: string;
  title: string;
  platform: Platform;
  sourceUrl: string;
  creator: string | null;
  files: string[];
  folder: string | null;
  finishedAt: number;
}

export interface Settings {
  saveFolder: string;
  defaultQuality: string;
  audioFormat: "mp3" | "m4a";
  subtitleFormat: "srt" | "vtt";
  autoUpdateEngines: boolean;
  clipboardSuggestion: boolean;
  saveCredit: boolean;
  historyEnabled: boolean;
  cookiesBrowser: string | null;
  firstRunAccepted: boolean;
  theme: "system" | "light" | "dark";
}

export type EngineName = "yt-dlp" | "gallery-dl" | "ffmpeg";

export interface EngineStatus {
  name: EngineName;
  label: string;
  version: string | null;
  path: string | null;
  source: "managed" | "bundled" | "system" | "missing";
  canUpdate: boolean;
  hint: string | null;
}
