use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const SNAPSHOTS_FILENAME: &str = "oriel-snapshots.json";
const MAX_SNAPSHOT_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitPaneLayout {
    #[default]
    Single,
    SideBySide,
    Stacked,
    ThreePane,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceSnapshot {
    pub name: String,
    pub created_at_ms: u64,
    pub theme_preset_id: Option<String>,
    pub pinned_urls: Vec<String>,
    pub open_urls: Vec<String>,
    pub split_layout: SplitPaneLayout,
}

impl SpaceSnapshot {
    pub fn new(
        name: impl Into<String>,
        theme_preset_id: Option<String>,
        pinned_urls: Vec<String>,
        open_urls: Vec<String>,
        split_layout: SplitPaneLayout,
    ) -> Self {
        let created_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        Self {
            name: name.into(),
            created_at_ms,
            theme_preset_id,
            pinned_urls,
            open_urls,
            split_layout,
        }
    }
}

pub struct SnapshotStore {
    path: PathBuf,
}

impl SnapshotStore {
    pub fn for_profile(profile_dir: &Path) -> Self {
        Self {
            path: profile_dir.join(SNAPSHOTS_FILENAME),
        }
    }

    pub fn load(&self) -> Vec<SpaceSnapshot> {
        let Ok(meta) = std::fs::metadata(&self.path) else {
            return Vec::new();
        };
        if meta.len() > MAX_SNAPSHOT_BYTES {
            return Vec::new();
        }
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save_snapshot(&self, snapshot: SpaceSnapshot) -> std::io::Result<Vec<SpaceSnapshot>> {
        let mut all = self.load();
        all.retain(|existing| existing.name != snapshot.name);
        all.push(snapshot);
        self.write_all(&all)?;
        Ok(all)
    }

    pub fn delete(&self, name: &str) -> std::io::Result<Vec<SpaceSnapshot>> {
        let mut all = self.load();
        all.retain(|existing| existing.name != name);
        self.write_all(&all)?;
        Ok(all)
    }

    pub fn get(&self, name: &str) -> Option<SpaceSnapshot> {
        self.load().into_iter().find(|s| s.name == name)
    }

    fn write_all(&self, all: &[SpaceSnapshot]) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let encoded = serde_json::to_vec(all)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, encoded)?;
        std::fs::rename(tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_lists_replaces_and_deletes_snapshots() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("oriel-snap-test-{nanos}"));
        let store = SnapshotStore::for_profile(&dir);
        let snap = SpaceSnapshot::new(
            "Coding",
            Some("obsidian-glass".to_owned()),
            vec!["https://github.com".to_owned()],
            vec!["https://docs.rs".to_owned()],
            SplitPaneLayout::SideBySide,
        );
        store.save_snapshot(snap).unwrap();
        assert_eq!(store.load().len(), 1);
        assert_eq!(
            store.get("Coding").unwrap().split_layout,
            SplitPaneLayout::SideBySide
        );
        store.delete("Coding").unwrap();
        assert!(store.load().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
