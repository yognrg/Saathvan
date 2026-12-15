//! End-to-end check with the real engines against a local test server.
//!
//! Needs yt-dlp and FFmpeg on PATH. Run with:
//!   SAATHVAN_E2E=1 cargo test --test engines_e2e -- --nocapture
//! It creates its own test video with FFmpeg and serves it on 127.0.0.1, so it
//! needs no internet and uses no third-party media.

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;

use saathvan_lib::download::{self, Downloads, JobEnv, RunContext};
use saathvan_lib::engines::{EngineName, Engines};
use saathvan_lib::model::{DownloadRequest, ItemKind, JobStatus, Selection};
use saathvan_lib::probe;
use tokio_util::sync::CancellationToken;

fn serve(dir: PathBuf) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        for stream in listener.incoming().flatten() {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let mut s = stream;
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let head = req.starts_with("HEAD");
                let path = req
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/")
                    .trim_start_matches('/')
                    .to_string();
                match std::fs::read(dir.join(&path)) {
                    Ok(body) => {
                        let ctype = if path.ends_with(".mp4") {
                            "video/mp4"
                        } else {
                            "application/octet-stream"
                        };
                        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                        if !head {
                            let _ = s.write_all(&body);
                        }
                    }
                    Err(_) => {
                        let _ = write!(s, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    }
                }
            });
        }
    });
    port
}

#[tokio::test]
async fn probes_and_downloads_a_local_video() {
    if std::env::var("SAATHVAN_E2E").is_err() {
        eprintln!("skipped: set SAATHVAN_E2E=1");
        return;
    }
    let root = std::env::temp_dir().join(format!("saathvan-e2e-{}", std::process::id()));
    let media = root.join("media");
    let out = root.join("out");
    std::fs::create_dir_all(&media).unwrap();

    let engines = Engines::new(root.join("engines"));
    let ffmpeg = engines.ffmpeg().expect("ffmpeg on PATH");
    let status = std::process::Command::new(&ffmpeg)
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=640x360:rate=25:duration=2",
        ])
        .args([
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=2",
            "-shortest",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
        ])
        .arg(media.join("clip.mp4"))
        .status()
        .unwrap();
    assert!(status.success());
    let status = std::process::Command::new(&ffmpeg)
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=gray:s=320x240",
            "-frames:v",
            "1",
        ])
        .arg(media.join("photo.png"))
        .status()
        .unwrap();
    assert!(status.success());
    let port = serve(media);
    let url = format!("http://127.0.0.1:{port}/clip.mp4");
    let ctx = RunContext {
        ffmpeg: Some(ffmpeg),
        cookies_browser: None,
    };

    // Probe.
    let result = probe::probe(&engines, &url, &ctx, &CancellationToken::new())
        .await
        .expect("probe");
    let kinds: Vec<_> = result.items.iter().map(|i| i.kind).collect();
    eprintln!("probe found: {kinds:?}");
    assert!(kinds.contains(&ItemKind::Video));
    assert!(kinds.contains(&ItemKind::Audio));

    // Download the video and the audio as MP3, through the real queue.
    let (dl, mut rx) = Downloads::new(Arc::new(|_| {}));
    let selections = vec![
        Selection {
            item_id: "video".into(),
            format: "mp4".into(),
            quality: Some("best".into()),
            language: None,
        },
        Selection {
            item_id: "audio".into(),
            format: "mp3".into(),
            quality: None,
            language: None,
        },
    ];
    let job = dl.enqueue(DownloadRequest {
        probe: result,
        selections,
    });
    let id = rx.recv().await.unwrap();
    assert_eq!(id, job.id);
    let env = JobEnv {
        engines: &engines,
        save_folder: out.clone(),
        save_credit: true,
        ctx,
    };
    let done = download::run_next(&dl, &id, &env).await.unwrap();
    eprintln!(
        "job: {:?} files: {:#?} error: {:?}",
        done.status, done.files, done.error
    );
    assert_eq!(done.status, JobStatus::Done);
    assert!(done.files.iter().any(|f| f.ends_with(".mp4")));
    assert!(done.files.iter().any(|f| f.ends_with(" (audio).mp3")));
    assert!(done.files.iter().any(|f| f.ends_with(" - details.txt")));
    for f in &done.files {
        assert!(std::fs::metadata(f).unwrap().len() > 0, "{f} is empty");
    }

    // A missing file gives a plain "removed" error.
    let missing = probe::probe(
        &engines,
        &format!("http://127.0.0.1:{port}/nope.mp4"),
        &RunContext::default(),
        &CancellationToken::new(),
    )
    .await;
    let err = missing.expect_err("404 should fail");
    eprintln!("404 error: {:?}", err);
    assert_eq!(err.kind, saathvan_lib::errors::ErrorKind::Removed);

    // A photo goes through gallery-dl.
    if engines.locate(EngineName::GalleryDl).0.is_some() {
        let photo = probe::probe(
            &engines,
            &format!("http://127.0.0.1:{port}/photo.png"),
            &RunContext::default(),
            &CancellationToken::new(),
        )
        .await
        .expect("photo probe");
        eprintln!(
            "photo items: {:?}",
            photo
                .items
                .iter()
                .map(|i| (&i.id, i.kind, i.engine))
                .collect::<Vec<_>>()
        );
        let first = photo
            .items
            .iter()
            .find(|i| i.kind == ItemKind::Image)
            .expect("image item")
            .clone();
        let job = dl.enqueue(DownloadRequest {
            probe: photo,
            selections: vec![Selection {
                item_id: first.id.clone(),
                format: "png".into(),
                quality: None,
                language: None,
            }],
        });
        let id = rx.recv().await.unwrap();
        assert_eq!(id, job.id);
        let env = JobEnv {
            engines: &engines,
            save_folder: out.join("photos"),
            save_credit: false,
            ctx: RunContext::default(),
        };
        let done = download::run_next(&dl, &id, &env).await.unwrap();
        eprintln!(
            "photo job: {:?} files: {:?} error: {:?}",
            done.status, done.files, done.error
        );
        assert_eq!(done.status, JobStatus::Done);
        assert!(done.files.iter().any(|f| f.ends_with(".png")));
    }

    assert!(engines.locate(EngineName::YtDlp).0.is_some());
    std::fs::remove_dir_all(root).ok();
}

/// Downloads the real latest yt-dlp from GitHub. Needs internet:
///   SAATHVAN_E2E_NET=1 cargo test --test engines_e2e updates -- --nocapture
#[tokio::test]
async fn updates_engines_from_github() {
    if std::env::var("SAATHVAN_E2E_NET").is_err() {
        eprintln!("skipped: set SAATHVAN_E2E_NET=1");
        return;
    }
    let dir = std::env::temp_dir().join(format!("saathvan-update-{}", std::process::id()));
    let engines = Engines::new(dir.clone());
    let version = engines
        .update(EngineName::YtDlp)
        .await
        .expect("update yt-dlp");
    eprintln!("yt-dlp updated to {version:?}");
    assert!(version.is_some());
    assert_eq!(
        engines.locate(EngineName::YtDlp).1,
        saathvan_lib::engines::EngineSource::Managed
    );
    // A second run finds it current and downloads nothing.
    assert_eq!(
        engines
            .update(EngineName::YtDlp)
            .await
            .expect("second update"),
        version
    );
    std::fs::remove_dir_all(dir).ok();
}
