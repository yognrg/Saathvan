//! Download history. Stored only on this device, searchable, and clearable.

use std::path::{Path, PathBuf};

use crate::model::HistoryEntry;

const MAX_ENTRIES: usize = 1000;

pub struct History {
    path: PathBuf,
    entries: Vec<HistoryEntry>,
}

impl History {
    pub fn load(path: PathBuf) -> Self {
        let entries = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self { path, entries }
    }

    fn persist(&self) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec(&self.entries)?)?;
        std::fs::rename(tmp, &self.path)
    }

    /// Newest first.
    pub fn add(&mut self, entry: HistoryEntry) -> std::io::Result<()> {
        self.entries.retain(|e| e.id != entry.id);
        self.entries.insert(0, entry);
        self.entries.truncate(MAX_ENTRIES);
        self.persist()
    }

    pub fn search(&self, query: &str) -> Vec<HistoryEntry> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        self.entries
            .iter()
            .filter(|e| {
                let hay = format!(
                    "{} {} {} {:?}",
                    e.title,
                    e.source_url,
                    e.creator.as_deref().unwrap_or(""),
                    e.platform
                )
                .to_lowercase();
                words.iter().all(|w| hay.contains(w))
            })
            .cloned()
            .collect()
    }

    pub fn remove(&mut self, id: &str) -> std::io::Result<()> {
        self.entries.retain(|e| e.id != id);
        self.persist()
    }

    pub fn clear(&mut self) -> std::io::Result<()> {
        self.entries.clear();
        self.persist()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Platform;

    fn entry(id: &str, title: &str, creator: Option<&str>) -> HistoryEntry {
        HistoryEntry {
            id: id.into(),
            title: title.into(),
            platform: Platform::Youtube,
            source_url: format!("https://youtu.be/{id}"),
            creator: creator.map(String::from),
            files: vec![],
            folder: None,
            finished_at: 1,
        }
    }

    #[test]
    fn adds_searches_removes_and_clears() {
        let path =
            std::env::temp_dir().join(format!("saathvan-history-{}.json", std::process::id()));
        let mut h = History::load(path.clone());
        h.add(entry("a", "Morning walk", Some("Asha"))).unwrap();
        h.add(entry("b", "Evening lesson", Some("Ravi"))).unwrap();
        assert_eq!(h.search("").len(), 2);
        assert_eq!(h.search("")[0].id, "b");
        assert_eq!(h.search("asha")[0].id, "a");
        assert_eq!(h.search("lesson ravi").len(), 1);
        assert_eq!(h.search("youtube").len(), 2);

        let reloaded = History::load(path.clone());
        assert_eq!(reloaded.search("").len(), 2);

        h.remove("a").unwrap();
        assert_eq!(h.search("").len(), 1);
        h.clear().unwrap();
        assert!(History::load(path.clone()).search("").is_empty());
        std::fs::remove_file(path).ok();
    }
}
