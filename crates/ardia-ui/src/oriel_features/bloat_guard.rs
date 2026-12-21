use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EfficiencyGrade {
    APlus,
    A,
    B,
    C,
    D,
    F,
}

impl EfficiencyGrade {
    pub const fn label(self) -> &'static str {
        match self {
            EfficiencyGrade::APlus => "A+",
            EfficiencyGrade::A => "A",
            EfficiencyGrade::B => "B",
            EfficiencyGrade::C => "C",
            EfficiencyGrade::D => "D",
            EfficiencyGrade::F => "F",
        }
    }

    pub const fn color_hex(self) -> u32 {
        match self {
            EfficiencyGrade::APlus | EfficiencyGrade::A => 0x34d399,
            EfficiencyGrade::B => 0x60a5fa,
            EfficiencyGrade::C => 0xfbbf24,
            EfficiencyGrade::D => 0xf97316,
            EfficiencyGrade::F => 0xef4444,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BloatBudget {
    pub max_third_party_scripts: u32,
    pub max_transfer_kb: u32,
    pub defer_autoplay_media: bool,
}

impl BloatBudget {
    pub const STRICT: Self = Self {
        max_third_party_scripts: 8,
        max_transfer_kb: 1500,
        defer_autoplay_media: true,
    };
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageBloatSnapshot {
    pub trackers_blocked_by_ubo: u32,
    pub third_party_scripts: u32,
    pub transfer_kb: u32,
    pub autoplay_deferred: u32,
}

impl PageBloatSnapshot {
    pub fn grade(&self) -> EfficiencyGrade {
        let mut penalty = 0u32;
        if self.third_party_scripts > 25 {
            penalty += 3;
        } else if self.third_party_scripts > 12 {
            penalty += 2;
        } else if self.third_party_scripts > 5 {
            penalty += 1;
        }
        if self.transfer_kb > 6000 {
            penalty += 3;
        } else if self.transfer_kb > 3000 {
            penalty += 2;
        } else if self.transfer_kb > 1200 {
            penalty += 1;
        }
        match penalty {
            0 => EfficiencyGrade::APlus,
            1 => EfficiencyGrade::A,
            2 => EfficiencyGrade::B,
            3 => EfficiencyGrade::C,
            4 => EfficiencyGrade::D,
            _ => EfficiencyGrade::F,
        }
    }

    pub fn exceeds_budget(&self, budget: BloatBudget) -> bool {
        (budget.max_third_party_scripts > 0
            && self.third_party_scripts > budget.max_third_party_scripts)
            || (budget.max_transfer_kb > 0 && self.transfer_kb > budget.max_transfer_kb)
    }
}

pub fn render_efficiency_badge(snapshot: PageBloatSnapshot, dark: bool) -> AnyElement {
    let grade = snapshot.grade();
    let fg = rgb(grade.color_hex());
    let bg = if dark {
        rgba(0xffffff0d)
    } else {
        rgba(0x00000008)
    };
    let muted = if dark {
        rgba(0xf5f6f899)
    } else {
        rgba(0x0e111699)
    };

    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(999.0))
        .bg(bg)
        .child(
            div()
                .text_size(px(11.0))
                .text_color(fg)
                .child(grade.label()),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(muted)
                .child(format!("uBO −{}", snapshot.trackers_blocked_by_ubo)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grades_lean_and_bloated_pages() {
        let lean = PageBloatSnapshot {
            trackers_blocked_by_ubo: 14,
            third_party_scripts: 2,
            transfer_kb: 420,
            autoplay_deferred: 0,
        };
        assert_eq!(lean.grade(), EfficiencyGrade::APlus);
        assert!(!lean.exceeds_budget(BloatBudget::STRICT));

        let heavy = PageBloatSnapshot {
            trackers_blocked_by_ubo: 38,
            third_party_scripts: 32,
            transfer_kb: 7400,
            autoplay_deferred: 1,
        };
        assert_eq!(heavy.grade(), EfficiencyGrade::F);
        assert!(heavy.exceeds_budget(BloatBudget::STRICT));
    }
}
