//! File names, folders and the credit text saved with each download.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::model::ProbeResult;

/// Makes a title safe to use as a file or folder name on Windows and macOS.
pub fn safe_name(name: &str, max_chars: usize) -> String {
    const RESERVED: &[&str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let truncated: String = collapsed.chars().take(max_chars).collect();
    let trimmed = truncated.trim().trim_end_matches(['.', ' ']).to_string();
    if trimmed.is_empty() {
        "Untitled".into()
    } else if RESERVED.contains(&trimmed.to_ascii_uppercase().as_str()) {
        format!("{trimmed}_")
    } else {
        trimmed
    }
}

/// A path in `dir` named `stem.ext` that doesn't exist yet: `stem (2).ext` and so on.
pub fn unique_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{stem}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}).{ext}")))
        .find(|p| !p.exists())
        .expect("unbounded range")
}

/// Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn today() -> String {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// The text file saved next to downloads: creator and source link, plus the caption when asked.
pub fn credit_text(probe: &ProbeResult, include_caption: bool, date: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", probe.title));
    if let Some(c) = &probe.creator {
        out.push_str(&format!("Creator: {c}\n"));
    }
    if let Some(c) = &probe.creator_url {
        out.push_str(&format!("Creator link: {c}\n"));
    }
    out.push_str(&format!("Platform: {}\n", probe.link.platform_name));
    out.push_str(&format!("Source: {}\n", probe.source_url));
    out.push_str(&format!("Saved with Saathvan on {date}\n"));
    if include_caption {
        if let Some(caption) = &probe.caption {
            out.push_str("\nCaption:\n");
            out.push_str(caption.trim());
            out.push('\n');
        }
    }
    out.push_str("\nPlease credit the creator when you reuse this, and respect their rights.\n");
    out
}

/// Files in `dir` (not sub-folders) changed at or after `since`, skipping partial downloads.
pub fn files_changed_since(dir: &Path, since: SystemTime) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return vec![];
    };
    let mut out: Vec<PathBuf> = read
        .filter_map(Result::ok)
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            !(name.ends_with(".part")
                || name.ends_with(".ytdl")
                || name.ends_with(".temp")
                || name.contains(".part-frag")
                || name.starts_with('.'))
        })
        .filter(|e| {
            e.metadata()
                .and_then(|m| m.modified())
                .map(|t| t >= since)
                .unwrap_or(false)
        })
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::detect;

    #[test]
    fn makes_safe_names() {
        assert_eq!(safe_name("a/b:c*d?", 50), "a b c d");
        assert_eq!(safe_name("  dots... ", 50), "dots");
        assert_eq!(safe_name("CON", 50), "CON_");
        assert_eq!(safe_name("", 50), "Untitled");
        assert_eq!(safe_name("abcdef", 3), "abc");
        assert_eq!(safe_name("नमस्ते दुनिया", 50), "नमस्ते दुनिया");
    }

    #[test]
    fn converts_days_to_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_436), (2025, 12, 14));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }

    #[test]
    fn writes_credit_with_optional_caption() {
        let probe = ProbeResult {
            link: detect("https://youtu.be/a").unwrap(),
            title: "Clip".into(),
            creator: Some("Asha".into()),
            creator_url: None,
            caption: Some("Hello".into()),
            source_url: "https://youtu.be/a".into(),
            is_collection: false,
            items: vec![],
        };
        let with = credit_text(&probe, true, "2026-12-14");
        assert!(with.contains("Creator: Asha\n"));
        assert!(with.contains("Source: https://youtu.be/a\n"));
        assert!(with.contains("Caption:\nHello"));
        assert!(!credit_text(&probe, false, "2026-12-14").contains("Caption:"));
    }

    #[test]
    fn finds_unique_paths_and_new_files() {
        let dir = std::env::temp_dir().join(format!("saathvan-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let start = SystemTime::now() - std::time::Duration::from_secs(1);
        std::fs::write(dir.join("a.txt"), "x").unwrap();
        std::fs::write(dir.join("b.mp4.part"), "x").unwrap();
        assert_eq!(unique_path(&dir, "a", "txt"), dir.join("a (2).txt"));
        assert_eq!(files_changed_since(&dir, start), vec![dir.join("a.txt")]);
        std::fs::remove_dir_all(dir).ok();
    }
}
