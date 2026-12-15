"use client";

import { useEffect, useRef, useState } from "react";

// The download server (server/, deployed on Render). Set NEXT_PUBLIC_API_URL in Vercel.
const API = (process.env.NEXT_PUBLIC_API_URL || "").replace(/\/+$/, "");

type Item = {
  id: string;
  kind: "video" | "audio" | "thumbnail" | "subtitles" | "image" | "gif";
  label: string;
  detail: string;
  formats: string[];
  qualities: { id: string; label: string; sizeBytes: number | null }[];
  languages?: string[];
  preview?: string | null;
};

type Post = {
  url: string;
  platformName: string;
  title: string;
  creator: string | null;
  thumbnail: string | null;
  items: Item[];
};

type Job = {
  id: string;
  state: "queued" | "running" | "done" | "error";
  progress: number | null;
  note: string;
  files: { name: string; size: number }[];
  error: string | null;
};

type Problem = { message: string; detail?: string };

async function call<T>(path: string, init?: RequestInit): Promise<T> {
  let res: Response;
  try {
    res = await fetch(`${API}${path}`, { ...init, headers: { "Content-Type": "application/json", ...init?.headers } });
  } catch {
    throw { message: "Couldn't reach the download server. It may be starting up; try again in a few seconds." } as Problem;
  }
  const body = await res.json().catch(() => null);
  if (!res.ok) {
    const d = body?.detail;
    throw { message: (d && typeof d === "object" && d.message) || "Something went wrong. Try again.", detail: d?.detail } as Problem;
  }
  return body as T;
}

function formatBytes(n: number | null | undefined): string {
  if (!n) return "";
  const units = ["B", "KB", "MB", "GB"];
  let i = 0;
  let v = n;
  while (v >= 1000 && i < units.length - 1) {
    v /= 1000;
    i++;
  }
  return `${v < 10 && i > 0 ? v.toFixed(1) : Math.round(v)} ${units[i]}`;
}

/** "4K" is 2160; other labels start with their height, like "1080p HD". */
function labelHeight(label: string): number {
  return label.startsWith("4K") ? 2160 : parseInt(label, 10) || 0;
}

const LANGS = typeof Intl !== "undefined" && "DisplayNames" in Intl ? new Intl.DisplayNames(["en"], { type: "language" }) : null;
const languageName = (code: string) => {
  try {
    return LANGS?.of(code) ?? code;
  } catch {
    return code;
  }
};

export function Downloader() {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [post, setPost] = useState<Post | null>(null);
  const [problem, setProblem] = useState<Problem | null>(null);
  // The free server sleeps when nobody uses it. Wake it as soon as the page
  // opens, so it's ready by the time someone has pasted a link.
  const [awake, setAwake] = useState(false);
  const [seconds, setSeconds] = useState(0);

  useEffect(() => {
    if (!API) return;
    let stopped = false;
    const ping = () => {
      if (document.visibilityState !== "visible") return;
      fetch(`${API}/health`, { cache: "no-store" })
        .then((r) => !stopped && r.ok && setAwake(true))
        .catch(() => {});
    };
    ping();
    const keep = setInterval(ping, 10 * 60 * 1000);
    return () => {
      stopped = true;
      clearInterval(keep);
    };
  }, []);

  useEffect(() => {
    if (!busy) return;
    setSeconds(0);
    const tick = setInterval(() => setSeconds((s) => s + 1), 1000);
    return () => clearInterval(tick);
  }, [busy]);

  if (!API) {
    return (
      <div className="dl-card dl-note" role="status">
        Downloads aren't switched on for this site yet. The download server needs to be deployed first.
      </div>
    );
  }

  async function preview(e?: React.FormEvent) {
    e?.preventDefault();
    if (!text.trim() || busy) return;
    setBusy(true);
    setProblem(null);
    setPost(null);
    try {
      setPost(await call<Post>("/api/probe", { method: "POST", body: JSON.stringify({ url: text.trim() }) }));
      setAwake(true);
    } catch (p) {
      setProblem(p as Problem);
    } finally {
      setBusy(false);
    }
  }

  async function paste() {
    try {
      const t = await navigator.clipboard.readText();
      if (t) setText(t.trim());
    } catch {
      /* Clipboard permission refused: typing or Ctrl V still works. */
    }
  }

  return (
    <div className="dl">
      <form className="dl-field" onSubmit={preview}>
        <input
          type="text"
          inputMode="url"
          aria-label="Post link"
          placeholder="Paste a link from YouTube, Instagram, X, Pinterest…"
          value={text}
          onChange={(e) => setText(e.target.value)}
          autoComplete="off"
          spellCheck={false}
        />
        {!text && (
          <button type="button" className="btn btn-ghost btn-sm" onClick={paste}>
            Paste
          </button>
        )}
        <button type="submit" className="btn btn-primary btn-sm" disabled={!text.trim() || busy}>
          {busy ? "Looking…" : "Preview"}
        </button>
      </form>

      {busy && (
        <p className="caption dl-status" role="status">
          {seconds < 5
            ? "Fetching the post…"
            : !awake
              ? `Waking up the download server (${seconds}s). After a quiet spell this takes up to a minute; the next previews are quicker.`
              : `Still working (${seconds}s). Some platforms are slow to answer.`}
        </p>
      )}

      {problem && (
        <div className="dl-card dl-problem" role="alert">
          <p>{problem.message}</p>
          {problem.detail && (
            <details>
              <summary>Details</summary>
              <code>{problem.detail}</code>
            </details>
          )}
        </div>
      )}

      {post && <PostCard post={post} />}
    </div>
  );
}

function PostCard({ post }: { post: Post }) {
  const [running, setRunning] = useState<string | null>(null);
  return (
    <section className="dl-card" aria-label="What this post offers">
      <header className="dl-post">
        {post.thumbnail && <img src={post.thumbnail} alt="" referrerPolicy="no-referrer" />}
        <div>
          <p className="overline">{post.platformName}</p>
          <h3 className="dl-title">{post.title}</h3>
          {post.creator && <p className="caption">{post.creator}</p>}
        </div>
      </header>
      <ul className="dl-items">
        {post.items.map((item) => (
          <ItemRow key={item.id} url={post.url} item={item} locked={running !== null && running !== item.id} onRunning={(on) => setRunning(on ? item.id : null)} />
        ))}
      </ul>
    </section>
  );
}

function ItemRow({ url, item, locked, onRunning }: { url: string; item: Item; locked: boolean; onRunning: (on: boolean) => void }) {
  const [format, setFormat] = useState(item.formats[0] ?? null);
  // Start at 1080p or the best below it; 4K files are large and slow.
  const [quality, setQuality] = useState(item.qualities.find((q) => labelHeight(q.label) <= 1080)?.id ?? item.qualities[0]?.id ?? null);
  const [language, setLanguage] = useState(item.languages?.includes("en") ? "en" : item.languages?.[0] ?? null);
  const [job, setJob] = useState<Job | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => () => {
    if (timer.current) clearTimeout(timer.current);
  }, []);

  const active = job !== null && (job.state === "queued" || job.state === "running");

  function save(j: Job) {
    j.files.forEach((_, n) => {
      const a = document.createElement("a");
      a.href = `${API}/api/downloads/${j.id}/file?n=${n}`;
      a.rel = "noopener";
      document.body.appendChild(a);
      a.click();
      a.remove();
    });
  }

  async function poll(id: string) {
    try {
      const j = await call<Job>(`/api/downloads/${id}`);
      setJob(j);
      if (j.state === "done") {
        onRunning(false);
        save(j);
      } else if (j.state === "error") {
        onRunning(false);
        setProblem(j.error);
      } else {
        timer.current = setTimeout(() => poll(id), 800);
      }
    } catch (p) {
      onRunning(false);
      setJob(null);
      setProblem((p as Problem).message);
    }
  }

  async function start() {
    setProblem(null);
    onRunning(true);
    try {
      const j = await call<Job>("/api/downloads", {
        method: "POST",
        body: JSON.stringify({ url, item: item.id, format, quality: item.kind === "video" ? quality : null, language }),
      });
      setJob(j);
      poll(j.id);
    } catch (p) {
      onRunning(false);
      setProblem((p as Problem).message);
    }
  }

  const size = item.kind === "video" ? item.qualities.find((q) => q.id === quality)?.sizeBytes : null;
  const pct = job?.progress != null ? Math.round(job.progress * 100) : null;

  return (
    <li className="dl-item">
      <div className="dl-item-main">
        {item.preview && <img className="dl-thumb" src={item.preview} alt="" referrerPolicy="no-referrer" />}
        <div className="dl-item-text">
          <p className="dl-item-label">{item.label}</p>
          <p className="caption">{[item.detail, size ? `about ${formatBytes(size)}` : ""].filter(Boolean).join(" · ")}</p>
        </div>
        <div className="dl-controls">
          {item.qualities.length > 1 && (
            <select aria-label={`${item.label} quality`} value={quality ?? ""} onChange={(e) => setQuality(e.target.value)} disabled={active}>
              {item.qualities.map((q) => (
                <option key={q.id} value={q.id}>
                  {q.label}
                  {q.sizeBytes ? ` · ${formatBytes(q.sizeBytes)}` : ""}
                </option>
              ))}
            </select>
          )}
          {item.languages && item.languages.length > 1 && (
            <select aria-label="Subtitle language" value={language ?? ""} onChange={(e) => setLanguage(e.target.value)} disabled={active}>
              {item.languages.map((l) => (
                <option key={l} value={l}>
                  {languageName(l)}
                </option>
              ))}
            </select>
          )}
          {item.formats.length > 1 && (
            <div className="dl-chips" role="group" aria-label={`${item.label} format`}>
              {item.formats.map((f) => (
                <button key={f} type="button" className="dl-chip" aria-pressed={format === f} onClick={() => setFormat(f)} disabled={active}>
                  {f.toUpperCase()}
                </button>
              ))}
            </div>
          )}
          <button type="button" className="btn btn-secondary btn-sm" onClick={start} disabled={active || locked}>
            {active ? "Saving…" : "Download"}
          </button>
        </div>
      </div>
      {active && (
        <div className="dl-progress" role="status">
          <div className="dl-bar" aria-hidden>
            <span style={{ width: `${pct ?? 8}%` }} className={pct == null ? "indeterminate" : undefined} />
          </div>
          <span className="caption">{job?.state === "queued" ? "Waiting for a free slot…" : pct != null && job?.note === "Downloading" ? `${pct}%` : `${job?.note || "Working"}…`}</span>
        </div>
      )}
      {job?.state === "done" && (
        <p className="caption dl-done">
          Saved to your downloads.{" "}
          <button type="button" className="link" onClick={() => save(job)}>
            Download again
          </button>
        </p>
      )}
      {problem && (
        <p className="dl-error" role="alert">
          {problem}
        </p>
      )}
    </li>
  );
}
