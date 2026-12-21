pub const FOCUS_SHORTCUT_LABEL: &str = if cfg!(target_os = "macos") {
    "⌥⇧F"
} else {
    "Alt+Shift+F"
};

pub const EDGE_PEEK_WIDTH_PX: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusShieldState {
    pub enabled: bool,
    pub sidebar_peek_open: bool,
    pub dim_opacity: f32,
}

impl Default for FocusShieldState {
    fn default() -> Self {
        Self {
            enabled: false,
            sidebar_peek_open: false,
            dim_opacity: 0.72,
        }
    }
}

impl FocusShieldState {
    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        if !self.enabled {
            self.sidebar_peek_open = false;
        }
        self.enabled
    }

    pub fn sidebar_visible(&self) -> bool {
        !self.enabled || self.sidebar_peek_open
    }

    pub fn on_edge_hover(&mut self, pointer_x: f32, window_width: f32, trailing_sidebar: bool) {
        if !self.enabled {
            return;
        }
        let at_edge = if trailing_sidebar {
            pointer_x >= (window_width - EDGE_PEEK_WIDTH_PX).max(0.0)
        } else {
            pointer_x <= EDGE_PEEK_WIDTH_PX
        };
        if at_edge {
            self.sidebar_peek_open = true;
        } else if self.sidebar_peek_open {
            let outside_peek = if trailing_sidebar {
                pointer_x < window_width - 280.0
            } else {
                pointer_x > 280.0
            };
            if outside_peek {
                self.sidebar_peek_open = false;
            }
        }
    }

    pub fn matches_shortcut(alt: bool, shift: bool, key: &str) -> bool {
        alt && shift && key.eq_ignore_ascii_case("f")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_focus_and_peeks_sidebar_on_edge_hover() {
        let mut state = FocusShieldState::default();
        assert!(state.sidebar_visible());
        assert!(FocusShieldState::matches_shortcut(true, true, "f"));
        state.toggle();
        assert!(!state.sidebar_visible());
        state.on_edge_hover(4.0, 1280.0, false);
        assert!(state.sidebar_visible());
        state.on_edge_hover(500.0, 1280.0, false);
        assert!(!state.sidebar_visible());
        state.toggle();
        assert!(state.sidebar_visible());
    }
}
