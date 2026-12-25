use std::sync::Arc;

use ardia_state::commands::Command;
use ardia_state::{Action, ProfileId, ProfilePatch, TabId};
use ardia_theme::oriel_presets::{ORIEL_SURFACE, OrielPreset};
use chrono::{Datelike, Local, Timelike, Weekday};
use gpui::{
    AnyElement, FontWeight, IntoElement, MouseButton, ParentElement, SharedString, Styled, div,
    img, linear_color_stop, linear_gradient, prelude::*, rgb, rgba,
};

use crate::msg::Msg;
use crate::oriel_ui::oriel_logo_image;
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

pub struct QuickSite {
    pub id: &'static str,
    pub label: &'static str,
    pub glyph: &'static str,
    pub url: &'static str,
    pub accent: u32,
}

pub const QUICK_SITES: [QuickSite; 6] = [
    QuickSite {
        id: "oriel-site-github",
        label: "GitHub",
        glyph: "G",
        url: "https://github.com",
        accent: 0x3B4252,
    },
    QuickSite {
        id: "oriel-site-youtube",
        label: "YouTube",
        glyph: "▶",
        url: "https://youtube.com",
        accent: 0xE53935,
    },
    QuickSite {
        id: "oriel-site-google",
        label: "Google",
        glyph: "G",
        url: "https://google.com",
        accent: 0x4285F4,
    },
    QuickSite {
        id: "oriel-site-wikipedia",
        label: "Wikipedia",
        glyph: "W",
        url: "https://wikipedia.org",
        accent: 0x64748B,
    },
    QuickSite {
        id: "oriel-site-reddit",
        label: "Reddit",
        glyph: "R",
        url: "https://reddit.com",
        accent: 0xF97316,
    },
    QuickSite {
        id: "oriel-site-gmail",
        label: "Gmail",
        glyph: "M",
        url: "https://mail.google.com",
        accent: 0xEA4335,
    },
];

pub fn greeting_for_hour(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

pub fn clock_and_date_label() -> (String, String) {
    let now = Local::now();
    let weekday = match now.weekday() {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    };
    let month = match now.month() {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    };
    (
        format!("{:02}:{:02}", now.hour(), now.minute()),
        format!("{weekday}, {month} {:02}", now.day()),
    )
}

fn sleeping_count(c: &Chrome) -> (usize, u64) {
    let mut sleeping = 0usize;
    for tab in c.state.tabs.values() {
        if tab.page.is_asleep() || tab.live.discarded {
            sleeping += 1;
        }
    }
    let saved_mb = (sleeping as u64) * crate::oriel_features::perf_pill::DEFAULT_SLEEPING_TAB_MB;
    (sleeping, saved_mb)
}

pub fn home_backdrop(dark: bool) -> AnyElement {
    let (top_tint, mid_tint, base_tint) = if dark {
        (rgba(0x4f8cff18), rgba(0x9b8cff0d), rgba(0x0b101930))
    } else {
        (rgba(0x4f8cff14), rgba(0x9b8cff0a), rgba(0xf4f7fc40))
    };
    div()
        .id("oriel-ntp-backdrop")
        .absolute()
        .inset_0()
        .bg(linear_gradient(
            180.0,
            linear_color_stop(top_tint, 0.0),
            linear_color_stop(base_tint, 0.68),
        ))
        .child(
            div()
                .absolute()
                .top(px(-140.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(360.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .w(px(640.0))
                        .h(px(320.0))
                        .rounded(px(999.0))
                        .bg(mid_tint),
                ),
        )
        .into_any_element()
}

pub fn home_header(c: &Chrome, bar: Rect) -> AnyElement {
    let dark = c.look.dark;
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f8a6)
    } else {
        rgba(0x0e111699)
    };
    let pill_bg = if dark {
        rgba(0xffffff0f)
    } else {
        rgba(0x0e11160a)
    };
    let pill_border = if dark {
        rgba(0xf5f6f81c)
    } else {
        rgba(0x0e111618)
    };
    let (clock, date) = clock_and_date_label();
    let greeting = greeting_for_hour(Local::now().hour());
    let profile = c.state.profile(c.window.profile_id.as_str());
    let space_name = profile
        .map(|p| p.name.clone())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "Personal".to_owned());
    let space_hsla = hsla(c.look.theme.hue());
    let (asleep, saved_mb) = sleeping_count(c);
    let header_h = 152.0;
    let top = (bar.y - header_h - 22.0).max(18.0);

    let mut pills = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_wrap()
        .gap(px(ORIEL_SURFACE.space_sm))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .px(px(10.0))
                .py(px(3.0))
                .rounded(px(999.0))
                .bg(pill_bg)
                .border_1()
                .border_color(pill_border)
                .child(div().size(px(6.0)).rounded(px(999.0)).bg(space_hsla))
                .child(div().text_size(px(11.0)).text_color(fg).child(space_name)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .px(px(10.0))
                .py(px(3.0))
                .rounded(px(999.0))
                .bg(pill_bg)
                .border_1()
                .border_color(pill_border)
                .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x22c55e)))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child("uBlock Origin Active"),
                ),
        );

    if asleep > 0 {
        pills = pills.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .px(px(10.0))
                .py(px(3.0))
                .rounded(px(999.0))
                .bg(pill_bg)
                .border_1()
                .border_color(pill_border)
                .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x4f8cff)))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child(format!("{asleep} asleep · {saved_mb} MB saved")),
                ),
        );
    }

    div()
        .id("oriel-ntp-header")
        .absolute()
        .left(px(bar.x))
        .top(px(top))
        .w(px(bar.w))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .child(
                    div()
                        .size(px(48.0))
                        .rounded(px(14.0))
                        .bg(if dark {
                            rgba(0x4f8cff20)
                        } else {
                            rgba(0x4f8cff14)
                        })
                        .border_1()
                        .border_color(pill_border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(img(oriel_logo_image()).size(px(32.0))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_size(px(34.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(clock),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(muted)
                                .child(format!("{greeting} · {date}")),
                        ),
                ),
        )
        .child(pills)
        .into_any_element()
}

pub fn home_dock(c: &Chrome, tab_id: &TabId, bar: Rect, page_h: f32) -> Option<AnyElement> {
    let top = bar.y + bar.h + 26.0;
    if page_h - top < 120.0 {
        return None;
    }
    let dark = c.look.dark;
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f89e)
    } else {
        rgba(0x0e111699)
    };
    let card_bg = if dark {
        rgba(0xffffff0c)
    } else {
        rgba(0xffffffcc)
    };
    let card_hover = if dark {
        rgba(0xffffff18)
    } else {
        rgba(0xffffffff)
    };
    let border = if dark {
        rgba(0xf5f6f818)
    } else {
        rgba(0x0e111616)
    };
    let hover_border = rgba(0x4f8cff88);

    let tiles = QUICK_SITES.iter().map(|site| {
        let emit = c.emit.clone();
        let tab = tab_id.clone();
        let url = site.url.to_owned();
        div()
            .id(site.id)
            .flex_1()
            .min_w(px(78.0))
            .py(px(12.0))
            .px(px(8.0))
            .rounded(px(14.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(hover_border))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(
                    Msg::Store(Action::Navigate {
                        tab: tab.clone(),
                        input: url.clone(),
                    }),
                    window,
                    cx,
                );
            })
            .child(
                div()
                    .size(px(36.0))
                    .rounded(px(10.0))
                    .bg(rgb(site.accent))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(15.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(0xffffff))
                    .child(site.glyph),
            )
            .child(div().text_size(px(11.5)).text_color(fg).child(site.label))
    });

    let action_chip = |id: &'static str, label: &'static str, cmd: &'static str| {
        let emit = c.emit.clone();
        div()
            .id(id)
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(hover_border))
            .text_size(px(11.5))
            .text_color(muted)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(Msg::command(cmd), window, cx);
            })
            .child(label)
    };

    let actions = div()
        .flex()
        .items_center()
        .justify_center()
        .flex_wrap()
        .gap(px(8.0))
        .child(action_chip(
            "oriel-ntp-focus",
            "Focus Mode (Alt+Shift+F)",
            Command::ToggleSidebar.id(),
        ))
        .child(action_chip(
            "oriel-ntp-incognito",
            "Incognito Window",
            Command::NewIncognitoWindow.id(),
        ))
        .child(action_chip(
            "oriel-ntp-settings",
            "Settings",
            Command::OpenSettings.id(),
        ));

    let profile_id: ProfileId = c.window.profile_id.clone();
    let presets = OrielPreset::ALL.into_iter().map(|preset| {
        let emit = c.emit.clone();
        let pid = profile_id.clone();
        let accent = preset.accent();
        let swatch = rgb(((accent.r * 255.0) as u32) << 16
            | ((accent.g * 255.0) as u32) << 8
            | (accent.b * 255.0) as u32);
        div()
            .id(SharedString::from(format!(
                "oriel-ntp-preset:{}",
                preset.id()
            )))
            .flex()
            .items_center()
            .gap(px(6.0))
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(999.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(hover_border))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(
                    Msg::Store(Action::UpdateProfile {
                        profile: pid.clone(),
                        patch: ProfilePatch {
                            theme: Some(Some(Arc::new(preset.theme()))),
                            ..ProfilePatch::default()
                        },
                    }),
                    window,
                    cx,
                );
            })
            .child(div().size(px(10.0)).rounded(px(999.0)).bg(swatch))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(fg)
                    .child(preset.label()),
            )
    });

    Some(
        div()
            .id("oriel-ntp-dock")
            .absolute()
            .left(px(bar.x))
            .top(px(top))
            .w(px(bar.w))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(18.0))
            .child(div().w_full().flex().gap(px(10.0)).children(tiles))
            .child(actions)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(muted)
                            .child("INSTANT THEME"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_wrap()
                            .gap(px(6.0))
                            .children(presets),
                    ),
            )
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_matches_time_of_day() {
        assert_eq!(greeting_for_hour(8), "Good morning");
        assert_eq!(greeting_for_hour(14), "Good afternoon");
        assert_eq!(greeting_for_hour(21), "Good evening");
    }

    #[test]
    fn quick_sites_all_use_https() {
        assert_eq!(QUICK_SITES.len(), 6);
        for site in &QUICK_SITES {
            assert!(site.url.starts_with("https://"), "{}", site.label);
        }
    }
}
