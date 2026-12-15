//! The download queue. Jobs run one after another; each job saves every selected item.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::engines::{EngineName, Engines};
use crate::errors::{classify, AppError, ErrorKind};
use crate::files::{credit_text, files_changed_since, safe_name, today, unique_path};
use crate::model::{
    now_ms, DownloadRequest, Engine, HistoryEntry, ItemKind, Job, JobStatus, MediaItem, Selection,
};
use crate::process::{command, run};

/// What a single engine run needs to know about the machine and settings.
#[derive(Debug, Clone, Default)]
pub struct RunContext {
    pub ffmpeg: Option<PathBuf>,
    pub cookies_browser: Option<String>,
}

pub const PROGRESS_PREFIX: &str = "SVPROG";
pub const FILE_PREFIX: &str = "SVFILE";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub downloaded: Option<f64>,
    pub total: Option<f64>,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
}

impl Progress {
    pub fn fraction(&self) -> Option<f64> {
        match (self.downloaded, self.total) {
            (Some(d), Some(t)) if t > 0.0 => Some((d / t).clamp(0.0, 1.0)),
            _ => None,
        }
    }
}

/// Reads a line printed by our `--progress-template`.
pub fn parse_progress(line: &str) -> Option<Progress> {
    let rest = line.trim().strip_prefix(PROGRESS_PREFIX)?;
    let mut parts = rest.split_whitespace().map(|p| p.parse::<f64>().ok());
    Some(Progress {
        downloaded: parts.next().flatten(),
        total: parts.next().flatten(),
        speed: parts.next().flatten(),
        eta: parts.next().flatten().map(|e| e.max(0.0) as u64),
    })
}

fn video_sort(quality: Option<&str>) -> String {
    match quality.and_then(|q| q.parse::<u32>().ok()) {
        Some(h) => format!("res:{h},ext:mp4:m4a"),
        None => "res,ext:mp4:m4a".into(),
    }
}

/// yt-dlp arguments for one selected item, without the program name.
pub fn ytdlp_args(
    item: &MediaItem,
    sel: &Selection,
    folder: &Path,
    ctx: &RunContext,
) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "--newline".into(),
        "--no-mtime".into(),
        "--no-playlist".into(),
        "--no-simulate".into(),
        "--progress".into(),
        "--progress-template".into(),
        format!(
            "download:{PROGRESS_PREFIX} %(progress.downloaded_bytes)s \
             %(progress.total_bytes,progress.total_bytes_estimate)s %(progress.speed)s %(progress.eta)s"
        ),
        "--print".into(),
        format!("after_move:{FILE_PREFIX} %(filepath)s"),
        "-P".into(),
        folder.to_string_lossy().into_owned(),
    ];
    let prefix = item.index.map(|i| format!("{i:03} - ")).unwrap_or_default();
    let name = format!("{prefix}%(title).150B [%(id)s]");
    let has_ffmpeg = ctx.ffmpeg.is_some();
    let format = sel.format.as_str();

    let is_audio = item.kind == ItemKind::Audio || matches!(format, "mp3" | "m4a");
    match item.kind {
        ItemKind::Thumbnail => {
            a.extend(["--skip-download".into(), "--write-thumbnail".into()]);
            if has_ffmpeg {
                a.extend(["--convert-thumbnails".into(), "jpg".into()]);
            }
            a.extend(["-o".into(), format!("thumbnail:{name}.%(ext)s")]);
        }
        ItemKind::Subtitles => {
            let lang = sel
                .language
                .clone()
                .or_else(|| item.languages.first().cloned())
                .unwrap_or_else(|| "en".into());
            a.extend([
                "--skip-download".into(),
                "--write-subs".into(),
                "--sub-langs".into(),
                lang,
                "--sub-format".into(),
                format!("{format}/best"),
            ]);
            if has_ffmpeg {
                a.extend(["--convert-subs".into(), format.into()]);
            }
            a.extend(["-o".into(), format!("subtitle:{name}.%(ext)s")]);
        }
        _ if is_audio => {
            if has_ffmpeg {
                a.extend([
                    "-f".into(),
                    "ba/b".into(),
                    "-x".into(),
                    "--audio-format".into(),
                    format.into(),
                    "--audio-quality".into(),
                    "0".into(),
                    "--embed-metadata".into(),
                ]);
            } else {
                a.extend(["-f".into(), "ba[ext=m4a]/ba/b".into()]);
            }
            // A name of its own: extracting audio deletes the downloaded source,
            // which must never be a video saved in the same job.
            a.extend(["-o".into(), format!("{name} (audio).%(ext)s")]);
        }
        _ => {
            a.extend(["-S".into(), video_sort(sel.quality.as_deref())]);
            if has_ffmpeg {
                a.extend([
                    "-f".into(),
                    "bv*+ba/b".into(),
                    "--merge-output-format".into(),
                    "mp4".into(),
                    "--embed-metadata".into(),
                ]);
                if format == "gif" {
                    a.extend(["--recode-video".into(), "gif".into()]);
                }
            } else {
                // Without FFmpeg only single-file formats can be saved.
                a.extend(["-f".into(), "b[ext=mp4]/b".into()]);
            }
            a.extend(["-o".into(), format!("{name}.%(ext)s")]);
        }
    }
    if let Some(ff) = &ctx.ffmpeg {
        a.extend([
            "--ffmpeg-location".into(),
            ff.to_string_lossy().into_owned(),
        ]);
    }
    if let Some(b) = &ctx.cookies_browser {
        a.extend(["--cookies-from-browser".into(), b.clone()]);
    }
    a.push("--".into());
    a.push(item.source_url.clone());
    a
}

/// gallery-dl arguments for files `indices` (1-based) of `url`; empty means every file.
pub fn gallerydl_args(url: &str, indices: &[u32], folder: &Path, ctx: &RunContext) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "--no-mtime".into(),
        "-D".into(),
        folder.to_string_lossy().into_owned(),
    ];
    if !indices.is_empty() {
        let list: Vec<String> = indices.iter().map(u32::to_string).collect();
        a.extend(["--range".into(), list.join(",")]);
    }
    if let Some(b) = &ctx.cookies_browser {
        a.extend(["--cookies-from-browser".into(), b.clone()]);
    }
    a.push("--".into());
    a.push(url.to_string());
    a
}

/// One engine run inside a job.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)] // A handful per job; boxing buys nothing.
pub enum Unit {
    YtDlp {
        item: MediaItem,
        sel: Selection,
    },
    GalleryFiles {
        url: String,
        indices: Vec<u32>,
    },
    GalleryGif {
        url: String,
        index: u32,
    },
    GalleryQueue {
        url: String,
    },
    DirectImage {
        url: String,
        stem: String,
        ext: String,
    },
}

impl Unit {
    fn label(&self) -> &'static str {
        match self {
            Unit::YtDlp { item, sel } => match item.kind {
                ItemKind::Thumbnail => "thumbnail",
                ItemKind::Subtitles => "subtitles",
                ItemKind::Audio => "audio",
                _ if matches!(sel.format.as_str(), "mp3" | "m4a") => "audio",
                ItemKind::Gif => "GIF",
                _ => "video",
            },
            Unit::GalleryFiles { .. } | Unit::GalleryQueue { .. } => "photos and videos",
            Unit::GalleryGif { .. } => "GIF",
            Unit::DirectImage { .. } => "cover",
        }
    }

    /// How many files this run is expected to produce, for progress.
    fn weight(&self) -> usize {
        match self {
            Unit::GalleryFiles { indices, .. } => indices.len().max(1),
            _ => 1,
        }
    }
}

/// Splits a request into engine runs. Gallery files are grouped into one run.
pub fn plan(req: &DownloadRequest) -> (Vec<Unit>, bool) {
    let items: HashMap<&str, &MediaItem> =
        req.probe.items.iter().map(|i| (i.id.as_str(), i)).collect();
    let mut units = Vec::new();
    let mut gallery: Vec<u32> = Vec::new();
    let mut wants_caption = false;
    for sel in &req.selections {
        let Some(item) = items.get(sel.item_id.as_str()) else {
            continue;
        };
        match (item.engine, item.kind) {
            (Engine::Local, _) => wants_caption = true,
            (Engine::YtDlp, _) => units.push(Unit::YtDlp {
                item: (*item).clone(),
                sel: sel.clone(),
            }),
            (Engine::GalleryDl, ItemKind::Thumbnail) => units.push(Unit::DirectImage {
                url: item.source_url.clone(),
                stem: safe_name(&format!("{} - {}", req.probe.title, item.title), 150),
                ext: item
                    .formats
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "jpg".into()),
            }),
            (Engine::GalleryDl, _) if item.id.starts_with('q') => units.push(Unit::GalleryQueue {
                url: item.source_url.clone(),
            }),
            (Engine::GalleryDl, _) => match item.index {
                Some(index) if sel.format == "gif" => units.push(Unit::GalleryGif {
                    url: item.source_url.clone(),
                    index,
                }),
                Some(index) => gallery.push(index),
                None => units.push(Unit::GalleryQueue {
                    url: item.source_url.clone(),
                }),
            },
        }
    }
    if !gallery.is_empty() {
        gallery.sort_unstable();
        gallery.dedup();
        units.insert(
            0,
            Unit::GalleryFiles {
                url: req.probe.link.url.clone(),
                indices: gallery,
            },
        );
    }
    (units, wants_caption)
}

/// The folder a job saves into: the save folder, or a sub-folder for collections.
pub fn job_folder(base: &Path, req: &DownloadRequest) -> PathBuf {
    let media = req
        .selections
        .iter()
        .filter(|s| s.item_id != "caption")
        .count();
    if req.probe.is_collection && media > 1 {
        base.join(safe_name(&req.probe.title, 80))
    } else {
        base.to_path_buf()
    }
}

pub type Emit = Arc<dyn Fn(&Job) + Send + Sync>;

#[derive(Default)]
struct QueueState {
    jobs: Vec<Job>,
    requests: HashMap<String, DownloadRequest>,
    tokens: HashMap<String, CancellationToken>,
}

pub struct Downloads {
    state: Mutex<QueueState>,
    tx: mpsc::UnboundedSender<String>,
    emit: Emit,
}

impl Downloads {
    pub fn new(emit: Emit) -> (Arc<Self>, mpsc::UnboundedReceiver<String>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (
            Arc::new(Self {
                state: Mutex::default(),
                tx,
                emit,
            }),
            rx,
        )
    }

    pub fn jobs(&self) -> Vec<Job> {
        self.state.lock().unwrap().jobs.clone()
    }

    pub fn job(&self, id: &str) -> Option<Job> {
        self.state
            .lock()
            .unwrap()
            .jobs
            .iter()
            .find(|j| j.id == id)
            .cloned()
    }

    pub fn request(&self, id: &str) -> Option<DownloadRequest> {
        self.state.lock().unwrap().requests.get(id).cloned()
    }

    fn update(&self, id: &str, f: impl FnOnce(&mut Job)) -> Option<Job> {
        let job = {
            let mut st = self.state.lock().unwrap();
            let job = st.jobs.iter_mut().find(|j| j.id == id)?;
            f(job);
            job.clone()
        };
        (self.emit)(&job);
        Some(job)
    }

    pub fn enqueue(&self, req: DownloadRequest) -> Job {
        let job = Job {
            id: uuid::Uuid::new_v4().to_string(),
            title: req.probe.title.clone(),
            platform: req.probe.link.platform,
            source_url: req.probe.source_url.clone(),
            status: JobStatus::Queued,
            progress: 0.0,
            stage: Some("Waiting".into()),
            speed: None,
            eta: None,
            files: vec![],
            folder: None,
            error: None,
            created_at: now_ms(),
            finished_at: None,
        };
        {
            let mut st = self.state.lock().unwrap();
            st.jobs.insert(0, job.clone());
            st.requests.insert(job.id.clone(), req);
        }
        (self.emit)(&job);
        let _ = self.tx.send(job.id.clone());
        job
    }

    pub fn cancel(&self, id: &str) {
        let token = self.state.lock().unwrap().tokens.get(id).cloned();
        match token {
            Some(t) => t.cancel(),
            None => {
                self.update(id, |j| {
                    if j.status == JobStatus::Queued {
                        j.status = JobStatus::Cancelled;
                        j.stage = None;
                        j.error = Some(AppError::new(ErrorKind::Cancelled, None));
                    }
                });
            }
        }
    }

    /// Puts a failed or cancelled job back in the queue without pasting again.
    pub fn retry(&self, id: &str) -> Option<Job> {
        let job = self.update(id, |j| {
            if matches!(j.status, JobStatus::Failed | JobStatus::Cancelled) {
                j.status = JobStatus::Queued;
                j.progress = 0.0;
                j.stage = Some("Waiting".into());
                j.error = None;
                j.finished_at = None;
            }
        })?;
        if job.status == JobStatus::Queued {
            let _ = self.tx.send(job.id.clone());
        }
        Some(job)
    }

    /// Removes finished, failed and cancelled jobs from the list.
    pub fn clear_finished(&self) {
        let mut st = self.state.lock().unwrap();
        let keep: Vec<Job> = st
            .jobs
            .drain(..)
            .filter(|j| matches!(j.status, JobStatus::Queued | JobStatus::Running))
            .collect();
        let ids: Vec<String> = keep.iter().map(|j| j.id.clone()).collect();
        st.requests.retain(|k, _| ids.contains(k));
        st.jobs = keep;
    }

    fn begin(&self, id: &str) -> Option<CancellationToken> {
        let token = CancellationToken::new();
        {
            let mut st = self.state.lock().unwrap();
            let job = st.jobs.iter_mut().find(|j| j.id == id)?;
            if job.status != JobStatus::Queued {
                return None;
            }
            job.status = JobStatus::Running;
            job.stage = Some("Starting".into());
            st.tokens.insert(id.to_string(), token.clone());
        }
        self.update(id, |_| {});
        Some(token)
    }

    fn finish(&self, id: &str, result: Result<(), AppError>) -> Option<Job> {
        self.state.lock().unwrap().tokens.remove(id);
        self.update(id, |j| {
            j.finished_at = Some(now_ms());
            j.speed = None;
            j.eta = None;
            j.stage = None;
            match result {
                Ok(()) => {
                    j.status = JobStatus::Done;
                    j.progress = 1.0;
                }
                Err(e) if e.kind == ErrorKind::Cancelled => {
                    j.status = JobStatus::Cancelled;
                    j.error = Some(e);
                }
                Err(e) => {
                    j.status = JobStatus::Failed;
                    j.error = Some(e);
                }
            }
        })
    }
}

/// Everything a job needs from the rest of the app.
pub struct JobEnv<'a> {
    pub engines: &'a Engines,
    pub save_folder: PathBuf,
    pub save_credit: bool,
    pub ctx: RunContext,
}

/// Runs the next queued job. Returns the finished job, if one ran.
pub async fn run_next(dl: &Downloads, id: &str, env: &JobEnv<'_>) -> Option<Job> {
    let token = dl.begin(id)?;
    let req = dl.request(id)?;
    let result = run_job(dl, id, &req, env, &token).await;
    dl.finish(id, result)
}

async fn run_job(
    dl: &Downloads,
    id: &str,
    req: &DownloadRequest,
    env: &JobEnv<'_>,
    cancel: &CancellationToken,
) -> Result<(), AppError> {
    let folder = job_folder(&env.save_folder, req);
    std::fs::create_dir_all(&folder)
        .map_err(|e| AppError::new(ErrorKind::Disk, Some(e.to_string())))?;
    dl.update(id, |j| {
        j.folder = Some(folder.to_string_lossy().into_owned())
    });

    let (units, wants_caption) = plan(req);
    let total: usize = units.iter().map(Unit::weight).sum::<usize>().max(1);
    let mut done = 0usize;
    let mut first_error: Option<AppError> = None;
    let started = SystemTime::now() - Duration::from_secs(2);

    for (n, unit) in units.iter().enumerate() {
        if cancel.is_cancelled() {
            return Err(AppError::new(ErrorKind::Cancelled, None));
        }
        let stage = if units.len() > 1 {
            format!("Saving {} ({} of {})", unit.label(), n + 1, units.len())
        } else {
            format!("Saving {}", unit.label())
        };
        dl.update(id, |j| {
            j.stage = Some(stage);
            j.progress = done as f64 / total as f64;
        });
        match run_unit(dl, id, unit, &folder, env, cancel, done, total).await {
            Ok(files) => {
                dl.update(id, |j| {
                    for f in files {
                        let f = f.to_string_lossy().into_owned();
                        if !j.files.contains(&f) {
                            j.files.push(f);
                        }
                    }
                });
            }
            Err(e) if e.kind == ErrorKind::Cancelled => return Err(e),
            Err(e) => {
                if first_error.is_none() {
                    first_error = Some(e);
                }
            }
        }
        done += unit.weight();
    }

    // Catch anything an engine saved without telling us.
    let changed = files_changed_since(&folder, started);
    dl.update(id, |j| {
        for f in changed {
            let f = f.to_string_lossy().into_owned();
            if !j.files.contains(&f) {
                j.files.push(f);
            }
        }
    });

    if wants_caption || env.save_credit {
        let stem = safe_name(&req.probe.title, 150);
        let path = unique_path(&folder, &format!("{stem} - details"), "txt");
        std::fs::write(&path, credit_text(&req.probe, wants_caption, &today()))
            .map_err(|e| AppError::new(ErrorKind::Disk, Some(e.to_string())))?;
        dl.update(id, |j| j.files.push(path.to_string_lossy().into_owned()));
    }

    match first_error {
        Some(e) => Err(e),
        None => {
            let saved = dl.job(id).map(|j| j.files.len()).unwrap_or(0);
            if saved == 0 {
                Err(AppError::new(
                    ErrorKind::NoMedia,
                    Some("The engine finished without saving a file".into()),
                ))
            } else {
                Ok(())
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_unit(
    dl: &Downloads,
    id: &str,
    unit: &Unit,
    folder: &Path,
    env: &JobEnv<'_>,
    cancel: &CancellationToken,
    done: usize,
    total: usize,
) -> Result<Vec<PathBuf>, AppError> {
    let since = SystemTime::now() - Duration::from_secs(2);
    let mut last_emit = Instant::now() - Duration::from_secs(1);
    let mut files: Vec<PathBuf> = Vec::new();

    match unit {
        Unit::YtDlp { item, sel } => {
            let exe = env.engines.require(EngineName::YtDlp)?;
            if sel.format == "gif" && env.ctx.ffmpeg.is_none() {
                return Err(env.engines.require(EngineName::Ffmpeg).unwrap_err());
            }
            let mut cmd = command(&exe);
            cmd.args(ytdlp_args(item, sel, folder, &env.ctx));
            let out = run(cmd, cancel, |line| {
                if let Some(p) = parse_progress(line) {
                    if last_emit.elapsed() >= Duration::from_millis(200) {
                        last_emit = Instant::now();
                        let frac = p.fraction().unwrap_or(0.0);
                        dl.update(id, |j| {
                            j.progress = (done as f64 + frac) / total as f64;
                            j.speed = p.speed;
                            j.eta = p.eta;
                        });
                    }
                } else if let Some(path) = line.trim().strip_prefix(FILE_PREFIX) {
                    let path = PathBuf::from(path.trim());
                    if path.is_file() {
                        files.push(path);
                    }
                }
            })
            .await?;
            if !out.success {
                return Err(classify(&out.stderr));
            }
        }
        Unit::GalleryFiles { url, indices } => {
            let exe = env.engines.require(EngineName::GalleryDl)?;
            let mut cmd = command(&exe);
            cmd.args(gallerydl_args(url, indices, folder, &env.ctx));
            let expected = indices.len().max(1);
            let mut seen = 0usize;
            let out = run(cmd, cancel, |line| {
                let path = PathBuf::from(line.trim().trim_start_matches("# "));
                if path.is_file() {
                    seen += 1;
                    files.push(path);
                    let frac = (seen as f64 / expected as f64).min(1.0);
                    dl.update(id, |j| {
                        j.progress = (done as f64 + frac * expected as f64) / total as f64
                    });
                }
            })
            .await?;
            if !out.success && files.is_empty() {
                return Err(classify(&out.stderr));
            }
        }
        Unit::GalleryQueue { url } => {
            let exe = env.engines.require(EngineName::GalleryDl)?;
            let mut cmd = command(&exe);
            cmd.args(gallerydl_args(url, &[], folder, &env.ctx));
            let out = run(cmd, cancel, |line| {
                let path = PathBuf::from(line.trim().trim_start_matches("# "));
                if path.is_file() {
                    files.push(path);
                }
            })
            .await?;
            if !out.success && files.is_empty() {
                return Err(classify(&out.stderr));
            }
        }
        Unit::GalleryGif { url, index } => {
            let exe = env.engines.require(EngineName::GalleryDl)?;
            let ffmpeg = env.engines.require(EngineName::Ffmpeg)?;
            let mut cmd = command(&exe);
            cmd.args(gallerydl_args(url, &[*index], folder, &env.ctx));
            let mut videos = Vec::new();
            let out = run(cmd, cancel, |line| {
                let path = PathBuf::from(line.trim().trim_start_matches("# "));
                if path.is_file() {
                    videos.push(path);
                }
            })
            .await?;
            if !out.success && videos.is_empty() {
                return Err(classify(&out.stderr));
            }
            for video in videos {
                let gif = video.with_extension("gif");
                let mut cmd = command(&ffmpeg);
                cmd.args(["-y", "-loglevel", "error", "-i"])
                    .arg(&video)
                    .args([
                        "-vf",
                        "fps=15,scale='min(480,iw)':-2:flags=lanczos",
                        "-loop",
                        "0",
                    ])
                    .arg(&gif);
                let res = run(cmd, cancel, |_| {}).await?;
                if res.success {
                    let _ = std::fs::remove_file(&video);
                    files.push(gif);
                } else {
                    files.push(video);
                }
            }
        }
        Unit::DirectImage { url, stem, ext } => {
            let path = unique_path(folder, stem, ext);
            let bytes = tokio::select! {
                r = fetch(url) => r?,
                _ = cancel.cancelled() => return Err(AppError::new(ErrorKind::Cancelled, None)),
            };
            std::fs::write(&path, bytes)
                .map_err(|e| AppError::new(ErrorKind::Disk, Some(e.to_string())))?;
            files.push(path);
        }
    }

    if files.is_empty() {
        files = files_changed_since(folder, since);
    }
    Ok(files)
}

async fn fetch(url: &str) -> Result<Vec<u8>, AppError> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; Saathvan)")
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::other(e.to_string()))?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| AppError::new(ErrorKind::Network, Some(e.to_string())))?;
    if !resp.status().is_success() {
        return Err(classify(&format!(
            "ERROR: HTTP Error {}",
            resp.status().as_u16()
        )));
    }
    Ok(resp
        .bytes()
        .await
        .map_err(|e| AppError::new(ErrorKind::Network, Some(e.to_string())))?
        .to_vec())
}

/// Adds a finished job to history.
pub fn history_entry(job: &Job, req: &DownloadRequest) -> HistoryEntry {
    HistoryEntry {
        id: job.id.clone(),
        title: job.title.clone(),
        platform: job.platform,
        source_url: job.source_url.clone(),
        creator: req.probe.creator.clone(),
        files: job.files.clone(),
        folder: job.folder.clone(),
        finished_at: job.finished_at.unwrap_or_else(now_ms),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::detect;
    use crate::model::{ProbeResult, QualityOption};

    fn item(id: &str, kind: ItemKind, engine: Engine, index: Option<u32>) -> MediaItem {
        MediaItem {
            id: id.into(),
            kind,
            title: id.into(),
            preview_url: Some("https://cdn.example/c.jpg".into()),
            qualities: vec![QualityOption {
                id: "720".into(),
                label: "720p".into(),
                height: Some(720),
                size_bytes: None,
            }],
            formats: vec!["mp4".into()],
            languages: vec!["en".into()],
            size_bytes: None,
            width: None,
            height: None,
            duration: None,
            index,
            engine,
            source_url: "https://example.com/post".into(),
        }
    }

    fn sel(id: &str, format: &str) -> Selection {
        Selection {
            item_id: id.into(),
            format: format.into(),
            quality: Some("720".into()),
            language: None,
        }
    }

    fn ctx(ffmpeg: bool) -> RunContext {
        RunContext {
            ffmpeg: ffmpeg.then(|| PathBuf::from("/usr/bin/ffmpeg")),
            cookies_browser: Some("firefox".into()),
        }
    }

    fn has_pair(args: &[String], a: &str, b: &str) -> bool {
        args.windows(2).any(|w| w[0] == a && w[1] == b)
    }

    #[test]
    fn parses_progress_lines() {
        let p = parse_progress("SVPROG 512 1024 2048.5 3").unwrap();
        assert_eq!(p.fraction(), Some(0.5));
        assert_eq!(p.eta, Some(3));
        let unknown = parse_progress("SVPROG 512 NA NA NA").unwrap();
        assert_eq!(unknown.fraction(), None);
        assert!(parse_progress("[download] 5%").is_none());
    }

    #[test]
    fn builds_video_args_with_and_without_ffmpeg() {
        let it = item("video", ItemKind::Video, Engine::YtDlp, None);
        let a = ytdlp_args(&it, &sel("video", "mp4"), Path::new("/out"), &ctx(true));
        assert!(has_pair(&a, "-S", "res:720,ext:mp4:m4a"));
        assert!(has_pair(&a, "--merge-output-format", "mp4"));
        assert!(has_pair(&a, "--cookies-from-browser", "firefox"));
        assert!(has_pair(&a, "-P", "/out"));
        assert_eq!(
            a[a.len() - 2..],
            ["--".to_string(), "https://example.com/post".to_string()]
        );

        let b = ytdlp_args(&it, &sel("video", "mp4"), Path::new("/out"), &ctx(false));
        assert!(has_pair(&b, "-f", "b[ext=mp4]/b"));
        assert!(!b.contains(&"--merge-output-format".to_string()));
    }

    #[test]
    fn builds_audio_thumbnail_and_subtitle_args() {
        let audio = ytdlp_args(
            &item("audio", ItemKind::Audio, Engine::YtDlp, None),
            &sel("audio", "mp3"),
            Path::new("/o"),
            &ctx(true),
        );
        assert!(has_pair(&audio, "--audio-format", "mp3"));
        assert!(has_pair(
            &audio,
            "-o",
            "%(title).150B [%(id)s] (audio).%(ext)s"
        ));

        // A playlist entry saved as audio, numbered in its folder.
        let entry = ytdlp_args(
            &item("e2-video", ItemKind::Video, Engine::YtDlp, Some(2)),
            &sel("e2-video", "m4a"),
            Path::new("/o"),
            &ctx(true),
        );
        assert!(has_pair(&entry, "--audio-format", "m4a"));
        assert!(entry.iter().any(|x| x.starts_with("002 - ")));

        let thumb = ytdlp_args(
            &item("thumbnail", ItemKind::Thumbnail, Engine::YtDlp, None),
            &sel("thumbnail", "jpg"),
            Path::new("/o"),
            &ctx(true),
        );
        assert!(thumb.contains(&"--write-thumbnail".to_string()));
        assert!(has_pair(&thumb, "--convert-thumbnails", "jpg"));

        let subs = ytdlp_args(
            &item("subtitles", ItemKind::Subtitles, Engine::YtDlp, None),
            &sel("subtitles", "srt"),
            Path::new("/o"),
            &ctx(true),
        );
        assert!(has_pair(&subs, "--sub-langs", "en"));
        assert!(has_pair(&subs, "--convert-subs", "srt"));
    }

    #[test]
    fn builds_gallery_args() {
        let a = gallerydl_args(
            "https://x.com/a/status/1",
            &[1, 3],
            Path::new("/o"),
            &RunContext::default(),
        );
        assert!(has_pair(&a, "--range", "1,3"));
        assert!(has_pair(&a, "-D", "/o"));
        assert!(
            !gallerydl_args("u", &[], Path::new("/o"), &RunContext::default())
                .contains(&"--range".to_string())
        );
    }

    fn request(
        items: Vec<MediaItem>,
        selections: Vec<Selection>,
        collection: bool,
    ) -> DownloadRequest {
        DownloadRequest {
            probe: ProbeResult {
                link: detect("https://www.instagram.com/p/XYZ/").unwrap(),
                title: "My post".into(),
                creator: None,
                creator_url: None,
                caption: None,
                source_url: "https://www.instagram.com/p/XYZ/".into(),
                is_collection: collection,
                items,
            },
            selections,
        }
    }

    #[test]
    fn plans_grouped_gallery_runs() {
        let req = request(
            vec![
                item("f1", ItemKind::Image, Engine::GalleryDl, Some(1)),
                item("f2", ItemKind::Video, Engine::GalleryDl, Some(2)),
                item("f2-cover", ItemKind::Thumbnail, Engine::GalleryDl, None),
                item("f3", ItemKind::Gif, Engine::GalleryDl, Some(3)),
                item("caption", ItemKind::Caption, Engine::Local, None),
            ],
            vec![
                sel("f2", "mp4"),
                sel("f1", "jpg"),
                sel("f2-cover", "jpg"),
                sel("f3", "gif"),
                sel("caption", "txt"),
            ],
            true,
        );
        let (units, caption) = plan(&req);
        assert!(caption);
        assert_eq!(units.len(), 3);
        assert_eq!(
            units[0],
            Unit::GalleryFiles {
                url: "https://www.instagram.com/p/XYZ/".into(),
                indices: vec![1, 2]
            }
        );
        assert!(matches!(units[1], Unit::DirectImage { .. }));
        assert_eq!(
            units[2],
            Unit::GalleryGif {
                url: "https://example.com/post".into(),
                index: 3
            }
        );
        assert_eq!(
            job_folder(Path::new("/s"), &req),
            PathBuf::from("/s/My post")
        );
    }

    #[test]
    fn single_items_save_to_the_main_folder() {
        let req = request(
            vec![item("f1", ItemKind::Image, Engine::GalleryDl, Some(1))],
            vec![sel("f1", "jpg"), sel("caption", "txt")],
            true,
        );
        assert_eq!(job_folder(Path::new("/s"), &req), PathBuf::from("/s"));
    }

    #[test]
    fn queue_cancel_and_retry() {
        let events = Arc::new(Mutex::new(0usize));
        let counter = events.clone();
        let (dl, mut rx) = Downloads::new(Arc::new(move |_| *counter.lock().unwrap() += 1));
        let req = request(vec![], vec![], false);
        let job = dl.enqueue(req);
        assert_eq!(rx.try_recv().unwrap(), job.id);
        dl.cancel(&job.id);
        assert_eq!(dl.job(&job.id).unwrap().status, JobStatus::Cancelled);
        assert!(dl.begin(&job.id).is_none(), "cancelled jobs don't start");
        let retried = dl.retry(&job.id).unwrap();
        assert_eq!(retried.status, JobStatus::Queued);
        assert_eq!(rx.try_recv().unwrap(), job.id);
        assert!(*events.lock().unwrap() >= 3);
        dl.begin(&job.id).unwrap();
        dl.finish(&job.id, Err(AppError::new(ErrorKind::Removed, None)));
        assert_eq!(dl.job(&job.id).unwrap().status, JobStatus::Failed);
        dl.clear_finished();
        assert!(dl.jobs().is_empty());
    }
}
