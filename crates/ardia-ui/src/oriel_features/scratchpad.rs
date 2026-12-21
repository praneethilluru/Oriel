use std::path::{Path, PathBuf};

use ardia_theme::oriel_presets::ORIEL_SURFACE;
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

pub const SCRATCHPAD_FILENAME: &str = "oriel-scratchpad.md";
const MAX_NOTE_BYTES: usize = 512 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScratchpadState {
    pub open: bool,
    pub loaded: bool,
    pub dirty: bool,
    pub content: String,
    path: Option<PathBuf>,
}

impl ScratchpadState {
    pub fn open_for_profile(&mut self, profile_dir: &Path) {
        let path = profile_dir.join(SCRATCHPAD_FILENAME);
        if !self.loaded || self.path.as_deref() != Some(path.as_path()) {
            let content = std::fs::read_to_string(&path).unwrap_or_default();
            self.content = content;
            self.loaded = true;
            self.dirty = false;
            self.path = Some(path);
        }
        self.open = true;
    }

    pub fn close(&mut self) -> std::io::Result<()> {
        if self.dirty {
            self.save()?;
        }
        self.open = false;
        Ok(())
    }

    pub fn set_content(&mut self, next: String) {
        if next.len() <= MAX_NOTE_BYTES && self.content != next {
            self.content = next;
            self.dirty = true;
        }
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        let Some(path) = self.path.as_ref() else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("md.tmp");
        std::fs::write(&tmp, self.content.as_bytes())?;
        std::fs::rename(tmp, path)?;
        self.dirty = false;
        Ok(())
    }
}

pub fn render_scratchpad_drawer(state: &ScratchpadState, dark: bool) -> AnyElement {
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f88c)
    } else {
        rgba(0x0e11168c)
    };
    let bg = if dark {
        rgba(0x11151ce6)
    } else {
        rgba(0xf7f8fae6)
    };
    let border = if dark {
        rgba(0xf5f6f81c)
    } else {
        rgba(0x0e111618)
    };

    let status = if state.dirty { "Saving…" } else { "Saved" };
    let preview = if state.content.is_empty() {
        "Quick Markdown notes for this profile…".to_owned()
    } else {
        state.content.clone()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(ORIEL_SURFACE.space_sm))
        .p(px(ORIEL_SURFACE.space_md))
        .rounded(px(12.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(div().text_size(px(12.0)).text_color(fg).child("Scratchpad"))
                .child(div().text_size(px(10.0)).text_color(muted).child(status)),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(if state.content.is_empty() { muted } else { fg })
                .child(preview),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn lazy_loads_and_saves_markdown_note() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("oriel-pad-test-{nanos}"));
        let mut pad = ScratchpadState::default();
        assert!(!pad.loaded);
        pad.open_for_profile(&dir);
        assert!(pad.loaded);
        pad.set_content("# Notes\n- Ship Oriel".to_owned());
        assert!(pad.dirty);
        pad.close().unwrap();
        assert!(!pad.dirty);

        let mut reopened = ScratchpadState::default();
        reopened.open_for_profile(&dir);
        assert_eq!(reopened.content, "# Notes\n- Ship Oriel");
        let _ = std::fs::remove_dir_all(dir);
    }
}
