//! Looks inside a link and lists everything that can be saved.

use std::time::Duration;
use tokio_util::sync::CancellationToken;

use crate::detect::detect;
use crate::download::RunContext;
use crate::engines::{EngineName, Engines};
use crate::errors::{classify, AppError, ErrorKind};
use crate::model::{LinkInfo, Platform, ProbeResult};
use crate::process::{command, run};
use crate::{parse_gallerydl, parse_ytdlp};

const PROBE_TIMEOUT: Duration = Duration::from_secs(90);

/// Which engine to ask first. Photo-led platforms go to gallery-dl, the rest to yt-dlp.
pub fn engine_order(platform: Platform) -> [EngineName; 2] {
    match platform {
        Platform::Instagram
        | Platform::Pinterest
        | Platform::Threads
        | Platform::Tumblr
        | Platform::X
        | Platform::Reddit => [EngineName::GalleryDl, EngineName::YtDlp],
        _ => [EngineName::YtDlp, EngineName::GalleryDl],
    }
}

async fn probe_with(
    engines: &Engines,
    engine: EngineName,
    link: &LinkInfo,
    ctx: &RunContext,
    cancel: &CancellationToken,
) -> Result<ProbeResult, AppError> {
    let exe = engines.require(engine)?;
    let mut cmd = command(&exe);
    match engine {
        EngineName::YtDlp => {
            cmd.args(["-J", "--flat-playlist", "--no-warnings"]);
        }
        _ => {
            cmd.arg("-j");
        }
    }
    if let Some(b) = &ctx.cookies_browser {
        cmd.args(["--cookies-from-browser", b]);
    }
    cmd.arg("--").arg(&link.url);

    let out = tokio::time::timeout(PROBE_TIMEOUT, run(cmd, cancel, |_| {}))
        .await
        .map_err(|_| {
            AppError::new(
                ErrorKind::Network,
                Some("Timed out reading the link".into()),
            )
        })??;
    if !out.success && out.stdout.trim().is_empty() {
        return Err(classify(&out.stderr));
    }
    let parsed = match engine {
        EngineName::YtDlp => parse_ytdlp::parse(&out.stdout, link.clone()),
        _ => parse_gallerydl::parse(&out.stdout, link.clone()),
    }
    .map_err(|e| {
        let mut err = classify(&out.stderr);
        if err.kind == ErrorKind::Unknown {
            err.detail = Some(format!("Couldn't read engine output: {e}"));
        }
        err
    })?;
    // gallery-dl reports some failures inside a successful run.
    if parsed
        .items
        .iter()
        .all(|i| i.kind == crate::model::ItemKind::Caption)
    {
        let err = classify(&out.stderr);
        return Err(if err.kind == ErrorKind::Unknown {
            AppError::new(ErrorKind::NoMedia, err.detail)
        } else {
            err
        });
    }
    Ok(parsed)
}

/// Asks the preferred engine, then the other one if the first finds nothing.
pub async fn probe(
    engines: &Engines,
    text: &str,
    ctx: &RunContext,
    cancel: &CancellationToken,
) -> Result<ProbeResult, AppError> {
    let link = detect(text).ok_or_else(|| AppError {
        kind: ErrorKind::Unsupported,
        message: "That doesn't look like a link. Copy the post's link and paste it here.".into(),
        detail: None,
    })?;
    let mut first_error: Option<AppError> = None;
    for engine in engine_order(link.platform) {
        match probe_with(engines, engine, &link, ctx, cancel).await {
            Ok(result) => return Ok(result),
            Err(e) if e.kind == ErrorKind::Cancelled => return Err(e),
            Err(e) => {
                // A clear answer from the first engine beats a vaguer one from the second.
                let better = match &first_error {
                    None => true,
                    Some(prev) => {
                        matches!(
                            prev.kind,
                            ErrorKind::EngineMissing
                                | ErrorKind::Unsupported
                                | ErrorKind::Unknown
                                | ErrorKind::NoMedia
                        ) && !matches!(
                            e.kind,
                            ErrorKind::EngineMissing | ErrorKind::Unsupported | ErrorKind::Unknown
                        )
                    }
                };
                if better {
                    first_error = Some(e);
                }
                // These answers won't change with another engine.
                if matches!(
                    first_error.as_ref().map(|e| e.kind),
                    Some(
                        ErrorKind::Private
                            | ErrorKind::Removed
                            | ErrorKind::RegionLocked
                            | ErrorKind::Drm
                            | ErrorKind::Network
                    )
                ) {
                    break;
                }
            }
        }
    }
    Err(first_error.unwrap_or_else(|| AppError::new(ErrorKind::Unknown, None)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_platforms_try_gallery_dl_first() {
        assert_eq!(engine_order(Platform::Instagram)[0], EngineName::GalleryDl);
        assert_eq!(engine_order(Platform::Youtube)[0], EngineName::YtDlp);
        assert_eq!(engine_order(Platform::Other)[0], EngineName::YtDlp);
    }
}
