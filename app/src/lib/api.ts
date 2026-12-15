// The bridge to the Rust side. Outside Tauri (plain `npm run dev` in a browser)
// a mock stands in, so the interface can be designed and tested without engines.

import type {
  AppError,
  DownloadRequest,
  EngineStatus,
  HistoryEntry,
  Job,
  LinkInfo,
  ProbeResult,
  Settings,
} from "./types";

export interface Api {
  detectLink(text: string): Promise<LinkInfo | null>;
  probeLink(text: string, requestId: string): Promise<ProbeResult>;
  cancelProbe(requestId: string): Promise<void>;
  startDownload(request: DownloadRequest): Promise<Job>;
  listJobs(): Promise<Job[]>;
  cancelJob(id: string): Promise<void>;
  retryJob(id: string): Promise<Job | null>;
  clearFinishedJobs(): Promise<void>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<Settings>;
  searchHistory(query: string): Promise<HistoryEntry[]>;
  removeHistory(id: string): Promise<void>;
  clearHistory(): Promise<void>;
  engineStatus(): Promise<EngineStatus[]>;
  updateEngines(): Promise<EngineStatus[]>;
  openPath(path: string): Promise<void>;
  revealPath(path: string): Promise<void>;
  openSaveFolder(): Promise<void>;
  openUrl(url: string): Promise<void>;
  pickFolder(current: string): Promise<string | null>;
  readClipboard(): Promise<string | null>;
  onJobUpdate(cb: (job: Job) => void): Promise<() => void>;
  onEnginesUpdated(cb: (engines: EngineStatus[]) => void): Promise<() => void>;
}

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** Rust errors arrive as AppError objects; anything else is wrapped. */
export function toAppError(e: unknown): AppError {
  if (e && typeof e === "object" && "kind" in e && "message" in e) return e as AppError;
  return { kind: "unknown", message: String(e ?? "Something went wrong."), detail: null };
}

async function tauriApi(): Promise<Api> {
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const dialog = await import("@tauri-apps/plugin-dialog");
  const opener = await import("@tauri-apps/plugin-opener");
  const clipboard = await import("@tauri-apps/plugin-clipboard-manager");
  return {
    detectLink: (text) => invoke("detect_link", { text }),
    probeLink: (text, requestId) => invoke("probe_link", { text, requestId }),
    cancelProbe: (requestId) => invoke("cancel_probe", { requestId }),
    startDownload: (request) => invoke("start_download", { request }),
    listJobs: () => invoke("list_jobs"),
    cancelJob: (id) => invoke("cancel_job", { id }),
    retryJob: (id) => invoke("retry_job", { id }),
    clearFinishedJobs: () => invoke("clear_finished_jobs"),
    getSettings: () => invoke("get_settings"),
    saveSettings: (settings) => invoke("save_settings", { settings }),
    searchHistory: (query) => invoke("search_history", { query }),
    removeHistory: (id) => invoke("remove_history", { id }),
    clearHistory: () => invoke("clear_history"),
    engineStatus: () => invoke("engine_status"),
    updateEngines: () => invoke("update_engines"),
    openPath: (path) => invoke("open_path", { path }),
    revealPath: (path) => invoke("reveal_path", { path }),
    openSaveFolder: () => invoke("open_save_folder"),
    openUrl: (url) => opener.openUrl(url),
    pickFolder: async (current) => {
      const picked = await dialog.open({ directory: true, defaultPath: current || undefined });
      return typeof picked === "string" ? picked : null;
    },
    readClipboard: async () => {
      try {
        return await clipboard.readText();
      } catch {
        return null;
      }
    },
    onJobUpdate: (cb) => listen<Job>("job://update", (e) => cb(e.payload)),
    onEnginesUpdated: (cb) => listen<EngineStatus[]>("engines://updated", (e) => cb(e.payload)),
  };
}

let instance: Promise<Api> | null = null;

export function getApi(): Promise<Api> {
  if (!instance) {
    instance = isTauri ? tauriApi() : import("./mock").then((m) => m.createMockApi());
  }
  return instance;
}
