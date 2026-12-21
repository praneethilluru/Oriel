use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const TIME_CAPSULE_FILENAME: &str = "oriel-time-capsule.json";
const MAX_CAPSULE_BYTES: u64 = 2 * 1024 * 1024;
const DAY_MS: u64 = 86_400_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WakeTrigger {
    Manual,
    NextSession,
    Tomorrow,
    Weekend,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapsuleEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub domain: String,
    pub note: Option<String>,
    pub parked_at_ms: u64,
    pub wake_at_ms: Option<u64>,
    pub trigger: WakeTrigger,
}

impl CapsuleEntry {
    pub fn park(
        url: impl Into<String>,
        title: impl Into<String>,
        note: Option<String>,
        trigger: WakeTrigger,
    ) -> Self {
        let url_s = url.into();
        let now = now_ms();
        let domain = url_s
            .split_once("://")
            .map_or(url_s.as_str(), |(_, r)| r)
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .to_owned();
        let wake_at_ms = match trigger {
            WakeTrigger::Manual | WakeTrigger::NextSession => None,
            WakeTrigger::Tomorrow => Some(now + DAY_MS),
            WakeTrigger::Weekend => Some(now + 3 * DAY_MS),
        };
        Self {
            id: format!("cap-{now}"),
            url: url_s,
            title: title.into(),
            domain,
            note,
            parked_at_ms: now,
            wake_at_ms,
            trigger,
        }
    }

    pub fn is_due(&self, current_ms: u64, is_new_session: bool) -> bool {
        match self.trigger {
            WakeTrigger::Manual => false,
            WakeTrigger::NextSession => is_new_session,
            WakeTrigger::Tomorrow | WakeTrigger::Weekend => {
                self.wake_at_ms.is_some_and(|at| current_ms >= at)
            }
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

pub struct TimeCapsuleStore {
    path: PathBuf,
}

impl TimeCapsuleStore {
    pub fn for_profile(profile_dir: &Path) -> Self {
        Self {
            path: profile_dir.join(TIME_CAPSULE_FILENAME),
        }
    }

    pub fn list(&self) -> Vec<CapsuleEntry> {
        let Ok(meta) = std::fs::metadata(&self.path) else {
            return Vec::new();
        };
        if meta.len() > MAX_CAPSULE_BYTES {
            return Vec::new();
        }
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn park(&self, entry: CapsuleEntry) -> std::io::Result<Vec<CapsuleEntry>> {
        let mut all = self.list();
        all.retain(|e| e.url != entry.url);
        all.push(entry);
        self.write_all(&all)?;
        Ok(all)
    }

    pub fn pop_due(
        &self,
        current_ms: u64,
        is_new_session: bool,
    ) -> std::io::Result<Vec<CapsuleEntry>> {
        let all = self.list();
        let (due, remaining): (Vec<_>, Vec<_>) = all
            .into_iter()
            .partition(|e| e.is_due(current_ms, is_new_session));
        if !due.is_empty() {
            self.write_all(&remaining)?;
        }
        Ok(due)
    }

    pub fn remove_url(&self, url: &str) -> std::io::Result<Vec<CapsuleEntry>> {
        let mut all = self.list();
        all.retain(|e| e.url != url);
        self.write_all(&all)?;
        Ok(all)
    }

    fn write_all(&self, entries: &[CapsuleEntry]) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let encoded = serde_json::to_vec(entries)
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
    fn parks_and_pops_due_capsules() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("oriel-capsule-test-{nanos}"));
        let store = TimeCapsuleStore::for_profile(&dir);
        let entry = CapsuleEntry::park(
            "https://doc.rust-lang.org/book/",
            "The Rust Book",
            Some("Chapter 10".to_owned()),
            WakeTrigger::Tomorrow,
        );
        let wake_at = entry.wake_at_ms.unwrap();
        store.park(entry).unwrap();
        assert!(store.pop_due(wake_at - 1, false).unwrap().is_empty());
        let due = store.pop_due(wake_at + 1, false).unwrap();
        assert_eq!(due.len(), 1);
        assert!(store.list().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
