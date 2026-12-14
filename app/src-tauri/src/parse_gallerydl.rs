//! Turns `gallery-dl -j` output into a preview.
//!
//! gallery-dl prints a JSON array of messages:
//! `[2, {directory metadata}]`, `[3, "file url", {file metadata}]` and `[6, "child url", {metadata}]`.

use serde_json::{Deserializer, Value};

use crate::model::{Engine, ItemKind, LinkInfo, MediaItem, ProbeResult};

const MSG_DIRECTORY: i64 = 2;
const MSG_URL: i64 = 3;
const MSG_QUEUE: i64 = 6;

fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
}

fn u32_of(v: &Value, key: &str) -> Option<u32> {
    v.get(key)
        .and_then(Value::as_u64)
        .map(|x| x as u32)
        .filter(|x| *x > 0)
}

/// The post text, under whichever key this platform uses.
pub fn caption_of(meta: &Value) -> Option<String> {
    ["description", "content", "caption", "selftext", "text"]
        .iter()
        .find_map(|k| s(meta, k))
}

/// The creator's handle or name, under whichever key this platform uses.
pub fn creator_of(meta: &Value) -> Option<String> {
    for key in ["username", "uploader", "owner", "author", "user", "pinner"] {
        match meta.get(key) {
            Some(Value::String(x)) if !x.trim().is_empty() => return Some(x.trim().into()),
            Some(obj @ Value::Object(_)) => {
                if let Some(name) = ["name", "username", "nick", "full_name"]
                    .iter()
                    .find_map(|k| s(obj, k))
                {
                    return Some(name);
                }
            }
            _ => {}
        }
    }
    None
}

fn kind_for(ext: &str, meta: &Value) -> ItemKind {
    if meta.get("type").and_then(Value::as_str) == Some("animated_gif") {
        return ItemKind::Gif;
    }
    match ext.to_ascii_lowercase().as_str() {
        "mp4" | "webm" | "mov" | "m4v" | "mkv" | "m3u8" => ItemKind::Video,
        "gif" => ItemKind::Gif,
        "mp3" | "m4a" | "aac" | "ogg" | "opus" | "wav" => ItemKind::Audio,
        _ => ItemKind::Image,
    }
}

fn ext_from_url(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    let last = path.rsplit('/').next()?;
    let (_, ext) = last.rsplit_once('.')?;
    (ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric()))
        .then(|| ext.to_ascii_lowercase())
}

fn short_title(text: &str) -> String {
    let first = text.lines().next().unwrap_or("").trim();
    if first.chars().count() > 80 {
        format!("{}…", first.chars().take(80).collect::<String>().trim_end())
    } else {
        first.to_string()
    }
}

/// Reads every JSON array gallery-dl printed and returns their messages in order.
pub fn messages(json: &str) -> Result<Vec<Value>, serde_json::Error> {
    let mut out = Vec::new();
    for value in Deserializer::from_str(json).into_iter::<Value>() {
        match value? {
            Value::Array(list) => out.extend(list),
            other => out.push(other),
        }
    }
    Ok(out)
}

pub fn parse(json: &str, link: LinkInfo) -> Result<ProbeResult, serde_json::Error> {
    let msgs = messages(json)?;
    let mut dir_meta: Option<Value> = None;
    let mut items: Vec<MediaItem> = Vec::new();
    let mut file_index = 0u32;
    let mut queue_index = 0u32;

    for msg in &msgs {
        let Some(arr) = msg.as_array() else { continue };
        let Some(kind) = arr.first().and_then(Value::as_i64) else {
            continue;
        };
        match kind {
            MSG_DIRECTORY => {
                if dir_meta.is_none() {
                    dir_meta = arr.get(1).cloned();
                }
            }
            MSG_URL => {
                let Some(url) = arr.get(1).and_then(Value::as_str) else {
                    continue;
                };
                let meta = arr.get(2).cloned().unwrap_or(Value::Null);
                if dir_meta.is_none() {
                    dir_meta = Some(meta.clone());
                }
                file_index += 1;
                let ext = s(&meta, "extension")
                    .or_else(|| ext_from_url(url))
                    .unwrap_or_else(|| "jpg".into());
                let kind = kind_for(&ext, &meta);
                let cover = ["display_url", "thumbnail", "preview", "poster"]
                    .iter()
                    .find_map(|k| s(&meta, k));
                let label = match kind {
                    ItemKind::Video => "Video",
                    ItemKind::Gif => "GIF",
                    ItemKind::Audio => "Audio",
                    _ => "Photo",
                };
                items.push(MediaItem {
                    id: format!("f{file_index}"),
                    kind,
                    title: format!("{label} {file_index}"),
                    preview_url: if kind == ItemKind::Image {
                        Some(url.to_string())
                    } else {
                        cover.clone()
                    },
                    qualities: vec![],
                    formats: match kind {
                        ItemKind::Gif => vec!["mp4".into(), "gif".into()],
                        ItemKind::Video => vec!["mp4".into()],
                        _ => vec![ext.clone()],
                    },
                    languages: vec![],
                    size_bytes: meta.get("filesize").and_then(Value::as_u64),
                    width: u32_of(&meta, "width"),
                    height: u32_of(&meta, "height"),
                    duration: meta.get("duration").and_then(Value::as_f64),
                    index: Some(file_index),
                    engine: Engine::GalleryDl,
                    source_url: link.url.clone(),
                });
                // A reel or video cover can be saved on its own.
                if matches!(kind, ItemKind::Video | ItemKind::Gif) {
                    if let Some(cover) = cover {
                        items.push(MediaItem {
                            id: format!("f{file_index}-cover"),
                            kind: ItemKind::Thumbnail,
                            title: format!("Cover of {} {file_index}", label.to_lowercase()),
                            preview_url: Some(cover.clone()),
                            qualities: vec![],
                            formats: vec![ext_from_url(&cover)
                                .filter(|e| e != "webp")
                                .unwrap_or_else(|| "jpg".into())],
                            languages: vec![],
                            size_bytes: None,
                            width: None,
                            height: None,
                            duration: None,
                            index: None,
                            engine: Engine::GalleryDl,
                            source_url: cover,
                        });
                    }
                }
            }
            MSG_QUEUE => {
                let Some(url) = arr.get(1).and_then(Value::as_str) else {
                    continue;
                };
                let meta = arr.get(2).cloned().unwrap_or(Value::Null);
                queue_index += 1;
                items.push(MediaItem {
                    id: format!("q{queue_index}"),
                    kind: ItemKind::Image,
                    title: s(&meta, "title").unwrap_or_else(|| format!("Post {queue_index}")),
                    preview_url: None,
                    qualities: vec![],
                    formats: vec!["original".into()],
                    languages: vec![],
                    size_bytes: None,
                    width: None,
                    height: None,
                    duration: None,
                    index: None,
                    engine: Engine::GalleryDl,
                    source_url: url.to_string(),
                });
            }
            _ => {}
        }
    }

    let meta = dir_meta.unwrap_or(Value::Null);
    let caption = caption_of(&meta);
    let creator = creator_of(&meta);
    let title = s(&meta, "title")
        .or_else(|| {
            caption
                .as_deref()
                .map(short_title)
                .filter(|t| !t.is_empty())
        })
        .unwrap_or_else(|| format!("{} post", link.platform_name));
    let source_url = s(&meta, "post_url").unwrap_or_else(|| link.url.clone());
    let media_count = items
        .iter()
        .filter(|i| i.kind != ItemKind::Thumbnail)
        .count();

    if caption.is_some() || creator.is_some() {
        items.push(MediaItem {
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
            source_url: source_url.clone(),
        });
    }

    Ok(ProbeResult {
        link,
        title,
        creator,
        creator_url: None,
        caption,
        source_url,
        is_collection: media_count > 1,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::detect;

    const CAROUSEL: &str = r#"[
        [2, {"username": "sample.creator", "description": "Weekend sketches\nsecond line", "post_url": "https://www.instagram.com/p/XYZ/"}],
        [3, "https://cdn.example/1.jpg?x=1", {"extension": "jpg", "num": 1, "width": 1080, "height": 1350}],
        [3, "https://cdn.example/2.mp4", {"extension": "mp4", "num": 2, "display_url": "https://cdn.example/2-cover.jpg"}],
        [3, "https://cdn.example/3.webp", {"num": 3}]
    ]"#;

    #[test]
    fn parses_a_carousel_with_cover_and_caption() {
        let r = parse(
            CAROUSEL,
            detect("https://www.instagram.com/p/XYZ/").unwrap(),
        )
        .unwrap();
        let ids: Vec<_> = r.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, vec!["f1", "f2", "f2-cover", "f3", "caption"]);
        assert_eq!(r.items[0].kind, ItemKind::Image);
        assert_eq!(r.items[1].kind, ItemKind::Video);
        assert_eq!(r.items[2].kind, ItemKind::Thumbnail);
        assert_eq!(r.items[3].formats, vec!["webp"]);
        assert_eq!(r.creator.as_deref(), Some("sample.creator"));
        assert_eq!(r.title, "Weekend sketches");
        assert!(r.is_collection);
    }

    #[test]
    fn reads_nested_creators_and_x_gifs() {
        let json = r#"[[2, {"content": "hello", "author": {"name": "handle", "nick": "Nick"}}],
                       [3, "https://video.example/a.mp4", {"extension": "mp4", "type": "animated_gif"}]]"#;
        let r = parse(json, detect("https://x.com/handle/status/1").unwrap()).unwrap();
        assert_eq!(r.creator.as_deref(), Some("handle"));
        assert_eq!(r.items[0].kind, ItemKind::Gif);
        assert!(!r.is_collection);
    }

    #[test]
    fn keeps_queue_links_and_reads_several_arrays() {
        let json = r#"[[6, "https://www.pinterest.com/pin/1/", {"title": "Pin one"}]]
                      [[6, "https://www.pinterest.com/pin/2/", {}]]"#;
        let r = parse(json, detect("https://www.pinterest.com/me/board/").unwrap()).unwrap();
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.items[0].title, "Pin one");
        assert_eq!(r.items[1].source_url, "https://www.pinterest.com/pin/2/");
        assert_eq!(r.title, "Pinterest post");
    }
}
