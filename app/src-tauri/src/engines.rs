//! Finds, checks and updates the download engines.
//!
//! Engines live in the app's data folder so a platform fix reaches users without
//! reinstalling Saathvan. When a managed copy is missing we fall back to one on PATH.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::errors::{AppError, ErrorKind};
use crate::process::command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EngineName {
    YtDlp,
    GalleryDl,
    Ffmpeg,
}

impl EngineName {
    pub fn label(self) -> &'static str {
        match self {
            EngineName::YtDlp => "yt-dlp",
            EngineName::GalleryDl => "gallery-dl",
            EngineName::Ffmpeg => "FFmpeg",
        }
    }

    fn command_name(self) -> &'static str {
        match self {
            EngineName::YtDlp => "yt-dlp",
            EngineName::GalleryDl => "gallery-dl",
            EngineName::Ffmpeg => "ffmpeg",
        }
    }

    /// GitHub repository and release asset for this machine, if the project publishes one.
    fn release_asset(self) -> Option<(&'static str, &'static str)> {
        match self {
            EngineName::YtDlp => Some((
                "yt-dlp/yt-dlp",
                if cfg!(target_os = "windows") {
                    "yt-dlp.exe"
                } else if cfg!(target_os = "macos") {
                    "yt-dlp_macos"
                } else if cfg!(target_arch = "aarch64") {
                    "yt-dlp_linux_aarch64"
                } else {
                    "yt-dlp_linux"
                },
            )),
            EngineName::GalleryDl => {
                if cfg!(target_os = "windows") {
                    Some(("mikf/gallery-dl", "gallery-dl.exe"))
                } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
                    Some(("mikf/gallery-dl", "gallery-dl.bin"))
                } else {
                    // No standalone macOS build is published; use Homebrew or pip.
                    None
                }
            }
            EngineName::Ffmpeg => None,
        }
    }

    fn checksum_asset(self) -> Option<&'static str> {
        match self {
            EngineName::YtDlp => Some("SHA2-256SUMS"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineSource {
    /// Downloaded and kept up to date by Saathvan.
    Managed,
    /// Shipped inside the installer.
    Bundled,
    /// Found on the system, e.g. Homebrew.
    System,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub name: EngineName,
    pub label: String,
    pub version: Option<String>,
    pub path: Option<String>,
    pub source: EngineSource,
    /// Whether Saathvan can download or update this engine on this OS.
    pub can_update: bool,
    pub hint: Option<String>,
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// Searches PATH plus the usual Homebrew and pip folders that GUI apps on macOS don't inherit.
pub fn find_on_path(name: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    for extra in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        dirs.push(PathBuf::from(extra));
    }
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(Path::new(&home).join(".local/bin"));
    }
    dirs.into_iter()
        .map(|d| d.join(exe(name)))
        .find(|p| p.is_file())
}

pub struct Engines {
    managed_dir: PathBuf,
    /// Where the installer's own sidecar binaries sit (next to the app executable).
    bundled_dir: Option<PathBuf>,
}

impl Engines {
    pub fn new(managed_dir: PathBuf) -> Self {
        let bundled_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        Self {
            managed_dir,
            bundled_dir,
        }
    }

    pub fn managed_path(&self, name: EngineName) -> PathBuf {
        self.managed_dir.join(exe(name.command_name()))
    }

    /// The binary to run and where it came from.
    pub fn locate(&self, name: EngineName) -> (Option<PathBuf>, EngineSource) {
        let managed = self.managed_path(name);
        if managed.is_file() {
            return (Some(managed), EngineSource::Managed);
        }
        if let Some(dir) = &self.bundled_dir {
            let bundled = dir.join(exe(name.command_name()));
            if bundled.is_file() {
                return (Some(bundled), EngineSource::Bundled);
            }
        }
        match find_on_path(name.command_name()) {
            Some(p) => (Some(p), EngineSource::System),
            None => (None, EngineSource::Missing),
        }
    }

    pub fn require(&self, name: EngineName) -> Result<PathBuf, AppError> {
        self.locate(name).0.ok_or_else(|| {
            let mut e = AppError::new(
                ErrorKind::EngineMissing,
                Some(format!("{} not found", name.label())),
            );
            if name == EngineName::Ffmpeg {
                e.message = "FFmpeg is needed for this format. Install it, then retry.".into();
            }
            e
        })
    }

    pub fn ffmpeg(&self) -> Option<PathBuf> {
        self.locate(EngineName::Ffmpeg).0
    }

    pub async fn version(path: &Path, name: EngineName) -> Option<String> {
        let flag = if name == EngineName::Ffmpeg {
            "-version"
        } else {
            "--version"
        };
        let out = tokio::time::timeout(Duration::from_secs(20), command(path).arg(flag).output())
            .await
            .ok()?
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let first = text.lines().next()?.trim();
        // "ffmpeg version 7.1 Copyright ..." -> "7.1"
        Some(match name {
            EngineName::Ffmpeg => first.split_whitespace().nth(2).unwrap_or(first).to_string(),
            _ => first.to_string(),
        })
    }

    pub async fn status(&self, name: EngineName) -> EngineStatus {
        let (path, source) = self.locate(name);
        let version = match &path {
            Some(p) => Self::version(p, name).await,
            None => None,
        };
        let can_update = name.release_asset().is_some();
        let hint = match (name, source) {
            (EngineName::Ffmpeg, EngineSource::Missing) => Some(
                "Needed to merge HD video with sound and to make MP3s. Install FFmpeg and restart Saathvan."
                    .into(),
            ),
            (EngineName::GalleryDl, EngineSource::Missing) if !can_update => {
                Some("Install with Homebrew: brew install gallery-dl".into())
            }
            (_, EngineSource::Missing) => Some("Choose Update engines to download it.".into()),
            _ => None,
        };
        EngineStatus {
            name,
            label: name.label().into(),
            version,
            path: path.map(|p| p.to_string_lossy().into_owned()),
            source,
            can_update,
            hint,
        }
    }

    pub async fn all_status(&self) -> Vec<EngineStatus> {
        vec![
            self.status(EngineName::YtDlp).await,
            self.status(EngineName::GalleryDl).await,
            self.status(EngineName::Ffmpeg).await,
        ]
    }

    /// Downloads the latest release of an engine into the managed folder.
    /// Returns the new version, or None if Saathvan can't manage this engine here.
    ///
    /// Uses github.com's release redirects rather than the REST API, which allows
    /// only 60 unauthenticated requests an hour per address.
    pub async fn update(&self, name: EngineName) -> Result<Option<String>, AppError> {
        let Some((repo, asset)) = name.release_asset() else {
            return Ok(None);
        };
        let client = http_client()?;
        let tag = latest_tag(repo).await?;
        let latest = tag.trim_start_matches('v').to_string();

        let current = match self.locate(name) {
            (Some(p), EngineSource::Managed) => Self::version(&p, name).await,
            _ => None,
        };
        if current.as_deref().map(|c| c.trim_start_matches('v')) == Some(latest.as_str()) {
            return Ok(current);
        }

        let base = format!("https://github.com/{repo}/releases/download/{tag}");
        let bytes = client
            .get(format!("{base}/{asset}"))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(net_err)?
            .bytes()
            .await
            .map_err(net_err)?;

        if let Some(sums_name) = name.checksum_asset() {
            let sums = client
                .get(format!("{base}/{sums_name}"))
                .send()
                .await
                .and_then(|r| r.error_for_status())
                .map_err(net_err)?
                .text()
                .await
                .map_err(net_err)?;
            verify_sha256(&bytes, &sums, asset)?;
        }

        std::fs::create_dir_all(&self.managed_dir).map_err(disk_err)?;
        let target = self.managed_path(name);
        let tmp = target.with_extension("download");
        std::fs::write(&tmp, &bytes).map_err(disk_err)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))
                .map_err(disk_err)?;
        }
        std::fs::rename(&tmp, &target).map_err(disk_err)?;
        Ok(Self::version(&target, name).await.or(Some(latest)))
    }
}

/// The newest release tag, read from where `/releases/latest` redirects.
async fn latest_tag(repo: &str) -> Result<String, AppError> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("Saathvan/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| AppError::other(e.to_string()))?;
    let resp = client
        .get(format!("https://github.com/{repo}/releases/latest"))
        .send()
        .await
        .map_err(net_err)?;
    let location = resp
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            AppError::new(
                ErrorKind::Network,
                Some(format!(
                    "GitHub answered {} without a release link",
                    resp.status()
                )),
            )
        })?;
    tag_from_location(location)
        .ok_or_else(|| AppError::other(format!("Unexpected release link: {location}")))
}

/// `https://github.com/o/r/releases/tag/v1.2.3` -> `v1.2.3`.
pub fn tag_from_location(location: &str) -> Option<String> {
    let (_, tag) = location.split_once("/releases/tag/")?;
    let tag = tag.split(['?', '#', '/']).next()?.trim();
    (!tag.is_empty()).then(|| tag.to_string())
}

fn http_client() -> Result<reqwest::Client, AppError> {
    reqwest::Client::builder()
        .user_agent(concat!("Saathvan/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| AppError::other(e.to_string()))
}

fn net_err(e: reqwest::Error) -> AppError {
    AppError::new(ErrorKind::Network, Some(e.to_string()))
}

fn disk_err(e: std::io::Error) -> AppError {
    AppError::new(ErrorKind::Disk, Some(e.to_string()))
}

/// Checks `bytes` against the line for `asset` in a `sha256sum` style file.
pub fn verify_sha256(bytes: &[u8], sums: &str, asset: &str) -> Result<(), AppError> {
    let expected = sums
        .lines()
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            let hash = parts.next()?;
            let file = parts.next()?.trim_start_matches('*');
            (file == asset).then(|| hash.to_ascii_lowercase())
        })
        .next()
        .ok_or_else(|| AppError::other(format!("No checksum listed for {asset}")))?;
    let actual = hex::encode(Sha256::digest(bytes));
    if actual == expected {
        Ok(())
    } else {
        Err(AppError::other(format!(
            "Checksum mismatch for {asset}; the download was discarded"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tags_from_release_redirects() {
        assert_eq!(
            tag_from_location("https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12")
                .as_deref(),
            Some("2026.12.12")
        );
        assert_eq!(
            tag_from_location("https://github.com/mikf/gallery-dl/releases/tag/v1.32.22?x=1")
                .as_deref(),
            Some("v1.32.22")
        );
        assert_eq!(
            tag_from_location("https://github.com/mikf/gallery-dl/releases"),
            None
        );
    }

    #[test]
    fn verifies_checksums() {
        let data = b"hello";
        let sum = hex::encode(Sha256::digest(data));
        let sums = format!("{sum}  yt-dlp.exe\n0000  yt-dlp_macos\n");
        assert!(verify_sha256(data, &sums, "yt-dlp.exe").is_ok());
        assert!(verify_sha256(b"tampered", &sums, "yt-dlp.exe").is_err());
        assert!(verify_sha256(data, &sums, "missing").is_err());
    }

    #[test]
    fn prefers_managed_engines() {
        let dir = std::env::temp_dir().join(format!("saathvan-engines-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let engines = Engines {
            managed_dir: dir.clone(),
            bundled_dir: None,
        };
        std::fs::write(
            engines.managed_path(EngineName::YtDlp),
            "#!/bin/sh\necho 2026.12.01\n",
        )
        .unwrap();
        assert_eq!(engines.locate(EngineName::YtDlp).1, EngineSource::Managed);
        std::fs::remove_dir_all(dir).ok();
    }
}
