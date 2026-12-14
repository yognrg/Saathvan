import type { ItemKind, MediaItem, ProbeResult, Selection, Settings } from "./types";

export function formatBytes(bytes: number | null | undefined): string | null {
  if (bytes == null || !isFinite(bytes) || bytes <= 0) return null;
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  let n = bytes;
  while (n >= 1000 && i < units.length - 1) {
    n /= 1000;
    i++;
  }
  return `${n >= 100 || i === 0 ? Math.round(n) : n.toFixed(1)} ${units[i]}`;
}

export function formatDuration(seconds: number | null | undefined): string | null {
  if (seconds == null || !isFinite(seconds) || seconds <= 0) return null;
  const s = Math.round(seconds);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = String(s % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${sec}` : `${m}:${sec}`;
}

export function formatEta(seconds: number | null | undefined): string | null {
  if (seconds == null || seconds <= 0) return null;
  if (seconds < 60) return `${seconds}s left`;
  const m = Math.round(seconds / 60);
  return m < 60 ? `${m} min left` : `${Math.floor(m / 60)} h ${m % 60} min left`;
}

export function formatSpeed(bps: number | null | undefined): string | null {
  const b = formatBytes(bps);
  return b ? `${b}/s` : null;
}

export const KIND_LABEL: Record<ItemKind, string> = {
  video: "Video",
  audio: "Audio",
  image: "Photo",
  gif: "GIF",
  thumbnail: "Thumbnail",
  subtitles: "Subtitles",
  caption: "Caption",
};

export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

/** The quality to preselect: the user's default if the post has it, else the best one below it. */
export function pickQuality(item: MediaItem, defaultQuality: string): string | null {
  if (item.qualities.length === 0) return null;
  if (defaultQuality === "best") return item.qualities[0].id;
  const limit = Number(defaultQuality);
  const fit = item.qualities.find((q) => q.height != null && q.height <= limit);
  return (fit ?? item.qualities[item.qualities.length - 1]).id;
}

/** The format to preselect, honouring the audio and subtitle settings. */
export function pickFormat(item: MediaItem, settings: Pick<Settings, "audioFormat" | "subtitleFormat">): string {
  const prefer = item.kind === "audio" ? settings.audioFormat : item.kind === "subtitles" ? settings.subtitleFormat : null;
  if (prefer && item.formats.includes(prefer)) return prefer;
  return item.formats[0] ?? "original";
}

/** Items ticked when a preview opens: the main media and the caption, not extras. */
export function defaultSelected(probe: ProbeResult): Set<string> {
  const media = probe.items.filter((i) => ["video", "image", "gif"].includes(i.kind));
  if (media.length === 0) {
    const audio = probe.items.find((i) => i.kind === "audio");
    return new Set(audio ? [audio.id] : probe.items.slice(0, 1).map((i) => i.id));
  }
  if (probe.isCollection) return new Set(media.map((i) => i.id));
  return new Set([media[0].id]);
}

export function buildSelections(
  probe: ProbeResult,
  selected: Set<string>,
  choices: Record<string, Partial<Selection>>,
  settings: Pick<Settings, "audioFormat" | "subtitleFormat" | "defaultQuality">,
): Selection[] {
  return probe.items
    .filter((i) => selected.has(i.id))
    .map((i) => ({
      itemId: i.id,
      format: choices[i.id]?.format ?? pickFormat(i, settings),
      quality: choices[i.id]?.quality ?? pickQuality(i, settings.defaultQuality),
      language: choices[i.id]?.language ?? i.languages[0] ?? null,
    }));
}
