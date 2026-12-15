//! Turns engine output into plain error messages the user can act on.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    Private,
    LoginRequired,
    Removed,
    RegionLocked,
    Unsupported,
    Drm,
    RateLimited,
    Network,
    NoMedia,
    EngineMissing,
    Disk,
    Cancelled,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub kind: ErrorKind,
    /// One plain sentence for the user.
    pub message: String,
    /// The engine's own last error line, for bug reports.
    pub detail: Option<String>,
}

impl AppError {
    pub fn new(kind: ErrorKind, detail: Option<String>) -> Self {
        Self {
            kind,
            message: message_for(kind).into(),
            detail,
        }
    }

    pub fn other(msg: impl Into<String>) -> Self {
        let msg = msg.into();
        Self {
            kind: ErrorKind::Unknown,
            message: msg.clone(),
            detail: Some(msg),
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for AppError {}

pub fn message_for(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Private => "This post is private. Saathvan only saves public posts.",
        ErrorKind::LoginRequired => {
            "This post needs you to be signed in. You can turn on optional login in Settings."
        }
        ErrorKind::Removed => "This post has been removed or the link is wrong.",
        ErrorKind::RegionLocked => "This post is not available in your country.",
        ErrorKind::Unsupported => "Saathvan can't read this link yet.",
        ErrorKind::Drm => {
            "This video is copy protected (DRM). Saathvan does not save protected video."
        }
        ErrorKind::RateLimited => {
            "The platform is limiting requests right now. Wait a few minutes and retry."
        }
        ErrorKind::Network => "Couldn't reach the platform. Check your connection and retry.",
        ErrorKind::NoMedia => "No video, photo or audio was found in this post.",
        ErrorKind::EngineMissing => {
            "The download engine isn't installed yet. Open Settings and choose Update engines."
        }
        ErrorKind::Disk => "Couldn't write the file. Check the save folder and free space.",
        ErrorKind::Cancelled => "Download cancelled.",
        ErrorKind::Unknown => "Something went wrong. Retry, or report it with the details below.",
    }
}

/// The last line that looks like an engine error, without its prefix.
pub fn last_error_line(stderr: &str) -> Option<String> {
    stderr
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| l.starts_with("ERROR:") || l.contains("[error]") || l.contains("Error"))
        .or_else(|| stderr.lines().rev().map(str::trim).find(|l| !l.is_empty()))
        .map(|l| {
            l.trim_start_matches("ERROR:")
                .split_once("[error]")
                .map(|(_, rest)| rest)
                .unwrap_or(l.trim_start_matches("ERROR:"))
                .trim()
                .to_string()
        })
}

/// Classifies yt-dlp or gallery-dl error output.
pub fn classify(stderr: &str) -> AppError {
    // Judge by the error lines when there are any, so warnings can't mislead.
    let error_lines: Vec<&str> = stderr
        .lines()
        .filter(|l| l.contains("ERROR") || l.contains("[error]"))
        .collect();
    let lower = if error_lines.is_empty() {
        stderr.to_lowercase()
    } else {
        error_lines.join("\n").to_lowercase()
    };
    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));

    let kind = if has(&["drm protected", "drm-protected", "is drm", "widevine"]) {
        ErrorKind::Drm
    } else if has(&[
        "not a bot",
        "http error 429",
        "too many requests",
        "rate-limit",
        "rate limit",
    ]) {
        ErrorKind::RateLimited
    } else if has(&[
        "not available in your country",
        "geo restrict",
        "geo-restrict",
        "blocked it in your country",
        "not available from your location",
        "uploader has not made this video available in your country",
    ]) {
        ErrorKind::RegionLocked
    } else if has(&[
        "private video",
        "this video is private",
        "account is private",
        "this account is private",
        "is private",
    ]) {
        ErrorKind::Private
    } else if has(&[
        "sign in to confirm your age",
        "login required",
        "requires authentication",
        "login_required",
        "use --cookies",
        "authorization required",
        "members-only",
        "join this channel",
    ]) {
        ErrorKind::LoginRequired
    } else if has(&[
        "video unavailable",
        "has been removed",
        "no longer available",
        "does not exist",
        "http error 404",
        "404 not found",
        "page not found",
        "post is unavailable",
        "content isn't available",
    ]) {
        ErrorKind::Removed
    } else if has(&[
        "unsupported url",
        "no suitable extractor",
        "no extractor found",
    ]) {
        ErrorKind::Unsupported
    } else if has(&[
        "no video formats found",
        "no media found",
        "there's no video in this",
        "no video could be found",
    ]) {
        ErrorKind::NoMedia
    } else if has(&[
        "unable to download webpage",
        "timed out",
        "getaddrinfo",
        "name or service not known",
        "connection reset",
        "connection refused",
        "network is unreachable",
        "temporary failure in name resolution",
        "ssl:",
    ]) {
        ErrorKind::Network
    } else if has(&[
        "no space left",
        "permission denied",
        "read-only file system",
    ]) {
        ErrorKind::Disk
    } else {
        ErrorKind::Unknown
    };
    AppError::new(kind, last_error_line(stderr))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(s: &str) -> ErrorKind {
        classify(s).kind
    }

    #[test]
    fn classifies_common_engine_errors() {
        assert_eq!(
            kind("ERROR: [youtube] abc: Private video. Sign in if you've been granted access"),
            ErrorKind::Private
        );
        assert_eq!(kind("ERROR: [youtube] abc: Video unavailable. This video has been removed by the uploader"), ErrorKind::Removed);
        assert_eq!(kind("ERROR: [youtube] abc: The uploader has not made this video available in your country"), ErrorKind::RegionLocked);
        assert_eq!(
            kind("ERROR: Unsupported URL: https://example.org/"),
            ErrorKind::Unsupported
        );
        assert_eq!(
            kind("ERROR: [youtube] abc: Sign in to confirm you’re not a bot"),
            ErrorKind::RateLimited
        );
        assert_eq!(
            kind("ERROR: [youtube] abc: Sign in to confirm your age"),
            ErrorKind::LoginRequired
        );
        assert_eq!(
            kind("ERROR: [generic] Unable to download webpage: <urlopen error timed out>"),
            ErrorKind::Network
        );
        assert_eq!(kind("ERROR: This video is DRM protected"), ErrorKind::Drm);
        assert_eq!(
            kind("[instagram][error] HttpError: '404 Not Found' for 'https://...'"),
            ErrorKind::Removed
        );
        assert_eq!(kind("something odd"), ErrorKind::Unknown);
        assert_eq!(
            kind("WARNING: [youtube] rate limit hint\nERROR: [youtube] abc: Private video"),
            ErrorKind::Private
        );
    }

    #[test]
    fn keeps_the_engine_line_as_detail() {
        let e = classify("[debug] x\nERROR: [youtube] abc: Private video\n");
        assert_eq!(e.detail.as_deref(), Some("[youtube] abc: Private video"));
        assert_eq!(e.message, message_for(ErrorKind::Private));
    }

    #[test]
    fn strips_gallery_dl_prefix() {
        assert_eq!(
            last_error_line("[pinterest][error] No results").as_deref(),
            Some("No results")
        );
    }
}
