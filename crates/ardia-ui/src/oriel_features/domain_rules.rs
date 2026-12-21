use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const DOMAIN_RULES_FILENAME: &str = "oriel-domain-rules.json";
const MAX_RULES_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainRule {
    pub domain: String,
    pub force_focus_mode: bool,
    pub force_clean_links: bool,
    pub block_autoplay: bool,
    pub split_pair_url: Option<String>,
    pub preferred_space: Option<String>,
}

pub struct DomainRuleSet {
    path: PathBuf,
    rules: Vec<DomainRule>,
}

impl DomainRuleSet {
    pub fn load_for_profile(profile_dir: &Path) -> Self {
        let path = profile_dir.join(DOMAIN_RULES_FILENAME);
        let mut rules: Vec<DomainRule> = std::fs::metadata(&path)
            .ok()
            .filter(|m| m.len() <= MAX_RULES_BYTES)
            .and_then(|_| std::fs::read_to_string(&path).ok())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        rules.sort_by(|a, b| a.domain.cmp(&b.domain));
        Self { path, rules }
    }

    pub fn lookup(&self, host: &str) -> Option<&DomainRule> {
        let normalized = host.trim().to_ascii_lowercase();
        let mut slice = normalized.as_str();
        loop {
            if let Ok(idx) = self
                .rules
                .binary_search_by(|r| r.domain.as_str().cmp(slice))
            {
                return Some(&self.rules[idx]);
            }
            let (_, next) = slice.split_once('.')?;
            slice = next;
        }
    }

    pub fn upsert(&mut self, mut rule: DomainRule) -> std::io::Result<()> {
        rule.domain = rule.domain.trim().to_ascii_lowercase();
        if let Ok(idx) = self.rules.binary_search_by(|r| r.domain.cmp(&rule.domain)) {
            self.rules[idx] = rule;
        } else {
            self.rules.push(rule);
            self.rules.sort_by(|a, b| a.domain.cmp(&b.domain));
        }
        self.save()
    }

    pub fn remove(&mut self, domain: &str) -> std::io::Result<bool> {
        let key = domain.trim().to_ascii_lowercase();
        let before = self.rules.len();
        self.rules.retain(|r| r.domain != key);
        let changed = self.rules.len() != before;
        if changed {
            self.save()?;
        }
        Ok(changed)
    }

    pub fn rules(&self) -> &[DomainRule] {
        &self.rules
    }

    fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let encoded = serde_json::to_vec(&self.rules)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, encoded)?;
        std::fs::rename(tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn matches_exact_and_parent_domains_via_binary_search() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("oriel-rules-test-{nanos}"));
        let mut set = DomainRuleSet::load_for_profile(&dir);
        set.upsert(DomainRule {
            domain: "github.com".to_owned(),
            force_focus_mode: false,
            force_clean_links: true,
            block_autoplay: true,
            split_pair_url: Some("https://docs.rs".to_owned()),
            preferred_space: Some("Coding".to_owned()),
        })
        .unwrap();
        let matched = set.lookup("api.github.com").unwrap();
        assert!(matched.force_clean_links);
        assert_eq!(matched.preferred_space.as_deref(), Some("Coding"));
        assert!(set.lookup("example.org").is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
