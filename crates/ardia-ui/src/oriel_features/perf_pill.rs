use ardia_theme::oriel_presets::ORIEL_SURFACE;
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

pub const DEFAULT_SLEEPING_TAB_MB: u64 = 96;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerfHudSnapshot {
    pub sleeping_tabs: usize,
    pub active_tabs: usize,
    pub frozen_profiles: usize,
    pub saved_ram_mb: u64,
}

impl PerfHudSnapshot {
    pub fn from_counts(sleeping_tabs: usize, active_tabs: usize, frozen_profiles: usize) -> Self {
        Self {
            sleeping_tabs,
            active_tabs,
            frozen_profiles,
            saved_ram_mb: (sleeping_tabs as u64) * DEFAULT_SLEEPING_TAB_MB
                + (frozen_profiles as u64) * 180,
        }
    }

    pub fn saved_label(&self) -> String {
        if self.saved_ram_mb >= 1024 {
            let gb = self.saved_ram_mb as f64 / 1024.0;
            format!("{gb:.1} GB saved")
        } else {
            format!("{} MB saved", self.saved_ram_mb)
        }
    }
}

pub fn render_perf_pill(snapshot: PerfHudSnapshot, expanded: bool, dark: bool) -> AnyElement {
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f899)
    } else {
        rgba(0x0e111699)
    };
    let bg = if dark {
        rgba(0xffffff0d)
    } else {
        rgba(0x00000008)
    };
    let border = if dark {
        rgba(0xf5f6f81c)
    } else {
        rgba(0x0e111618)
    };
    let accent = rgb(0x4f8cff);

    let pill = div()
        .flex()
        .items_center()
        .gap(px(ORIEL_SURFACE.space_sm))
        .px(px(ORIEL_SURFACE.space_md))
        .py(px(ORIEL_SURFACE.space_xs))
        .rounded(px(999.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(div().w(px(6.0)).h(px(6.0)).rounded(px(999.0)).bg(accent))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(fg)
                .child(format!("{} asleep", snapshot.sleeping_tabs)),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(muted)
                .child(snapshot.saved_label()),
        );

    if !expanded {
        return pill.into_any_element();
    }

    div()
        .flex()
        .flex_col()
        .gap(px(ORIEL_SURFACE.space_sm))
        .p(px(ORIEL_SURFACE.space_md))
        .rounded(px(12.0))
        .bg(if dark { rgb(0x11151c) } else { rgb(0xf7f8fa) })
        .border_1()
        .border_color(border)
        .child(pill)
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(px(11.0))
                .text_color(muted)
                .child("Active tabs")
                .child(div().text_color(fg).child(snapshot.active_tabs.to_string())),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(px(11.0))
                .text_color(muted)
                .child("Sleeping tabs")
                .child(
                    div()
                        .text_color(fg)
                        .child(snapshot.sleeping_tabs.to_string()),
                ),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(px(11.0))
                .text_color(muted)
                .child("Frozen profiles")
                .child(
                    div()
                        .text_color(fg)
                        .child(snapshot.frozen_profiles.to_string()),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_megabytes_and_gigabytes() {
        let low = PerfHudSnapshot::from_counts(4, 2, 0);
        assert_eq!(low.saved_label(), "384 MB saved");
        let high = PerfHudSnapshot::from_counts(12, 3, 1);
        assert_eq!(high.saved_label(), "1.3 GB saved");
    }
}
