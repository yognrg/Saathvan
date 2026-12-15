//! Saathvan: a clean, local media downloader.
//!
//! Downloads run on the user's own device. Nothing is sent to a Saathvan server.

pub mod detect;
pub mod download;
pub mod engines;
pub mod errors;
pub mod files;
pub mod history;
pub mod model;
pub mod parse_gallerydl;
pub mod parse_ytdlp;
pub mod probe;
pub mod process;
pub mod settings;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;
use tokio_util::sync::CancellationToken;

use download::{Downloads, JobEnv, RunContext};
use engines::{EngineName, EngineStatus, Engines};
use errors::AppError;
use history::History;
use model::{DownloadRequest, HistoryEntry, Job, JobStatus, LinkInfo, ProbeResult};
use settings::Settings;

pub struct AppState {
    settings: Mutex<Settings>,
    settings_path: PathBuf,
    default_folder: PathBuf,
    engines: Engines,
    history: Mutex<History>,
    downloads: Arc<Downloads>,
    probes: Mutex<HashMap<String, CancellationToken>>,
    updating: tokio::sync::Mutex<()>,
}

impl AppState {
    fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    fn run_context(&self) -> RunContext {
        RunContext {
            ffmpeg: self.engines.ffmpeg(),
            cookies_browser: self.settings().cookies_browser,
        }
    }

    /// Only paths Saathvan saved, or the save folder itself, may be opened.
    fn may_open(&self, path: &Path) -> bool {
        let Ok(path) = path.canonicalize() else {
            return false;
        };
        let in_save_folder = Path::new(&self.settings().save_folder)
            .canonicalize()
            .map(|root| path.starts_with(root))
            .unwrap_or(false);
        let in_jobs = self.downloads.jobs().iter().any(|j| {
            j.files
                .iter()
                .chain(j.folder.iter())
                .any(|f| Path::new(f).canonicalize().ok().as_deref() == Some(&path))
        });
        let in_history = self.history.lock().unwrap().search("").iter().any(|h| {
            h.files
                .iter()
                .chain(h.folder.iter())
                .any(|f| Path::new(f).canonicalize().ok().as_deref() == Some(&path))
        });
        in_save_folder || in_jobs || in_history
    }
}

type Res<T> = Result<T, AppError>;

#[tauri::command]
fn detect_link(text: String) -> Option<LinkInfo> {
    detect::detect(&text)
}

#[tauri::command]
async fn probe_link(
    state: State<'_, Arc<AppState>>,
    text: String,
    request_id: String,
) -> Res<ProbeResult> {
    let token = CancellationToken::new();
    state
        .probes
        .lock()
        .unwrap()
        .insert(request_id.clone(), token.clone());
    let ctx = state.run_context();
    let result = probe::probe(&state.engines, &text, &ctx, &token).await;
    state.probes.lock().unwrap().remove(&request_id);
    result
}

#[tauri::command]
fn cancel_probe(state: State<'_, Arc<AppState>>, request_id: String) {
    if let Some(t) = state.probes.lock().unwrap().remove(&request_id) {
        t.cancel();
    }
}

#[tauri::command]
fn start_download(state: State<'_, Arc<AppState>>, request: DownloadRequest) -> Res<Job> {
    if request.selections.is_empty() {
        return Err(AppError::other("Choose at least one item to download."));
    }
    Ok(state.downloads.enqueue(request))
}

#[tauri::command]
fn list_jobs(state: State<'_, Arc<AppState>>) -> Vec<Job> {
    state.downloads.jobs()
}

#[tauri::command]
fn cancel_job(state: State<'_, Arc<AppState>>, id: String) {
    state.downloads.cancel(&id);
}

#[tauri::command]
fn retry_job(state: State<'_, Arc<AppState>>, id: String) -> Option<Job> {
    state.downloads.retry(&id)
}

#[tauri::command]
fn clear_finished_jobs(state: State<'_, Arc<AppState>>) {
    state.downloads.clear_finished();
}

#[tauri::command]
fn get_settings(state: State<'_, Arc<AppState>>) -> Settings {
    state.settings()
}

#[tauri::command]
fn save_settings(state: State<'_, Arc<AppState>>, settings: Settings) -> Res<Settings> {
    let clean = settings.sanitized(&state.default_folder);
    settings::save(&state.settings_path, &clean).map_err(|e| AppError::other(e.to_string()))?;
    *state.settings.lock().unwrap() = clean.clone();
    Ok(clean)
}

#[tauri::command]
fn search_history(state: State<'_, Arc<AppState>>, query: String) -> Vec<HistoryEntry> {
    state.history.lock().unwrap().search(&query)
}

#[tauri::command]
fn remove_history(state: State<'_, Arc<AppState>>, id: String) -> Res<()> {
    state
        .history
        .lock()
        .unwrap()
        .remove(&id)
        .map_err(|e| AppError::other(e.to_string()))
}

#[tauri::command]
fn clear_history(state: State<'_, Arc<AppState>>) -> Res<()> {
    state
        .history
        .lock()
        .unwrap()
        .clear()
        .map_err(|e| AppError::other(e.to_string()))
}

#[tauri::command]
async fn engine_status(state: State<'_, Arc<AppState>>) -> Res<Vec<EngineStatus>> {
    Ok(state.engines.all_status().await)
}

#[tauri::command]
async fn update_engines(state: State<'_, Arc<AppState>>) -> Res<Vec<EngineStatus>> {
    let _guard = state.updating.lock().await;
    let mut first_error = None;
    for name in [EngineName::YtDlp, EngineName::GalleryDl] {
        if let Err(e) = state.engines.update(name).await {
            first_error.get_or_insert(e);
        }
    }
    match first_error {
        Some(e) => Err(e),
        None => Ok(state.engines.all_status().await),
    }
}

#[tauri::command]
fn open_path(app: AppHandle, state: State<'_, Arc<AppState>>, path: String) -> Res<()> {
    if !state.may_open(Path::new(&path)) {
        return Err(AppError::other("Saathvan can only open files it saved."));
    }
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| AppError::other(e.to_string()))
}

#[tauri::command]
fn reveal_path(app: AppHandle, state: State<'_, Arc<AppState>>, path: String) -> Res<()> {
    if !state.may_open(Path::new(&path)) {
        return Err(AppError::other("Saathvan can only show files it saved."));
    }
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| AppError::other(e.to_string()))
}

#[tauri::command]
fn open_save_folder(app: AppHandle, state: State<'_, Arc<AppState>>) -> Res<()> {
    let folder = state.settings().save_folder;
    std::fs::create_dir_all(&folder).map_err(|e| AppError::other(e.to_string()))?;
    app.opener()
        .open_path(folder, None::<&str>)
        .map_err(|e| AppError::other(e.to_string()))
}

/// Runs queued jobs one after another for the life of the app.
async fn worker(state: Arc<AppState>, mut rx: tokio::sync::mpsc::UnboundedReceiver<String>) {
    while let Some(id) = rx.recv().await {
        let settings = state.settings();
        let env = JobEnv {
            engines: &state.engines,
            save_folder: PathBuf::from(&settings.save_folder),
            save_credit: settings.save_credit,
            ctx: state.run_context(),
        };
        let Some(job) = download::run_next(&state.downloads, &id, &env).await else {
            continue;
        };
        if job.status == JobStatus::Done && settings.history_enabled {
            if let Some(req) = state.downloads.request(&id) {
                let _ = state
                    .history
                    .lock()
                    .unwrap()
                    .add(download::history_entry(&job, &req));
            }
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let data_dir = app.path().app_data_dir()?;
            let default_folder = app
                .path()
                .download_dir()
                .or_else(|_| app.path().home_dir())?
                .join("Saathvan");
            let settings_path = config_dir.join("settings.json");
            let settings = settings::load(&settings_path, &default_folder);

            let handle = app.handle().clone();
            let (downloads, rx) = Downloads::new(Arc::new(move |job: &Job| {
                let _ = handle.emit("job://update", job);
            }));
            let state = Arc::new(AppState {
                settings: Mutex::new(settings.clone()),
                settings_path,
                default_folder,
                engines: Engines::new(data_dir.join("engines")),
                history: Mutex::new(History::load(data_dir.join("history.json"))),
                downloads,
                probes: Mutex::default(),
                updating: tokio::sync::Mutex::new(()),
            });
            app.manage(state.clone());
            tauri::async_runtime::spawn(worker(state.clone(), rx));

            // Keep engines current so platform fixes arrive without reinstalling.
            if settings.auto_update_engines {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let _guard = state.updating.lock().await;
                    for name in [EngineName::YtDlp, EngineName::GalleryDl] {
                        if let Err(e) = state.engines.update(name).await {
                            eprintln!(
                                "Saathvan: could not update {}: {:?}",
                                name.label(),
                                e.detail
                            );
                        }
                    }
                    let _ = handle.emit("engines://updated", state.engines.all_status().await);
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            detect_link,
            probe_link,
            cancel_probe,
            start_download,
            list_jobs,
            cancel_job,
            retry_job,
            clear_finished_jobs,
            get_settings,
            save_settings,
            search_history,
            remove_history,
            clear_history,
            engine_status,
            update_engines,
            open_path,
            reveal_path,
            open_save_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Saathvan");
}
