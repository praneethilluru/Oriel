use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const SYNC_CONFIG_FILENAME: &str = "oriel-sync-folder.json";
const MAX_PATH_BYTES: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncProviderKind {
    ICloudDrive,
    OneDrive,
    GoogleDrive,
    Dropbox,
    Syncthing,
    Nextcloud,
    CustomLocal,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomSyncFolder {
    pub path: PathBuf,
    pub provider: SyncProviderKind,
    pub encrypted: bool,
}

impl CustomSyncFolder {
    pub fn validated(path: PathBuf, provider: SyncProviderKind) -> Result<Self, String> {
        validate_sync_folder_path(&path)?;
        Ok(Self {
            path,
            provider,
            encrypted: true,
        })
    }

    pub fn load_for_profile(profile_dir: &Path) -> Option<Self> {
        let cfg_path = profile_dir.join(SYNC_CONFIG_FILENAME);
        let raw = std::fs::read_to_string(cfg_path).ok()?;
        let parsed: Self = serde_json::from_str(&raw).ok()?;
        validate_sync_folder_path(&parsed.path).ok()?;
        Some(parsed)
    }

    pub fn save_for_profile(&self, profile_dir: &Path) -> std::io::Result<()> {
        validate_sync_folder_path(&self.path)
            .map_err(|msg| std::io::Error::new(std::io::ErrorKind::InvalidInput, msg))?;
        std::fs::create_dir_all(profile_dir)?;
        std::fs::create_dir_all(&self.path)?;
        let cfg_path = profile_dir.join(SYNC_CONFIG_FILENAME);
        let tmp = cfg_path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(tmp, cfg_path)
    }
}

pub fn validate_sync_folder_path(path: &Path) -> Result<(), String> {
    let text = path.to_string_lossy();
    if text.is_empty() || text.len() > MAX_PATH_BYTES {
        return Err("sync folder path must be between 1 and 4096 bytes".to_owned());
    }
    if text.bytes().any(|b| b < 0x20) {
        return Err("sync folder path contains control characters".to_owned());
    }
    if !path.is_absolute() {
        return Err("sync folder path must be absolute".to_owned());
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("sync folder path must not contain parent traversal".to_owned());
    }
    Ok(())
}

pub fn default_platform_providers() -> &'static [SyncProviderKind] {
    if cfg!(target_os = "macos") {
        &[
            SyncProviderKind::ICloudDrive,
            SyncProviderKind::GoogleDrive,
            SyncProviderKind::Dropbox,
            SyncProviderKind::Syncthing,
            SyncProviderKind::Nextcloud,
            SyncProviderKind::CustomLocal,
        ]
    } else {
        &[
            SyncProviderKind::OneDrive,
            SyncProviderKind::GoogleDrive,
            SyncProviderKind::Dropbox,
            SyncProviderKind::Syncthing,
            SyncProviderKind::Nextcloud,
            SyncProviderKind::CustomLocal,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn validates_and_persists_custom_sync_folder() {
        assert!(validate_sync_folder_path(Path::new("relative/sync")).is_err());
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("oriel-sync-test-{nanos}"));
        let target = base.join("Syncthing");
        let cfg = CustomSyncFolder::validated(target.clone(), SyncProviderKind::Syncthing).unwrap();
        assert!(cfg.encrypted);
        cfg.save_for_profile(&base).unwrap();
        let loaded = CustomSyncFolder::load_for_profile(&base).unwrap();
        assert_eq!(loaded.path, target);
        assert_eq!(loaded.provider, SyncProviderKind::Syncthing);
        let _ = std::fs::remove_dir_all(base);
    }
}
