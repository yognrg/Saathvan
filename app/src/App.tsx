import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Api } from "./lib/api";
import { toAppError } from "./lib/api";
import type { AppError, EngineStatus, Job, ProbeResult, Selection, Settings as SettingsT } from "./lib/types";
import { Icon } from "./components/Icon";
import { Button, Toasts, type ToastMessage } from "./components/ui";
import { Home } from "./screens/Home";
import { Preview } from "./screens/Preview";
import { Downloads } from "./screens/Downloads";
import { Settings } from "./screens/Settings";
import { FirstRun } from "./screens/FirstRun";
import { SPONSOR_CONTACT } from "./sponsors";

type Screen = "home" | "preview" | "downloads" | "settings";

function useTheme(theme: SettingsT["theme"] | undefined) {
  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const dark = theme === "dark" || (theme !== "light" && media.matches);
      document.documentElement.dataset.theme = dark ? "dark" : "light";
    };
    apply();
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [theme]);
}

function useOnline() {
  const [online, setOnline] = useState(navigator.onLine);
  useEffect(() => {
    const on = () => setOnline(true);
    const off = () => setOnline(false);
    window.addEventListener("online", on);
    window.addEventListener("offline", off);
    return () => {
      window.removeEventListener("online", on);
      window.removeEventListener("offline", off);
    };
  }, []);
  return online;
}

export function App({ api, demo = false }: { api: Api; demo?: boolean }) {
  const [screen, setScreen] = useState<Screen>("home");
  const [settings, setSettings] = useState<SettingsT | null>(null);
  const [engines, setEngines] = useState<EngineStatus[] | null>(null);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [probe, setProbe] = useState<ProbeResult | null>(null);
  const [probing, setProbing] = useState(false);
  const [probeError, setProbeError] = useState<AppError | null>(null);
  const [lastText, setLastText] = useState("");
  const [downloadsTab, setDownloadsTab] = useState<"queue" | "history">("queue");
  const [toasts, setToasts] = useState<ToastMessage[]>([]);
  const probeId = useRef<string | null>(null);
  const online = useOnline();
  useTheme(settings?.theme);

  const toast = useCallback((text: string, action?: ToastMessage["action"]) => {
    const id = Date.now() + Math.random();
    setToasts((t) => [...t.slice(-2), { id, text, action }]);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 4000);
  }, []);

  useEffect(() => {
    api.getSettings().then(setSettings);
    api.engineStatus().then(setEngines);
    api.listJobs().then(setJobs);
    const offJobs = api.onJobUpdate((job) =>
      setJobs((prev) => {
        const i = prev.findIndex((j) => j.id === job.id);
        if (i === -1) return [job, ...prev];
        const next = prev.slice();
        next[i] = job;
        return next;
      }),
    );
    const offEngines = api.onEnginesUpdated(setEngines);
    return () => {
      offJobs.then((f) => f());
      offEngines.then((f) => f());
    };
  }, [api]);

  // Tell the user when a download finishes or fails, wherever they are.
  const seen = useRef(new Map<string, Job["status"]>());
  useEffect(() => {
    for (const j of jobs) {
      const before = seen.current.get(j.id);
      if (before && before !== j.status) {
        if (j.status === "done") {
          const file = j.files.find((f) => !f.endsWith(".txt")) ?? j.files[0];
          toast(`Saved: ${j.title}`, file ? { label: "Open", run: () => api.openPath(file).catch(() => {}) } : undefined);
        } else if (j.status === "failed") {
          toast(`Couldn't save ${j.title}`, { label: "View", run: () => setScreen("downloads") });
        }
      }
      seen.current.set(j.id, j.status);
    }
  }, [jobs, api, toast]);

  const hasFfmpeg = engines?.some((e) => e.name === "ffmpeg" && e.source !== "missing") ?? true;
  // Without FFmpeg, MP3 can't be made, so preselect M4A instead.
  const effectiveSettings = useMemo(
    () => (settings && !hasFfmpeg && settings.audioFormat === "mp3" ? { ...settings, audioFormat: "m4a" as const } : settings),
    [settings, hasFfmpeg],
  );

  const saveSettings = async (next: SettingsT) => {
    setSettings(next);
    try {
      setSettings(await api.saveSettings(next));
    } catch (e) {
      toast(toAppError(e).message);
    }
  };

  const startProbe = useCallback(
    async (text: string) => {
      const id = crypto.randomUUID();
      probeId.current = id;
      setLastText(text);
      setProbing(true);
      setProbeError(null);
      try {
        const result = await api.probeLink(text, id);
        if (probeId.current !== id) return;
        setProbe(result);
        setScreen("preview");
      } catch (e) {
        if (probeId.current !== id) return;
        const err = toAppError(e);
        if (err.kind !== "cancelled") setProbeError(err);
      } finally {
        if (probeId.current === id) {
          setProbing(false);
          probeId.current = null;
        }
      }
    },
    [api],
  );

  const cancelProbe = () => {
    if (probeId.current) api.cancelProbe(probeId.current);
    probeId.current = null;
    setProbing(false);
  };

  const download = async (selections: Selection[]) => {
    if (!probe) return;
    try {
      await api.startDownload({ probe, selections });
      setLastText("");
      setProbe(null);
      setDownloadsTab("queue");
      setScreen("downloads");
    } catch (e) {
      toast(toAppError(e).message);
    }
  };

  // Escape goes back from Preview; Cmd/Ctrl+, opens Settings.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (document.querySelector(".dialog")) return;
      if (e.key === "Escape" && screen === "preview") setScreen("home");
      if ((e.metaKey || e.ctrlKey) && e.key === ",") {
        e.preventDefault();
        setScreen("settings");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [screen]);

  if (!settings || !effectiveSettings) {
    return <div className="app" aria-busy="true" />;
  }

  const activeCount = jobs.filter((j) => j.status === "running" || j.status === "queued").length;
  const isDark = settings.theme === "dark" || (settings.theme === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
  const go = (target: Screen, tab?: "queue" | "history") => {
    if (tab) setDownloadsTab(tab);
    setScreen(target);
  };
  const current = (target: Screen, tab?: "queue" | "history") =>
    (target === screen || (target === "home" && screen === "preview")) && (!tab || tab === downloadsTab) ? "page" : undefined;

  const crumbs: string[] =
    screen === "home"
      ? ["Paste a link"]
      : screen === "preview"
        ? ["Paste a link", probe?.link.platformName ?? "Preview"]
        : screen === "downloads"
          ? ["Downloads", downloadsTab === "queue" ? "Queue" : "History"]
          : ["Settings"];

  return (
    <div className={`app ${screen === "preview" ? "has-actionbar" : ""}`}>
      <aside className="sidebar">
        <button type="button" className="brand" onClick={() => go("home")} aria-label="Saathvan home">
          <img src="/logo.svg" alt="" />
          <span aria-hidden>Saathvan</span>
        </button>
        <nav className="nav" aria-label="Main">
          <button type="button" className="nav-item" aria-current={current("home")} onClick={() => go("home")}>
            <Icon name="link" />
            <span className="nav-label">Paste a link</span>
          </button>
          <button type="button" className="nav-item" aria-current={current("downloads", "queue")} onClick={() => go("downloads", "queue")}>
            <Icon name="download" />
            <span className="nav-label">Downloads</span>
            {activeCount > 0 && (
              <span className="count live" aria-label={`${activeCount} active`}>
                {activeCount}
              </span>
            )}
          </button>
          <button type="button" className="nav-item" aria-current={current("downloads", "history")} onClick={() => go("downloads", "history")}>
            <Icon name="history" />
            <span className="nav-label">History</span>
          </button>
          <button type="button" className="nav-item" aria-current={current("settings")} onClick={() => go("settings")}>
            <Icon name="settings" />
            <span className="nav-label">Settings</span>
          </button>
        </nav>
        <div className="sidebar-foot">
          <button type="button" className="nav-item" onClick={() => api.openUrl(SPONSOR_CONTACT)}>
            <Icon name="megaphone" />
            <span className="nav-label">Sponsor a slot</span>
          </button>
          <button type="button" className="nav-item" onClick={() => api.openUrl("https://github.com/yognrg/Saathvan/issues/new/choose")}>
            <Icon name="bug" />
            <span className="nav-label">Report a problem</span>
          </button>
        </div>
      </aside>

      <div className="content">
        <header className="topbar">
          <nav className="crumbs" aria-label="You are here">
            {crumbs.map((c, i) =>
              i === crumbs.length - 1 ? (
                <span key={c} aria-current="page">
                  {c}
                </span>
              ) : (
                <span key={c} style={{ display: "contents" }}>
                  <button type="button" onClick={() => go(i === 0 && screen === "preview" ? "home" : screen)}>
                    {c}
                  </button>
                  <span aria-hidden>/</span>
                </span>
              ),
            )}
          </nav>
          <Button
            variant="ghost"
            size="sm"
            iconOnly
            icon={isDark ? "sun" : "moon"}
            onClick={() => saveSettings({ ...settings, theme: isDark ? "light" : "dark" })}
          >
            {isDark ? "Use light theme" : "Use dark theme"}
          </Button>
        </header>

        <main className="main">
          {demo && (
            <div className="screen" style={{ paddingBottom: 0 }}>
              <div className="banner" role="status">
                <Icon name="info" />
                <span className="t-small">
                  <span className="t-strong">Demo mode.</span> This is running in a browser, so every link shows sample data and nothing is downloaded. Use the
                  desktop app for real downloads.
                </span>
              </div>
            </div>
          )}
          {!online && screen !== "home" && (
            <div className="screen" style={{ paddingBottom: 0 }}>
              <div className="banner" role="status">
                <Icon name="offline" />
                <span className="t-small">You're offline. Downloads will fail until you reconnect.</span>
              </div>
            </div>
          )}
          {screen === "home" && (
            <Home
              api={api}
              loading={probing}
              error={probeError}
              offline={!online}
              initialText={lastText}
              clipboardSuggestion={settings.clipboardSuggestion}
              onSubmit={startProbe}
              onCancel={cancelProbe}
            />
          )}
          {screen === "preview" && probe && (
            <Preview probe={probe} settings={effectiveSettings} hasFfmpeg={hasFfmpeg} onBack={() => setScreen("home")} onDownload={download} />
          )}
          {screen === "downloads" && (
            <Downloads
              api={api}
              jobs={jobs}
              tab={downloadsTab}
              onTab={setDownloadsTab}
              onPasteNew={() => setScreen("home")}
              onClearFinished={() => api.clearFinishedJobs().then(() => api.listJobs()).then(setJobs)}
              toast={toast}
            />
          )}
          {screen === "settings" && (
            <Settings api={api} settings={settings} engines={engines} onChange={saveSettings} onEngines={setEngines} toast={toast} />
          )}
        </main>
      </div>

      <Toasts toasts={toasts} />
      {!settings.firstRunAccepted && <FirstRun onAccept={() => saveSettings({ ...settings, firstRunAccepted: true })} />}
    </div>
  );
}
