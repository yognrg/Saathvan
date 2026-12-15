//! Recognises a pasted link and the platform it belongs to.

use regex::Regex;
use std::sync::LazyLock;
use url::Url;

use crate::model::{LinkInfo, Platform, Release};

/// A link written with its scheme: taken whole, so IP addresses and ports work.
static SCHEME_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\bhttps?://[^\s<>"']+"#).unwrap());

/// A bare domain such as `youtu.be/abc`.
static BARE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b((?:[a-z0-9-]+\.)+[a-z]{2,}(?::\d+)?(?:/[^\s<>"']*)?)"#).unwrap()
});

/// Finds the first link in pasted text. Bare domains get https.
pub fn extract_url(text: &str) -> Option<String> {
    let text = text.trim();
    let candidate = match SCHEME_URL.find(text) {
        Some(m) => m.as_str(),
        None => BARE_URL.captures(text)?.get(1)?.as_str(),
    };
    let candidate = candidate.trim_end_matches(['.', ',', ')', ']', '!', '?']);
    let with_scheme = if candidate.to_ascii_lowercase().starts_with("http://")
        || candidate.to_ascii_lowercase().starts_with("https://")
    {
        candidate.to_string()
    } else {
        format!("https://{candidate}")
    };
    let parsed = Url::parse(&with_scheme).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return None;
    }
    Some(parsed.to_string())
}

fn host_is(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

pub fn platform_for_host(host: &str) -> Platform {
    let host = host.to_ascii_lowercase();
    let h = host.as_str();
    if host_is(h, "youtube.com") || host_is(h, "youtu.be") || host_is(h, "youtube-nocookie.com") {
        Platform::Youtube
    } else if host_is(h, "instagram.com") || host_is(h, "instagr.am") {
        Platform::Instagram
    } else if host_is(h, "x.com") || host_is(h, "twitter.com") {
        Platform::X
    } else if host_is(h, "pin.it") || h.split('.').any(|p| p == "pinterest") {
        Platform::Pinterest
    } else if host_is(h, "facebook.com") || host_is(h, "fb.watch") || host_is(h, "fb.com") {
        Platform::Facebook
    } else if host_is(h, "reddit.com") || host_is(h, "redd.it") {
        Platform::Reddit
    } else if host_is(h, "threads.net") || host_is(h, "threads.com") {
        Platform::Threads
    } else if host_is(h, "linkedin.com") || host_is(h, "lnkd.in") {
        Platform::Linkedin
    } else if host_is(h, "snapchat.com") {
        Platform::Snapchat
    } else if host_is(h, "vimeo.com") {
        Platform::Vimeo
    } else if host_is(h, "twitch.tv") {
        Platform::Twitch
    } else if host_is(h, "soundcloud.com") {
        Platform::Soundcloud
    } else if host_is(h, "tumblr.com") {
        Platform::Tumblr
    } else if host_is(h, "tiktok.com") {
        Platform::Tiktok
    } else {
        Platform::Other
    }
}

pub fn platform_name(p: Platform) -> &'static str {
    match p {
        Platform::Youtube => "YouTube",
        Platform::Instagram => "Instagram",
        Platform::X => "X",
        Platform::Pinterest => "Pinterest",
        Platform::Facebook => "Facebook",
        Platform::Reddit => "Reddit",
        Platform::Threads => "Threads",
        Platform::Linkedin => "LinkedIn",
        Platform::Snapchat => "Snapchat",
        Platform::Vimeo => "Vimeo",
        Platform::Twitch => "Twitch",
        Platform::Soundcloud => "SoundCloud",
        Platform::Tumblr => "Tumblr",
        Platform::Tiktok => "TikTok",
        Platform::Other => "Web page",
    }
}

pub fn release_for(p: Platform) -> Release {
    match p {
        Platform::Youtube
        | Platform::Instagram
        | Platform::X
        | Platform::Pinterest
        | Platform::Facebook
        | Platform::Reddit => Release::V1,
        Platform::Threads => Release::V1_1,
        _ => Release::V1_2,
    }
}

fn note_for(p: Platform, url: &Url) -> Option<String> {
    let path = url.path().to_ascii_lowercase();
    match p {
        Platform::Instagram if path.starts_with("/stories") || path.contains("/highlights") => {
            Some(
                "Stories and highlights need a signed-in browser. Turn on login in Settings."
                    .into(),
            )
        }
        Platform::Threads => Some("Threads support is early and may miss some posts.".into()),
        Platform::Tiktok => {
            Some("TikTok is not available in every country, including India.".into())
        }
        Platform::Other => Some("Best effort: Saathvan will look for media on this page.".into()),
        _ if release_for(p) != Release::V1 => {
            Some("Early support: some posts may not work yet.".into())
        }
        _ => None,
    }
}

/// Recognises the first link in `text`. Returns `None` if there is no web link.
pub fn detect(text: &str) -> Option<LinkInfo> {
    let url = extract_url(text)?;
    let parsed = Url::parse(&url).ok()?;
    let platform = platform_for_host(parsed.host_str()?);
    Some(LinkInfo {
        note: note_for(platform, &parsed),
        url,
        platform,
        platform_name: platform_name(platform).into(),
        release: release_for(platform),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(text: &str) -> Platform {
        detect(text).expect("link").platform
    }

    #[test]
    fn recognises_v1_platforms() {
        assert_eq!(
            p("https://www.youtube.com/watch?v=abc123"),
            Platform::Youtube
        );
        assert_eq!(p("https://youtu.be/abc123"), Platform::Youtube);
        assert_eq!(p("https://m.youtube.com/shorts/abc"), Platform::Youtube);
        assert_eq!(
            p("https://www.instagram.com/reel/Cabc/"),
            Platform::Instagram
        );
        assert_eq!(p("https://x.com/someone/status/1"), Platform::X);
        assert_eq!(
            p("https://mobile.twitter.com/someone/status/1"),
            Platform::X
        );
        assert_eq!(p("https://in.pinterest.com/pin/123/"), Platform::Pinterest);
        assert_eq!(
            p("https://www.pinterest.co.uk/pin/123/"),
            Platform::Pinterest
        );
        assert_eq!(p("https://pin.it/abc"), Platform::Pinterest);
        assert_eq!(p("https://fb.watch/abc/"), Platform::Facebook);
        assert_eq!(
            p("https://old.reddit.com/r/x/comments/1/a/"),
            Platform::Reddit
        );
        assert_eq!(p("https://v.redd.it/abc"), Platform::Reddit);
    }

    #[test]
    fn recognises_later_platforms_and_other() {
        assert_eq!(p("https://www.threads.net/@a/post/b"), Platform::Threads);
        assert_eq!(p("https://vimeo.com/1"), Platform::Vimeo);
        assert_eq!(p("https://clips.twitch.tv/x"), Platform::Twitch);
        assert_eq!(p("https://example.org/page"), Platform::Other);
        assert_eq!(
            detect("https://vimeo.com/1").unwrap().release,
            Release::V1_2
        );
    }

    #[test]
    fn does_not_match_lookalike_hosts() {
        assert_eq!(p("https://notyoutube.com/watch"), Platform::Other);
        assert_eq!(p("https://x.com.evil.example/a"), Platform::Other);
    }

    #[test]
    fn extracts_link_from_surrounding_text() {
        let info = detect("look at this youtu.be/abc123, it's great!").unwrap();
        assert_eq!(info.url, "https://youtu.be/abc123");
        assert_eq!(info.platform, Platform::Youtube);
    }

    #[test]
    fn keeps_ports_ip_addresses_and_http() {
        let info = detect("http://127.0.0.1:8080/clip.mp4").unwrap();
        assert_eq!(info.url, "http://127.0.0.1:8080/clip.mp4");
        assert_eq!(info.platform, Platform::Other);
        assert_eq!(
            detect("example.org:8443/a").unwrap().url,
            "https://example.org:8443/a"
        );
    }

    #[test]
    fn rejects_text_without_a_link() {
        assert!(detect("").is_none());
        assert!(detect("hello there").is_none());
    }

    #[test]
    fn notes_story_links_need_login() {
        let info = detect("https://www.instagram.com/stories/someone/123/").unwrap();
        assert!(info.note.unwrap().contains("login"));
    }
}
