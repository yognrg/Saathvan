// A small copy of src-tauri/src/detect.rs, used only by the browser mock.

import type { LinkInfo, Platform, Release } from "./types";

const HOSTS: [Platform, string[]][] = [
  ["youtube", ["youtube.com", "youtu.be", "youtube-nocookie.com"]],
  ["instagram", ["instagram.com", "instagr.am"]],
  ["x", ["x.com", "twitter.com"]],
  ["pinterest", ["pin.it"]],
  ["facebook", ["facebook.com", "fb.watch", "fb.com"]],
  ["reddit", ["reddit.com", "redd.it"]],
  ["threads", ["threads.net", "threads.com"]],
  ["linkedin", ["linkedin.com", "lnkd.in"]],
  ["snapchat", ["snapchat.com"]],
  ["vimeo", ["vimeo.com"]],
  ["twitch", ["twitch.tv"]],
  ["soundcloud", ["soundcloud.com"]],
  ["tumblr", ["tumblr.com"]],
  ["tiktok", ["tiktok.com"]],
];

export const PLATFORM_NAMES: Record<Platform, string> = {
  youtube: "YouTube",
  instagram: "Instagram",
  x: "X",
  pinterest: "Pinterest",
  facebook: "Facebook",
  reddit: "Reddit",
  threads: "Threads",
  linkedin: "LinkedIn",
  snapchat: "Snapchat",
  vimeo: "Vimeo",
  twitch: "Twitch",
  soundcloud: "SoundCloud",
  tumblr: "Tumblr",
  tiktok: "TikTok",
  other: "Web page",
};

export function releaseFor(p: Platform): Release {
  if (["youtube", "instagram", "x", "pinterest", "facebook", "reddit"].includes(p)) return "v1";
  return p === "threads" ? "v1.1" : "v1.2";
}

const hostIs = (host: string, domain: string) => host === domain || host.endsWith(`.${domain}`);

export function platformForHost(host: string): Platform {
  const h = host.toLowerCase();
  if (h.split(".").includes("pinterest")) return "pinterest";
  for (const [p, domains] of HOSTS) if (domains.some((d) => hostIs(h, d))) return p;
  return "other";
}

export function detectLink(text: string): LinkInfo | null {
  const t = text.trim();
  // Links with a scheme are taken whole, so IP addresses and ports work.
  const m = t.match(/\bhttps?:\/\/[^\s<>"']+/i) ?? t.match(/\b((?:[a-z0-9-]+\.)+[a-z]{2,}(?::\d+)?(?:\/[^\s<>"']*)?)/i);
  if (!m) return null;
  const raw = m[0].replace(/[.,)\]!?]+$/, "");
  let url: URL;
  try {
    url = new URL(/^https?:\/\//i.test(raw) ? raw : `https://${raw}`);
  } catch {
    return null;
  }
  const platform = platformForHost(url.hostname);
  const release = releaseFor(platform);
  const path = url.pathname.toLowerCase();
  let note: string | null = null;
  if (platform === "instagram" && (path.startsWith("/stories") || path.includes("/highlights")))
    note = "Stories and highlights need a signed-in browser. Turn on login in Settings.";
  else if (platform === "threads") note = "Threads support is early and may miss some posts.";
  else if (platform === "tiktok") note = "TikTok is not available in every country, including India.";
  else if (platform === "other") note = "Best effort: Saathvan will look for media on this page.";
  else if (release !== "v1") note = "Early support: some posts may not work yet.";
  return { url: url.toString(), platform, platformName: PLATFORM_NAMES[platform], release, note };
}
