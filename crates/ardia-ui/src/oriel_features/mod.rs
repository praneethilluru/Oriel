pub mod bloat_guard;
pub mod command_utils;
pub mod domain_rules;
pub mod focus_mode;
pub mod link_xray;
pub mod perf_pill;
pub mod scratchpad;
pub mod smart_paste;
pub mod snapshots;
pub mod time_capsule;

pub use bloat_guard::{BloatBudget, EfficiencyGrade, PageBloatSnapshot, render_efficiency_badge};
pub use command_utils::{
    CommandFilter, OklabPreview, PowerResult, parse_filter, run_power_utility,
};
pub use domain_rules::{DomainRule, DomainRuleSet};
pub use focus_mode::{FOCUS_SHORTCUT_LABEL, FocusShieldState};
pub use link_xray::{LinkXRayReport, inspect_link};
pub use perf_pill::{PerfHudSnapshot, render_perf_pill};
pub use scratchpad::{ScratchpadState, render_scratchpad_drawer};
pub use smart_paste::{MagicPasteKind, classify_paste};
pub use snapshots::{SnapshotStore, SpaceSnapshot, SplitPaneLayout};
pub use time_capsule::{CapsuleEntry, TimeCapsuleStore, WakeTrigger};

pub fn omnibox_power_suggestion(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(result) = run_power_utility(trimmed) {
        return match result {
            PowerResult::Text { label, value } => Some((format!("{label}: {trimmed}"), value)),
            PowerResult::Color(c) => Some((
                format!("OKLab ({:.3}, {:.3}, {:.3})", c.l, c.a, c.ok_b),
                format!("#{:02X}{:02X}{:02X}", c.hex[0], c.hex[1], c.hex[2]),
            )),
            PowerResult::Filter { .. } => None,
        };
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let report = inspect_link(trimmed);
        if !report.trackers_removed.is_empty() || report.unwrapped_redirect {
            return Some((report.summary(), report.clean_url));
        }
    }
    None
}
