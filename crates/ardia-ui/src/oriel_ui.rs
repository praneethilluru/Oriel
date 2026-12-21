use std::sync::{Arc, OnceLock};

use ardia_theme::oriel_presets::ORIEL_SURFACE;
use chrono::{Local, Timelike};
use gpui::{
    AnyElement, Image, ImageFormat, IntoElement, ParentElement, Styled, div, img, px, rgb, rgba,
};

pub const ORIEL_AUTHOR: &str = "Praneeth Reddy";
pub const ORIEL_NAME: &str = "Oriel";
pub const ORIEL_HOME_URL: &str = "https://oriel.browser";
pub const ORIEL_LICENSE_SUMMARY: &str =
    "GPL-3.0 (distributed bundle) · Apache-2.0 (Oriel & Ardia sources)";
pub const ORIEL_THIRD_PARTY_SUMMARY: &str =
    "Chromium (BSD-3-Clause) · Helium (GPL-3.0) · uBlock Origin (GPL-3.0)";

pub fn oriel_logo_image() -> Arc<Image> {
    static LOGO: OnceLock<Arc<Image>> = OnceLock::new();
    Arc::clone(LOGO.get_or_init(|| {
        Arc::new(Image::from_bytes(
            ImageFormat::Svg,
            include_bytes!("../../../assets/branding/oriel-logo.svg").to_vec(),
        ))
    }))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AboutOrielData {
    pub version: String,
    pub engine_version: String,
    pub build_id: String,
}

impl AboutOrielData {
    pub fn new(
        version: impl Into<String>,
        engine_version: impl Into<String>,
        build_id: impl Into<String>,
    ) -> Self {
        Self {
            version: version.into(),
            engine_version: engine_version.into(),
            build_id: build_id.into(),
        }
    }
}

pub fn render_about_oriel_modal(data: &AboutOrielData, dark: bool) -> AnyElement {
    let bg = if dark { rgb(0x11151c) } else { rgb(0xf7f8fa) };
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f8a6)
    } else {
        rgba(0x0e111699)
    };
    let border = if dark {
        rgba(0xf5f6f81c)
    } else {
        rgba(0x0e111618)
    };
    let row_bg = if dark {
        rgba(0xffffff08)
    } else {
        rgba(0x00000006)
    };

    let info_row = |label: &'static str, value: String| {
        div()
            .flex()
            .justify_between()
            .items_center()
            .px(px(ORIEL_SURFACE.space_md))
            .py(px(ORIEL_SURFACE.space_sm))
            .rounded(px(8.0))
            .bg(row_bg)
            .child(div().text_size(px(12.0)).text_color(muted).child(label))
            .child(div().text_size(px(12.0)).text_color(fg).child(value))
    };

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(ORIEL_SURFACE.space_lg))
        .p(px(ORIEL_SURFACE.space_xl))
        .w(px(360.0))
        .rounded(px(16.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(img(oriel_logo_image()).w(px(56.0)).h(px(56.0)))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(ORIEL_SURFACE.space_xs))
                .child(div().text_size(px(20.0)).text_color(fg).child(ORIEL_NAME))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(muted)
                        .child(format!("Created by {ORIEL_AUTHOR}")),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .gap(px(ORIEL_SURFACE.space_xs))
                .child(info_row("Version", data.version.clone()))
                .child(info_row("Build", data.build_id.clone()))
                .child(info_row("Engine", data.engine_version.clone()))
                .child(info_row("Author", ORIEL_AUTHOR.to_owned())),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(ORIEL_SURFACE.space_xs))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child(ORIEL_LICENSE_SUMMARY),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(muted)
                        .child(ORIEL_THIRD_PARTY_SUMMARY),
                ),
        )
        .into_any_element()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NtpFavoriteTile {
    pub title: String,
    pub url: String,
    pub glyph: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NtpCanvasModel {
    pub space_badge: Option<String>,
    pub command_shortcut: String,
    pub favorites: Vec<NtpFavoriteTile>,
}

impl Default for NtpCanvasModel {
    fn default() -> Self {
        Self {
            space_badge: None,
            command_shortcut: if cfg!(target_os = "macos") {
                "⌘L".to_owned()
            } else {
                "Ctrl+L".to_owned()
            },
            favorites: Vec::new(),
        }
    }
}

pub fn ntp_clock_label() -> String {
    let now = Local::now();
    format!("{:02}:{:02}", now.hour(), now.minute())
}

pub fn render_oriel_ntp_canvas(model: &NtpCanvasModel, dark: bool) -> AnyElement {
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f899)
    } else {
        rgba(0x0e11168a)
    };
    let surface = if dark {
        rgba(0xffffff0a)
    } else {
        rgba(0x00000006)
    };
    let border = if dark {
        rgba(0xf5f6f81a)
    } else {
        rgba(0x0e111614)
    };

    let mut root = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size_full()
        .gap(px(ORIEL_SURFACE.space_xl));

    if let Some(badge) = &model.space_badge {
        root = root.child(
            div()
                .px(px(ORIEL_SURFACE.space_md))
                .py(px(ORIEL_SURFACE.space_xs))
                .rounded(px(999.0))
                .bg(surface)
                .border_1()
                .border_color(border)
                .text_size(px(11.0))
                .text_color(muted)
                .child(badge.clone()),
        );
    }

    root = root
        .child(img(oriel_logo_image()).w(px(40.0)).h(px(40.0)))
        .child(
            div()
                .text_size(px(42.0))
                .text_color(fg)
                .child(ntp_clock_label()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .w(px(420.0))
                .px(px(ORIEL_SURFACE.space_lg))
                .py(px(ORIEL_SURFACE.space_md))
                .rounded(px(12.0))
                .bg(surface)
                .border_1()
                .border_color(border)
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(muted)
                        .child("Search, jump to tab, or run a command…"),
                )
                .child(
                    div()
                        .px(px(ORIEL_SURFACE.space_sm))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(border)
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child(model.command_shortcut.clone()),
                ),
        );

    if !model.favorites.is_empty() {
        let tiles = model.favorites.iter().take(8).map(|tile| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(ORIEL_SURFACE.space_xs))
                .w(px(68.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(44.0))
                        .h(px(44.0))
                        .rounded(px(12.0))
                        .bg(surface)
                        .border_1()
                        .border_color(border)
                        .text_size(px(16.0))
                        .text_color(fg)
                        .child(tile.glyph.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child(tile.title.clone()),
                )
        });
        root = root.child(div().flex().gap(px(ORIEL_SURFACE.space_md)).children(tiles));
    }

    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ntp_clock_uses_five_char_hh_mm_format() {
        let label = ntp_clock_label();
        assert_eq!(label.len(), 5);
        assert_eq!(label.as_bytes()[2], b':');
    }

    #[test]
    fn about_oriel_data_preserves_versions() {
        let data = AboutOrielData::new("0.3.0", "OrielCore 159", "168");
        assert_eq!(data.version, "0.3.0");
        assert_eq!(ORIEL_AUTHOR, "Praneeth Reddy");
    }
}
