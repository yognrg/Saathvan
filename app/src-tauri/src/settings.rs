//! User settings, stored as JSON on the device.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub save_folder: String,
    /// "best", or a maximum height such as "1080".
    pub default_quality: String,
    pub audio_format: String,
    pub subtitle_format: String,
    pub auto_update_engines: bool,
    /// Off by default (PRD: clipboard suggestion is P2, opt in).
    pub clipboard_suggestion: bool,
    /// Write a text file with creator and source link next to every download.
    pub save_credit: bool,
    pub history_enabled: bool,
    /// Optional login: read cookies from this browser. None means logged out.
    pub cookies_browser: Option<String>,
    pub first_run_accepted: bool,
    /// "system", "light" or "dark".
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            save_folder: String::new(),
            default_quality: "best".into(),
            audio_format: "mp3".into(),
            subtitle_format: "srt".into(),
            auto_update_engines: true,
            clipboard_suggestion: false,
            save_credit: true,
            history_enabled: true,
            cookies_browser: None,
            first_run_accepted: false,
            theme: "system".into(),
        }
    }
}

pub const BROWSERS: &[&str] = &[
    "chrome", "firefox", "edge", "safari", "brave", "chromium", "opera", "vivaldi",
];

impl Settings {
    /// Repairs values a hand-edited file might hold.
    pub fn sanitized(mut self, default_folder: &Path) -> Self {
        if self.save_folder.trim().is_empty() {
            self.save_folder = default_folder.to_string_lossy().into_owned();
        }
        if !(self.default_quality == "best" || self.default_quality.parse::<u32>().is_ok()) {
            self.default_quality = "best".into();
        }
        if !matches!(self.audio_format.as_str(), "mp3" | "m4a") {
            self.audio_format = "mp3".into();
        }
        if !matches!(self.subtitle_format.as_str(), "srt" | "vtt") {
            self.subtitle_format = "srt".into();
        }
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = "system".into();
        }
        if let Some(b) = &self.cookies_browser {
            if !BROWSERS.contains(&b.as_str()) {
                self.cookies_browser = None;
            }
        }
        self
    }
}

pub fn load(path: &Path, default_folder: &Path) -> Settings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
        .unwrap_or_default()
        .sanitized(default_folder)
}

pub fn save(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp: PathBuf = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(settings)?)?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_clipboard_off_and_credit_on() {
        let s = Settings::default();
        assert!(!s.clipboard_suggestion);
        assert!(s.save_credit);
        assert!(s.cookies_browser.is_none());
    }

    #[test]
    fn repairs_bad_values_and_fills_folder() {
        let s = Settings {
            default_quality: "huge".into(),
            audio_format: "flac".into(),
            cookies_browser: Some("netscape".into()),
            ..Default::default()
        }
        .sanitized(Path::new("/home/me/Downloads/Saathvan"));
        assert_eq!(s.default_quality, "best");
        assert_eq!(s.audio_format, "mp3");
        assert_eq!(s.cookies_browser, None);
        assert_eq!(s.save_folder, "/home/me/Downloads/Saathvan");
    }

    #[test]
    fn round_trips_and_tolerates_missing_fields() {
        let dir = std::env::temp_dir().join(format!("saathvan-settings-{}", std::process::id()));
        let path = dir.join("settings.json");
        let s = Settings {
            default_quality: "720".into(),
            ..Default::default()
        }
        .sanitized(&dir);
        save(&path, &s).unwrap();
        assert_eq!(load(&path, &dir), s);
        std::fs::write(&path, r#"{"theme":"dark"}"#).unwrap();
        let partial = load(&path, &dir);
        assert_eq!(partial.theme, "dark");
        assert_eq!(partial.default_quality, "best");
        std::fs::remove_dir_all(dir).ok();
    }
}
