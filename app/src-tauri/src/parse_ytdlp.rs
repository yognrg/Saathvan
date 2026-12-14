//! Turns `yt-dlp -J --flat-playlist` output into a preview.

use serde_json::Value;
use std::collections::BTreeSet;

use crate::model::{Engine, ItemKind, LinkInfo, MediaItem, Platform, ProbeResult, QualityOption};

fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
}

fn u(v: &Value, key: &str) -> Option<u64> {
    v.get(key)
        .and_then(|x| x.as_u64().or_else(|| x.as_f64().map(|f| f.max(0.0) as u64)))
}

fn f(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

const VIDEO_EXTS: &[&str] = &[
    "mp4", "webm", "mkv", "mov", "flv", "m4v", "avi", "3gp", "ts", "mpd", "m3u8",
];
const AUDIO_EXTS: &[&str] = &[
    "m4a", "mp3", "aac", "ogg", "opus", "oga", "wav", "flac", "weba",
];

fn known(v: &Value, key: &str) -> bool {
    !matches!(v.get(key), None | Some(Value::Null))
}

/// Whether a format carries video (`vcodec`) or audio (`acodec`).
/// yt-dlp leaves codecs null when it can't tell, e.g. for a direct file link,
/// so fall back to the size, bitrate and container.
fn has_codec(fmt: &Value, key: &str) -> bool {
    match fmt.get(key).and_then(Value::as_str) {
        Some("none") => false,
        Some(_) => true,
        None => {
            let ext = fmt
                .get("ext")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            let video_ext = VIDEO_EXTS.contains(&ext.as_str());
            let audio_ext = AUDIO_EXTS.contains(&ext.as_str());
            match key {
                "vcodec" => {
                    known(fmt, "height") || known(fmt, "width") || known(fmt, "vbr") || video_ext
                }
                // A video container with unknown codecs usually holds sound too.
                _ => {
                    known(fmt, "abr")
                        || known(fmt, "asr")
                        || audio_ext
                        || (video_ext && !known(fmt, "vbr"))
                }
            }
        }
    }
}

fn size_of(fmt: &Value) -> Option<u64> {
    u(fmt, "filesize").or_else(|| u(fmt, "filesize_approx"))
}

/// The largest thumbnail: by area when known, otherwise the last listed (yt-dlp sorts ascending).
pub fn best_thumbnail(info: &Value) -> Option<(String, Option<u32>, Option<u32>)> {
    let thumbs = info.get("thumbnails").and_then(Value::as_array);
    if let Some(list) = thumbs.filter(|l| !l.is_empty()) {
        let with_url: Vec<&Value> = list.iter().filter(|t| s(t, "url").is_some()).collect();
        let by_area = with_url
            .iter()
            .filter_map(|t| Some((u(t, "width")? * u(t, "height")?, *t)))
            .max_by_key(|(a, _)| *a)
            .map(|(_, t)| t);
        let pick = by_area.or_else(|| with_url.last().copied())?;
        return Some((
            s(pick, "url")?,
            u(pick, "width").map(|x| x as u32),
            u(pick, "height").map(|x| x as u32),
        ));
    }
    s(info, "thumbnail").map(|url| (url, None, None))
}

fn quality_label(h: u32) -> String {
    match h {
        4320.. => format!("{h}p 8K"),
        2160.. => format!("{h}p 4K"),
        1440.. => format!("{h}p 2K"),
        720.. => format!("{h}p HD"),
        _ => format!("{h}p"),
    }
}

/// Qualities that really exist, highest first, each with an estimated size (video + best audio).
pub fn qualities(info: &Value) -> Vec<QualityOption> {
    let formats = match info.get("formats").and_then(Value::as_array) {
        Some(f) => f,
        None => return vec![],
    };
    let best_audio = formats
        .iter()
        .filter(|f| has_codec(f, "acodec") && !has_codec(f, "vcodec"))
        .filter_map(size_of)
        .max();
    let heights: BTreeSet<u32> = formats
        .iter()
        .filter(|f| has_codec(f, "vcodec"))
        .filter_map(|f| u(f, "height").map(|h| h as u32))
        .filter(|h| *h > 0)
        .collect();
    let mut out: Vec<QualityOption> = heights
        .iter()
        .rev()
        .map(|&h| {
            let video = formats
                .iter()
                .filter(|f| has_codec(f, "vcodec") && u(f, "height") == Some(h as u64))
                .filter_map(|f| {
                    let sz = size_of(f)?;
                    // A muxed format already contains audio.
                    Some(if has_codec(f, "acodec") {
                        sz
                    } else {
                        sz + best_audio.unwrap_or(0)
                    })
                })
                .max();
            QualityOption {
                id: h.to_string(),
                label: quality_label(h),
                height: Some(h),
                size_bytes: video,
            }
        })
        .collect();
    if out.is_empty() && formats.iter().any(|f| has_codec(f, "vcodec")) {
        out.push(QualityOption {
            id: "best".into(),
            label: "Best available".into(),
            height: None,
            size_bytes: None,
        });
    }
    out
}

/// Subtitle languages the post really has (not automatic captions), English first.
pub fn subtitle_languages(info: &Value) -> Vec<String> {
    let mut langs: Vec<String> = info
        .get("subtitles")
        .and_then(Value::as_object)
        .map(|m| m.keys().filter(|k| *k != "live_chat").cloned().collect())
        .unwrap_or_default();
    langs.sort_by_key(|l| (!l.starts_with("en"), l.clone()));
    langs
}

fn single_items(
    info: &Value,
    platform: Platform,
    prefix: &str,
    index: Option<u32>,
    out: &mut Vec<MediaItem>,
) {
    let source_url = s(info, "webpage_url")
        .or_else(|| s(info, "original_url"))
        .or_else(|| s(info, "url"))
        .unwrap_or_default();
    let title = s(info, "title").unwrap_or_else(|| "Untitled".into());
    let formats = info
        .get("formats")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let has_video = formats.iter().any(|f| has_codec(f, "vcodec"));
    let has_audio = formats.iter().any(|f| has_codec(f, "acodec"));
    let thumb = best_thumbnail(info);
    let duration = f(info, "duration");
    let base = MediaItem {
        id: String::new(),
        kind: ItemKind::Video,
        title: title.clone(),
        preview_url: thumb.as_ref().map(|t| t.0.clone()),
        qualities: vec![],
        formats: vec![],
        languages: vec![],
        size_bytes: None,
        width: u(info, "width").map(|x| x as u32),
        height: u(info, "height").map(|x| x as u32),
        duration,
        index,
        engine: Engine::YtDlp,
        source_url,
    };

    if has_video {
        // X serves GIFs as silent MP4s.
        let is_gif = platform == Platform::X && !has_audio;
        let q = qualities(info);
        out.push(MediaItem {
            id: format!("{prefix}video"),
            kind: if is_gif {
                ItemKind::Gif
            } else {
                ItemKind::Video
            },
            size_bytes: q.first().and_then(|x| x.size_bytes),
            qualities: q,
            formats: if is_gif {
                vec!["mp4".into(), "gif".into()]
            } else {
                vec!["mp4".into()]
            },
            ..base.clone()
        });
    }
    if has_audio {
        out.push(MediaItem {
            id: format!("{prefix}audio"),
            kind: ItemKind::Audio,
            title: format!("{title} (audio)"),
            formats: vec!["mp3".into(), "m4a".into()],
            width: None,
            height: None,
            ..base.clone()
        });
    }
    if let Some((url, w, h)) = thumb {
        out.push(MediaItem {
            id: format!("{prefix}thumbnail"),
            kind: ItemKind::Thumbnail,
            title: format!("{title} (thumbnail)"),
            preview_url: Some(url),
            formats: vec!["jpg".into()],
            width: w,
            height: h,
            duration: None,
            ..base.clone()
        });
    }
    let langs = subtitle_languages(info);
    if !langs.is_empty() {
        out.push(MediaItem {
            id: format!("{prefix}subtitles"),
            kind: ItemKind::Subtitles,
            title: format!("{title} (subtitles)"),
            formats: vec!["srt".into(), "vtt".into()],
            languages: langs,
            width: None,
            height: None,
            duration: None,
            ..base
        });
    }
}

fn caption_item(title: &str, source_url: &str) -> MediaItem {
    MediaItem {
        id: "caption".into(),
        kind: ItemKind::Caption,
        title: format!("{title} (caption and details)"),
        preview_url: None,
        qualities: vec![],
        formats: vec!["txt".into()],
        languages: vec![],
        size_bytes: None,
        width: None,
        height: None,
        duration: None,
        index: None,
        engine: Engine::Local,
        source_url: source_url.into(),
    }
}

fn flat_entry_item(entry: &Value, index: u32, fallback_url: &str) -> Option<MediaItem> {
    let url = s(entry, "url").or_else(|| s(entry, "webpage_url"))?;
    let url = if url.starts_with("http") {
        url
    } else {
        fallback_url.to_string()
    };
    Some(MediaItem {
        id: format!("e{index}-video"),
        kind: ItemKind::Video,
        title: s(entry, "title").unwrap_or_else(|| format!("Item {index}")),
        preview_url: best_thumbnail(entry).map(|t| t.0),
        qualities: ["best", "2160", "1080", "720", "480", "360"]
            .iter()
            .map(|h| QualityOption {
                id: (*h).into(),
                label: if *h == "best" {
                    "Best available".into()
                } else {
                    format!("Up to {h}p")
                },
                height: h.parse().ok(),
                size_bytes: None,
            })
            .collect(),
        formats: vec!["mp4".into(), "mp3".into(), "m4a".into()],
        languages: vec![],
        size_bytes: None,
        width: None,
        height: None,
        duration: f(entry, "duration"),
        index: Some(index),
        engine: Engine::YtDlp,
        source_url: url,
    })
}

pub fn parse(json: &str, link: LinkInfo) -> Result<ProbeResult, serde_json::Error> {
    let info: Value = serde_json::from_str(json)?;
    let platform = link.platform;
    let source_url = s(&info, "webpage_url").unwrap_or_else(|| link.url.clone());
    let title = s(&info, "title").unwrap_or_else(|| "Untitled".into());
    let creator = s(&info, "uploader")
        .or_else(|| s(&info, "channel"))
        .or_else(|| s(&info, "uploader_id"));
    let creator_url = s(&info, "uploader_url").or_else(|| s(&info, "channel_url"));
    let caption = s(&info, "description");
    let mut items = Vec::new();

    let is_playlist = matches!(
        info.get("_type").and_then(Value::as_str),
        Some("playlist" | "multi_video")
    );
    if is_playlist {
        let entries = info
            .get("entries")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (i, entry) in entries.iter().enumerate() {
            let index = i as u32 + 1;
            if entry.get("formats").is_some() {
                // Full entry, e.g. a post with several videos.
                let mut sub = Vec::new();
                single_items(
                    entry,
                    platform,
                    &format!("e{index}-"),
                    Some(index),
                    &mut sub,
                );
                items.extend(
                    sub.into_iter()
                        .filter(|it| matches!(it.kind, ItemKind::Video | ItemKind::Gif)),
                );
            } else if let Some(item) = flat_entry_item(entry, index, &source_url) {
                items.push(item);
            }
        }
    } else {
        single_items(&info, platform, "", None, &mut items);
    }
    if caption.is_some() || creator.is_some() {
        items.push(caption_item(&title, &source_url));
    }

    Ok(ProbeResult {
        link,
        title,
        creator,
        creator_url,
        caption,
        source_url,
        is_collection: is_playlist,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::detect;
    use crate::model::ItemKind::*;

    const VIDEO: &str = r#"{
        "_type": "video", "id": "abc", "title": "Sample clip", "uploader": "Sample Creator",
        "uploader_url": "https://www.youtube.com/@sample", "description": "A test description",
        "webpage_url": "https://www.youtube.com/watch?v=abc", "duration": 61.5,
        "thumbnails": [
            {"url": "https://i.example/small.jpg", "width": 120, "height": 90},
            {"url": "https://i.example/max.jpg", "width": 1280, "height": 720},
            {"url": "https://i.example/nosize.webp"}
        ],
        "formats": [
            {"format_id": "140", "ext": "m4a", "vcodec": "none", "acodec": "mp4a.40.2", "filesize": 1000},
            {"format_id": "251", "ext": "webm", "vcodec": "none", "acodec": "opus", "filesize": 1200},
            {"format_id": "18", "ext": "mp4", "vcodec": "avc1", "acodec": "mp4a", "height": 360, "filesize": 5000},
            {"format_id": "137", "ext": "mp4", "vcodec": "avc1", "acodec": "none", "height": 1080, "filesize": 20000},
            {"format_id": "136", "ext": "mp4", "vcodec": "avc1", "acodec": "none", "height": 720, "filesize_approx": 9000},
            {"format_id": "sb0", "ext": "mhtml", "vcodec": "none", "acodec": "none"}
        ],
        "subtitles": {"fr": [{"ext": "vtt"}], "en-GB": [{"ext": "vtt"}], "live_chat": [{"ext": "json"}]}
    }"#;

    #[test]
    fn parses_a_single_video_into_every_item_type() {
        let r = parse(VIDEO, detect("https://youtu.be/abc").unwrap()).unwrap();
        let kinds: Vec<_> = r.items.iter().map(|i| i.kind).collect();
        assert_eq!(kinds, vec![Video, Audio, Thumbnail, Subtitles, Caption]);
        assert_eq!(r.creator.as_deref(), Some("Sample Creator"));
        assert!(!r.is_collection);
    }

    #[test]
    fn lists_only_existing_qualities_with_sizes() {
        let info: Value = serde_json::from_str(VIDEO).unwrap();
        let q = qualities(&info);
        let ids: Vec<_> = q.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, vec!["1080", "720", "360"]);
        assert_eq!(q[0].size_bytes, Some(21200)); // video + best audio
        assert_eq!(q[1].size_bytes, Some(10200)); // approximate size counts
        assert_eq!(q[2].size_bytes, Some(5000)); // muxed, audio already inside
        assert_eq!(q[0].label, "1080p HD");
    }

    #[test]
    fn picks_largest_thumbnail_and_orders_subtitles() {
        let info: Value = serde_json::from_str(VIDEO).unwrap();
        assert_eq!(
            best_thumbnail(&info).unwrap().0,
            "https://i.example/max.jpg"
        );
        assert_eq!(subtitle_languages(&info), vec!["en-GB", "fr"]);
    }

    #[test]
    fn parses_flat_playlists() {
        let json = r#"{"_type": "playlist", "title": "My list", "uploader": "Me",
            "webpage_url": "https://www.youtube.com/playlist?list=PL1",
            "entries": [
                {"_type": "url", "url": "https://www.youtube.com/watch?v=a", "title": "One"},
                {"_type": "url", "url": "https://www.youtube.com/watch?v=b", "title": "Two"}
            ]}"#;
        let r = parse(
            json,
            detect("https://www.youtube.com/playlist?list=PL1").unwrap(),
        )
        .unwrap();
        assert!(r.is_collection);
        assert_eq!(r.items.len(), 3);
        assert_eq!(r.items[1].index, Some(2));
        assert_eq!(r.items[1].source_url, "https://www.youtube.com/watch?v=b");
    }

    #[test]
    fn guesses_codecs_for_direct_file_links() {
        // What yt-dlp's generic extractor returns for a plain .mp4 link.
        let json = r#"{"_type": "video", "title": "clip", "webpage_url": "http://127.0.0.1/clip.mp4",
            "formats": [{"format_id": "mp4", "ext": "mp4", "vcodec": null, "acodec": null, "abr": null, "height": null}]}"#;
        let r = parse(json, detect("http://127.0.0.1/clip.mp4").unwrap()).unwrap();
        let kinds: Vec<_> = r.items.iter().map(|i| i.kind).collect();
        assert_eq!(kinds, vec![Video, Audio]);
        assert_eq!(r.items[0].qualities[0].id, "best");

        let audio = r#"{"title": "a", "formats": [{"format_id": "0", "ext": "mp3", "vcodec": null, "acodec": null}]}"#;
        let r = parse(audio, detect("https://example.org/a.mp3").unwrap()).unwrap();
        assert_eq!(
            r.items.iter().map(|i| i.kind).collect::<Vec<_>>(),
            vec![Audio]
        );
    }

    #[test]
    fn marks_silent_x_videos_as_gifs() {
        let json = r#"{"title": "gif", "webpage_url": "https://x.com/a/status/1",
            "formats": [{"format_id": "0", "ext": "mp4", "vcodec": "avc1", "acodec": "none", "height": 300}]}"#;
        let r = parse(json, detect("https://x.com/a/status/1").unwrap()).unwrap();
        assert_eq!(r.items[0].kind, Gif);
        assert_eq!(r.items[0].formats, vec!["mp4", "gif"]);
    }
}
