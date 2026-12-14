import { useEffect, useState } from "react";
import type { Api } from "../lib/api";
import type { HistoryEntry, Job } from "../lib/types";
import { PLATFORM_NAMES } from "../lib/detect";
import { fileName, formatEta, formatSpeed } from "../lib/format";
import { Icon } from "../components/Icon";
import { Button, Dialog } from "../components/ui";

interface Props {
  api: Api;
  jobs: Job[];
  tab: "queue" | "history";
  onTab: (t: "queue" | "history") => void;
  onPasteNew: () => void;
  onClearFinished: () => void;
  toast: (text: string) => void;
}

export function Downloads({ api, jobs, tab, onTab, onPasteNew, onClearFinished, toast }: Props) {
  const finished = jobs.some((j) => !["queued", "running"].includes(j.status));
  return (
    <div className="screen">
      <div className="toolbar">
        <h1 className="t-heading">Downloads</h1>
        <div className="segmented" role="tablist" aria-label="Downloads view">
          <button role="tab" id="tab-queue" aria-controls="panel-queue" aria-selected={tab === "queue"} onClick={() => onTab("queue")}>
            Queue
          </button>
          <button role="tab" id="tab-history" aria-controls="panel-history" aria-selected={tab === "history"} onClick={() => onTab("history")}>
            History
          </button>
        </div>
      </div>

      {tab === "queue" ? (
        <section id="panel-queue" role="tabpanel" aria-labelledby="tab-queue">
          {jobs.length === 0 ? (
            <div className="empty">
              <span className="icon-tile">
                <Icon name="download" />
              </span>
              <p className="t-title">Nothing downloading</p>
              <p className="t-small t-muted">Paste a link and your downloads will show up here.</p>
              <Button variant="primary" onClick={onPasteNew}>
                Paste a link
              </Button>
            </div>
          ) : (
            <>
              <div className="list">
                {jobs.map((job) => (
                  <JobRow key={job.id} job={job} api={api} toast={toast} />
                ))}
              </div>
              {finished && (
                <div className="toolbar" style={{ marginTop: 16 }}>
                  <span />
                  <Button variant="ghost" size="sm" onClick={onClearFinished}>
                    Clear finished
                  </Button>
                </div>
              )}
            </>
          )}
        </section>
      ) : (
        <section id="panel-history" role="tabpanel" aria-labelledby="tab-history">
          <History api={api} toast={toast} />
        </section>
      )}
    </div>
  );
}

function JobRow({ job, api, toast }: { job: Job; api: Api; toast: (t: string) => void }) {
  const pct = Math.round(job.progress * 100);
  const active = job.status === "running" || job.status === "queued";
  const failed = job.status === "failed";
  const primaryFile = job.files.find((f) => !f.endsWith(".txt")) ?? job.files[0];
  const open = (p: string, reveal = false) => (reveal ? api.revealPath(p) : api.openPath(p)).catch((e) => toast(e?.message ?? String(e)));

  const status =
    job.status === "queued"
      ? "Waiting in queue"
      : job.status === "running"
        ? [job.stage, `${pct}%`, formatSpeed(job.speed), formatEta(job.eta)].filter(Boolean).join(" · ")
        : job.status === "done"
          ? `Saved ${job.files.length} file${job.files.length === 1 ? "" : "s"}`
          : job.status === "cancelled"
            ? "Cancelled"
            : null;

  return (
    <div className="row">
      <div className="row-main">
        <div className="row-title">
          <span className="tag">{PLATFORM_NAMES[job.platform]}</span>
          <span className="t-title" title={job.title}>
            {job.title}
          </span>
        </div>
        {active && (
          <div className="bar" role="progressbar" aria-label={`${job.title} progress`} aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct}>
            <div style={{ width: `${pct}%` }} />
          </div>
        )}
        {failed && job.error ? (
          <div className="inline-error t-caption" role="alert">
            <Icon name="alert" />
            <div>
              <p className="t-caption">{job.error.message}</p>
              {job.error.detail && (
                <details className="details">
                  <summary>Details</summary>
                  <code>{job.error.detail}</code>
                </details>
              )}
            </div>
          </div>
        ) : (
          <p className="t-caption t-muted row-meta" aria-live={active ? "polite" : undefined}>
            {status}
            {job.status === "done" && primaryFile && <span>{fileName(primaryFile)}</span>}
          </p>
        )}
      </div>
      <div className="row-actions">
        {active && (
          <Button size="sm" icon="stop" onClick={() => api.cancelJob(job.id)}>
            Cancel
          </Button>
        )}
        {(failed || job.status === "cancelled") && (
          <Button size="sm" variant="primary" icon="retry" onClick={() => api.retryJob(job.id)}>
            Retry
          </Button>
        )}
        {job.status === "done" && primaryFile && (
          <>
            <Button size="sm" icon="folder" onClick={() => open(primaryFile, true)}>
              Show in folder
            </Button>
            <Button size="sm" variant="primary" icon="file" onClick={() => open(primaryFile)}>
              Open
            </Button>
          </>
        )}
      </div>
    </div>
  );
}

function History({ api, toast }: { api: Api; toast: (t: string) => void }) {
  const [query, setQuery] = useState("");
  const [entries, setEntries] = useState<HistoryEntry[] | null>(null);
  const [confirm, setConfirm] = useState(false);

  const refresh = () => api.searchHistory(query).then(setEntries);
  useEffect(() => {
    const t = setTimeout(refresh, 120);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [query]);

  return (
    <>
      <div className="toolbar">
        <label className="field" style={{ flex: 1 }}>
          <Icon name="search" />
          <span className="sr-only">Search history</span>
          <input type="search" placeholder="Search by title, creator or link" value={query} onChange={(e) => setQuery(e.target.value)} />
        </label>
        <Button variant="ghost" size="sm" icon="trash" onClick={() => setConfirm(true)} disabled={!entries?.length && !query}>
          Clear history
        </Button>
      </div>
      <p className="t-caption t-muted" style={{ marginBottom: 16 }}>
        History is stored only on this computer. Clearing it doesn't delete your files.
      </p>

      {entries === null ? (
        <div className="skeleton" style={{ height: 72 }} />
      ) : entries.length === 0 ? (
        <div className="empty">
          <span className="icon-tile">
            <Icon name="history" />
          </span>
          <p className="t-title">{query ? "No matches" : "No history yet"}</p>
          <p className="t-small t-muted">{query ? "Try another word from the title, creator or link." : "Finished downloads are listed here."}</p>
        </div>
      ) : (
        <div className="list">
          {entries.map((h) => (
            <div className="row" key={h.id}>
              <div className="row-main">
                <div className="row-title">
                  <span className="tag">{PLATFORM_NAMES[h.platform]}</span>
                  <span className="t-title" title={h.title}>
                    {h.title}
                  </span>
                </div>
                <p className="t-caption t-muted row-meta">
                  {h.creator && <span>{h.creator}</span>}
                  <span>{new Date(h.finishedAt).toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" })}</span>
                  <span>{h.files.length} file{h.files.length === 1 ? "" : "s"}</span>
                </p>
              </div>
              <div className="row-actions">
                <Button
                  size="sm"
                  icon="copy"
                  iconOnly
                  onClick={() => navigator.clipboard.writeText(h.sourceUrl).then(() => toast("Link copied"))}
                >
                  Copy link to {h.title}
                </Button>
                <Button size="sm" icon="trash" iconOnly onClick={() => api.removeHistory(h.id).then(refresh)}>
                  Remove {h.title} from history
                </Button>
                {(h.files[0] || h.folder) && (
                  <Button
                    size="sm"
                    icon="folder"
                    onClick={() => api.revealPath(h.files[0] ?? h.folder!).catch(() => toast("That file has moved or been deleted."))}
                  >
                    Show in folder
                  </Button>
                )}
              </div>
            </div>
          ))}
        </div>
      )}

      {confirm && (
        <Dialog
          title="Clear history?"
          onClose={() => setConfirm(false)}
          actions={
            <>
              <Button onClick={() => setConfirm(false)}>Keep history</Button>
              <Button
                variant="primary"
                onClick={() =>
                  api.clearHistory().then(() => {
                    setConfirm(false);
                    refresh();
                    toast("History cleared");
                  })
                }
              >
                Clear history
              </Button>
            </>
          }
        >
          <p className="t-small t-secondary">This removes the list of past downloads from this computer. Your saved files stay where they are.</p>
        </Dialog>
      )}
    </>
  );
}
