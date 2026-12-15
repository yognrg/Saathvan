//! Types shared with the React interface. Field names are camelCase on the wire.

use serde::{Deserialize, Serialize};

use crate::errors::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Youtube,
    Instagram,
    X,
    Pinterest,
    Facebook,
    Reddit,
    Threads,
    Linkedin,
    Snapchat,
    Vimeo,
    Twitch,
    Soundcloud,
    Tumblr,
    Tiktok,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Release {
    #[serde(rename = "v1")]
    V1,
    #[serde(rename = "v1.1")]
    V1_1,
    #[serde(rename = "v1.2")]
    V1_2,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkInfo {
    pub url: String,
    pub platform: Platform,
    pub platform_name: String,
    pub release: Release,
    /// A hint shown under the paste field, e.g. that stories need login.
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    Video,
    Audio,
    Image,
    Gif,
    Thumbnail,
    Subtitles,
    Caption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Engine {
    #[serde(rename = "yt-dlp")]
    YtDlp,
    #[serde(rename = "gallery-dl")]
    GalleryDl,
    /// Written by the app itself, e.g. the caption text file.
    #[serde(rename = "local")]
    Local,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QualityOption {
    /// "best", or a height such as "1080".
    pub id: String,
    pub label: String,
    pub height: Option<u32>,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaItem {
    pub id: String,
    pub kind: ItemKind,
    pub title: String,
    pub preview_url: Option<String>,
    pub qualities: Vec<QualityOption>,
    /// Output formats the user can pick, first is the default.
    pub formats: Vec<String>,
    /// Subtitle languages, first is the default.
    pub languages: Vec<String>,
    pub size_bytes: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration: Option<f64>,
    /// 1-based position inside a gallery, carousel, playlist or board.
    pub index: Option<u32>,
    pub engine: Engine,
    /// The link the engine should be given for this item.
    pub source_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub link: LinkInfo,
    pub title: String,
    pub creator: Option<String>,
    pub creator_url: Option<String>,
    pub caption: Option<String>,
    pub source_url: String,
    /// True for playlists, boards, carousels and galleries.
    pub is_collection: bool,
    pub items: Vec<MediaItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub item_id: String,
    pub format: String,
    pub quality: Option<String>,
    pub language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRequest {
    pub probe: ProbeResult,
    pub selections: Vec<Selection>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Running,
    Done,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub title: String,
    pub platform: Platform,
    pub source_url: String,
    pub status: JobStatus,
    /// 0.0 to 1.0 across every selected item.
    pub progress: f64,
    /// What the job is doing right now, e.g. "Video 2 of 3".
    pub stage: Option<String>,
    pub speed: Option<f64>,
    pub eta: Option<u64>,
    pub files: Vec<String>,
    pub folder: Option<String>,
    pub error: Option<AppError>,
    pub created_at: u64,
    pub finished_at: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub platform: Platform,
    pub source_url: String,
    pub creator: Option<String>,
    pub files: Vec<String>,
    pub folder: Option<String>,
    pub finished_at: u64,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
