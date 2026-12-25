use std::sync::Arc;
use std::time::Instant;

use ardia_state::commands::Command;
use ardia_state::{Action, ProfileId, ProfilePatch, TabId};
use ardia_theme::motion::Spring;
use ardia_theme::oriel_presets::{ORIEL_SURFACE, OrielPreset};
use chrono::{Datelike, Local, Timelike, Weekday};
use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, IntoElement, MouseButton, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, img, linear_color_stop, linear_gradient,
    prelude::*, rgb, rgba,
};

use crate::msg::{Emit, Msg};
use crate::oriel_ui::oriel_logo_image;
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::sidebar::motion_clock;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

pub const ENTRANCE_LENGTH: f64 = 0.72;
pub const FOCUS_SECONDS: u64 = 25 * 60;

pub struct QuickSite {
    pub id: &'static str,
    pub label: &'static str,
    pub glyph: &'static str,
    pub url: &'static str,
    pub accent: u32,
}

pub const QUICK_SITES: [QuickSite; 8] = [
    QuickSite {
        id: "oriel-site-github",
        label: "GitHub",
        glyph: "G",
        url: "https://github.com",
        accent: 0x334155,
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
        accent: 0x3B82F6,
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
    QuickSite {
        id: "oriel-site-stackoverflow",
        label: "Stack Overflow",
        glyph: "S",
        url: "https://stackoverflow.com",
        accent: 0xD97706,
    },
    QuickSite {
        id: "oriel-site-hn",
        label: "Hacker News",
        glyph: "Y",
        url: "https://news.ycombinator.com",
        accent: 0xEA580C,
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

pub fn focus_remaining_label(started_at: Option<Instant>, now: Instant) -> String {
    let remaining = match started_at {
        Some(start) => FOCUS_SECONDS.saturating_sub(now.saturating_duration_since(start).as_secs()),
        None => FOCUS_SECONDS,
    };
    format!("{:02}:{:02}", remaining / 60, remaining % 60)
}

pub fn spring_progress(elapsed: f64, delay: f64) -> f32 {
    if elapsed <= delay {
        0.0
    } else if elapsed >= ENTRANCE_LENGTH {
        1.0
    } else {
        (Spring::SMOOTH.value(elapsed - delay, 0.0) as f32).clamp(0.0, 1.0)
    }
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

struct HomeState {
    opened_at: Instant,
    focus_started: Option<Instant>,
    notes_open: bool,
    checks: [bool; 3],
}

impl HomeState {
    fn new() -> Self {
        Self {
            opened_at: motion_clock::now(),
            focus_started: None,
            notes_open: false,
            checks: [false; 3],
        }
    }
}

pub fn home_backdrop(dark: bool) -> AnyElement {
    let (top_tint, base_tint, orb_left, orb_right) = if dark {
        (
            rgba(0x4f8cff20),
            rgba(0x0b101936),
            rgba(0x4f8cff14),
            rgba(0x9b8cff14),
        )
    } else {
        (
            rgba(0x4f8cff18),
            rgba(0xf4f7fc44),
            rgba(0x22d3ee14),
            rgba(0x9b8cff12),
        )
    };
    div()
        .id("oriel-ntp-backdrop")
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(linear_gradient(
            180.0,
            linear_color_stop(top_tint, 0.0),
            linear_color_stop(base_tint, 0.72),
        ))
        .child(
            div()
                .absolute()
                .top(px(-150.0))
                .left(px(-90.0))
                .w(px(520.0))
                .h(px(340.0))
                .rounded(px(999.0))
                .bg(orb_left),
        )
        .child(
            div()
                .absolute()
                .top(px(-120.0))
                .right(px(-80.0))
                .w(px(480.0))
                .h(px(320.0))
                .rounded(px(999.0))
                .bg(orb_right),
        )
        .into_any_element()
}

#[derive(IntoElement)]
struct HomeHeader {
    tab_id: TabId,
    bar: Rect,
    dark: bool,
    space_name: String,
    space_hsla: Hsla,
    asleep: usize,
    saved_mb: u64,
    fresh: bool,
}

impl RenderOnce for HomeHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = ElementId::Name(SharedString::from(format!(
            "oriel-home-state:{}",
            self.tab_id.as_str()
        )));
        let state = window.use_keyed_state(key, cx, |_, _| HomeState::new());
        let elapsed = if cx.reduce_motion() || !self.fresh {
            ENTRANCE_LENGTH
        } else {
            motion_clock::since(state.read(cx).opened_at).as_secs_f64()
        };
        if elapsed < ENTRANCE_LENGTH {
            window.request_animation_frame();
        }
        let p = spring_progress(elapsed, 0.0);
        let lift = (1.0 - p) * 14.0;
        let focus_started = state.read(cx).focus_started;
        let focus_label = focus_remaining_label(focus_started, motion_clock::now());

        let dark = self.dark;
        let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
        let muted = if dark {
            rgba(0xf5f6f8a8)
        } else {
            rgba(0x0e111699)
        };
        let pill_bg = if dark {
            rgba(0xffffff10)
        } else {
            rgba(0xffffffb8)
        };
        let pill_border = if dark {
            rgba(0xf5f6f81f)
        } else {
            rgba(0x0e111618)
        };
        let (clock, date) = clock_and_date_label();
        let greeting = greeting_for_hour(Local::now().hour());
        let header_h = 148.0;
        let top = (self.bar.y - header_h - 18.0 + lift).max(16.0);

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
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(self.space_hsla))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(fg)
                            .child(self.space_name),
                    ),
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
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x9b8cff)))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(muted)
                            .child("0 Google Pings"),
                    ),
            );

        if self.asleep > 0 {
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
                    .child(div().text_size(px(11.0)).text_color(muted).child(format!(
                        "{} asleep · {} MB saved",
                        self.asleep, self.saved_mb
                    ))),
            );
        }

        if focus_started.is_some() {
            pills = pills.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(rgba(0x4f8cff24))
                    .border_1()
                    .border_color(rgba(0x4f8cff80))
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x4f8cff)))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(fg)
                            .child(format!("Focus {focus_label}")),
                    ),
            );
        }

        div()
            .id("oriel-ntp-header")
            .absolute()
            .left(px(self.bar.x))
            .top(px(top))
            .w(px(self.bar.w))
            .opacity(p)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        div()
                            .size(px(52.0))
                            .rounded(px(15.0))
                            .bg(if dark {
                                rgba(0x4f8cff22)
                            } else {
                                rgba(0x4f8cff14)
                            })
                            .border_1()
                            .border_color(rgba(0x4f8cff44))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(img(oriel_logo_image()).size(px(34.0))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.0))
                            .child(
                                div()
                                    .text_size(px(38.0))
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
    }
}

#[derive(IntoElement)]
struct HomeDock {
    tab_id: TabId,
    profile_id: ProfileId,
    emit: Emit,
    bar: Rect,
    page_h: f32,
    dark: bool,
    fresh: bool,
}

impl RenderOnce for HomeDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = ElementId::Name(SharedString::from(format!(
            "oriel-home-state:{}",
            self.tab_id.as_str()
        )));
        let state = window.use_keyed_state(key, cx, |_, _| HomeState::new());
        let elapsed = if cx.reduce_motion() || !self.fresh {
            ENTRANCE_LENGTH
        } else {
            motion_clock::since(state.read(cx).opened_at).as_secs_f64()
        };
        if elapsed < ENTRANCE_LENGTH {
            window.request_animation_frame();
        }
        let dock_p = spring_progress(elapsed, 0.06);
        let tools_p = spring_progress(elapsed, 0.12);
        let focus_started = state.read(cx).focus_started;
        let notes_open = state.read(cx).notes_open;
        let checks = state.read(cx).checks;
        let focus_label = focus_remaining_label(focus_started, motion_clock::now());

        let top = self.bar.y + self.bar.h + 22.0 + (1.0 - dock_p) * 16.0;
        let compact = self.page_h - (self.bar.y + self.bar.h) < 250.0;
        let dark = self.dark;
        let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
        let muted = if dark {
            rgba(0xf5f6f89e)
        } else {
            rgba(0x0e111699)
        };
        let card_bg = if dark {
            rgba(0xffffff0c)
        } else {
            rgba(0xffffffd4)
        };
        let card_hover = if dark {
            rgba(0xffffff1a)
        } else {
            rgba(0xffffffff)
        };
        let border = if dark {
            rgba(0xf5f6f81a)
        } else {
            rgba(0x0e111616)
        };
        let hover_border = rgba(0x4f8cff99);

        let tile_count = if compact { 6 } else { 8 };
        let tile_basis = (self.bar.w - 30.0) / 4.0;
        let tiles = QUICK_SITES.iter().take(tile_count).map(|site| {
            let emit = self.emit.clone();
            let tab = self.tab_id.clone();
            let url = site.url.to_owned();
            div()
                .id(site.id)
                .w(px(if compact {
                    (self.bar.w - 50.0) / 6.0
                } else {
                    tile_basis
                }))
                .py(px(11.0))
                .px(px(10.0))
                .rounded(px(14.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .cursor_pointer()
                .hover(move |s| s.bg(card_hover).border_color(hover_border))
                .flex()
                .items_center()
                .gap(px(10.0))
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
                        .size(px(32.0))
                        .rounded(px(9.0))
                        .bg(rgb(site.accent))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff))
                        .child(site.glyph),
                )
                .when(!compact, |this| {
                    this.child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(fg)
                            .child(site.label),
                    )
                })
        });

        let focus_state = state.clone();
        let focus_pill = div()
            .id("oriel-ntp-timer")
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(if focus_started.is_some() {
                rgba(0x4f8cff24)
            } else {
                card_bg
            })
            .border_1()
            .border_color(if focus_started.is_some() {
                hover_border
            } else {
                border
            })
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(hover_border))
            .flex()
            .items_center()
            .gap(px(6.0))
            .text_size(px(11.5))
            .text_color(if focus_started.is_some() { fg } else { muted })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                focus_state.update(cx, |s, cx| {
                    s.focus_started = if s.focus_started.is_some() {
                        None
                    } else {
                        Some(motion_clock::now())
                    };
                    cx.notify();
                });
            })
            .child(
                div()
                    .size(px(6.0))
                    .rounded(px(999.0))
                    .bg(if focus_started.is_some() {
                        rgb(0x4f8cff)
                    } else {
                        rgb(0x64748b)
                    }),
            )
            .child(if focus_started.is_some() {
                format!("Stop Focus ({focus_label})")
            } else {
                "Start 25m Focus".to_owned()
            });

        let notes_state = state.clone();
        let notes_pill = div()
            .id("oriel-ntp-notes-toggle")
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(if notes_open {
                rgba(0x9b8cff24)
            } else {
                card_bg
            })
            .border_1()
            .border_color(if notes_open { rgba(0x9b8cff99) } else { border })
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(hover_border))
            .text_size(px(11.5))
            .text_color(if notes_open { fg } else { muted })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                notes_state.update(cx, |s, cx| {
                    s.notes_open = !s.notes_open;
                    cx.notify();
                });
            })
            .child(if notes_open {
                "Hide Quick Intent"
            } else {
                "Quick Intent"
            });

        let cmd_chip = |id: &'static str, label: &'static str, cmd: &'static str| {
            let emit = self.emit.clone();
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
            .gap(px(7.0))
            .child(focus_pill)
            .child(notes_pill)
            .child(cmd_chip(
                "oriel-ntp-focus",
                "Focus Mode",
                Command::ToggleSidebar.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-incognito",
                "Incognito",
                Command::NewIncognitoWindow.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-history",
                "History",
                Command::ShowHistory.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-bookmarks",
                "Bookmarks",
                Command::ManageBookmarks.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-import",
                "Import",
                Command::ImportBrowserData.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-setup",
                "Setup Guide",
                Command::ShowOnboarding.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-settings",
                "Settings",
                Command::OpenSettings.id(),
            ));

        let intent_items = [
            "Deep work session without distractions",
            "Review open research tabs & sleep unused ones",
            "Keep uBlock Origin shields active across spaces",
        ];
        let intent_card = notes_open.then(|| {
            let rows = intent_items.iter().enumerate().map(|(idx, text)| {
                let st = state.clone();
                let done = checks[idx];
                div()
                    .id(SharedString::from(format!("oriel-intent-row:{idx}")))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(card_hover))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        st.update(cx, |s, cx| {
                            s.checks[idx] = !s.checks[idx];
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .size(px(14.0))
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(if done { rgb(0x4f8cff) } else { border })
                            .bg(if done {
                                rgb(0x4f8cff)
                            } else {
                                rgba(0x00000000)
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(10.0))
                            .text_color(rgb(0xffffff))
                            .child(if done { "✓" } else { "" }),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(if done { muted } else { fg })
                            .child(*text),
                    )
            });
            div()
                .id("oriel-intent-card")
                .w_full()
                .p(px(10.0))
                .rounded(px(14.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(2.0))
                .children(rows)
        });

        let presets = OrielPreset::ALL.into_iter().map(|preset| {
            let emit = self.emit.clone();
            let pid = self.profile_id.clone();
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

        div()
            .id("oriel-ntp-dock")
            .absolute()
            .left(px(self.bar.x))
            .top(px(top))
            .w(px(self.bar.w))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.0))
            .child(
                div()
                    .opacity(dock_p)
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(10.0))
                    .children(tiles),
            )
            .child(
                div()
                    .opacity(tools_p)
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(actions)
                    .when_some(intent_card, |this, card| this.child(card))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(muted)
                                    .child("INSTANT THEME · TRY @tabs · @history · @commands"),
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
                    ),
            )
    }
}

pub fn home_header(c: &Chrome, tab_id: &TabId, bar: Rect, fresh: bool) -> AnyElement {
    let profile = c.state.profile(c.window.profile_id.as_str());
    let space_name = profile
        .map(|p| p.name.clone())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "Personal".to_owned());
    let (asleep, saved_mb) = sleeping_count(c);
    HomeHeader {
        tab_id: tab_id.clone(),
        bar,
        dark: c.look.dark,
        space_name,
        space_hsla: hsla(c.look.theme.hue()),
        asleep,
        saved_mb,
        fresh,
    }
    .into_any_element()
}

pub fn home_dock(
    c: &Chrome,
    tab_id: &TabId,
    bar: Rect,
    page_h: f32,
    fresh: bool,
) -> Option<AnyElement> {
    if page_h - (bar.y + bar.h + 22.0) < 110.0 {
        return None;
    }
    Some(
        HomeDock {
            tab_id: tab_id.clone(),
            profile_id: c.window.profile_id.clone(),
            emit: c.emit.clone(),
            bar,
            page_h,
            dark: c.look.dark,
            fresh,
        }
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
        assert_eq!(QUICK_SITES.len(), 8);
        for site in &QUICK_SITES {
            assert!(site.url.starts_with("https://"), "{}", site.label);
        }
    }

    #[test]
    fn focus_timer_formats_idle_and_elapsed() {
        let start = Instant::now();
        assert_eq!(focus_remaining_label(None, start), "25:00");
        assert_eq!(
            focus_remaining_label(Some(start), start + std::time::Duration::from_secs(65)),
            "23:55"
        );
    }

    #[test]
    fn spring_progress_stays_bounded() {
        assert_eq!(spring_progress(0.0, 0.05), 0.0);
        assert_eq!(spring_progress(ENTRANCE_LENGTH, 0.05), 1.0);
        let mid = spring_progress(0.25, 0.05);
        assert!(mid > 0.0 && mid <= 1.0);
    }
}
