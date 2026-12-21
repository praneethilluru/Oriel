use crate::color::RgbaColor;
use crate::profile_theme::{
    ProfileTheme, ThemeColor, ThemeLook, ThemeMode, ThemeStop, ThemeTexture,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OrielPreset {
    ObsidianGlass,
    AlabasterLight,
    NordicMist,
    MidnightSlate,
    WarmPaper,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrielSurfaceTokens {
    pub hairline_width: f32,
    pub hairline_dark: RgbaColor,
    pub hairline_light: RgbaColor,
    pub space_xs: f32,
    pub space_sm: f32,
    pub space_md: f32,
    pub space_lg: f32,
    pub space_xl: f32,
    pub focus_ring_width: f32,
    pub focus_ring_color: RgbaColor,
    pub active_tab_bar_width: f32,
    pub split_divider_width: f32,
    pub split_divider_dark: RgbaColor,
    pub split_divider_light: RgbaColor,
    pub tabular_numerals: bool,
}

pub const ORIEL_SURFACE: OrielSurfaceTokens = OrielSurfaceTokens {
    hairline_width: 1.0,
    hairline_dark: RgbaColor::rgba8(245, 246, 248, 0.10),
    hairline_light: RgbaColor::rgba8(14, 17, 22, 0.09),
    space_xs: 4.0,
    space_sm: 8.0,
    space_md: 12.0,
    space_lg: 16.0,
    space_xl: 20.0,
    focus_ring_width: 2.0,
    focus_ring_color: RgbaColor::rgba8(79, 140, 255, 0.72),
    active_tab_bar_width: 2.5,
    split_divider_width: 1.0,
    split_divider_dark: RgbaColor::rgba8(245, 246, 248, 0.12),
    split_divider_light: RgbaColor::rgba8(14, 17, 22, 0.11),
    tabular_numerals: true,
};

impl OrielPreset {
    pub const ALL: [OrielPreset; 5] = [
        OrielPreset::ObsidianGlass,
        OrielPreset::AlabasterLight,
        OrielPreset::NordicMist,
        OrielPreset::MidnightSlate,
        OrielPreset::WarmPaper,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            OrielPreset::ObsidianGlass => "obsidian-glass",
            OrielPreset::AlabasterLight => "alabaster-light",
            OrielPreset::NordicMist => "nordic-mist",
            OrielPreset::MidnightSlate => "midnight-slate",
            OrielPreset::WarmPaper => "warm-paper",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            OrielPreset::ObsidianGlass => "Obsidian Glass",
            OrielPreset::AlabasterLight => "Alabaster Light",
            OrielPreset::NordicMist => "Nordic Mist",
            OrielPreset::MidnightSlate => "Midnight Slate",
            OrielPreset::WarmPaper => "Warm Paper",
        }
    }

    pub const fn mode(self) -> ThemeMode {
        match self {
            OrielPreset::ObsidianGlass | OrielPreset::MidnightSlate => ThemeMode::Dark,
            OrielPreset::AlabasterLight | OrielPreset::NordicMist | OrielPreset::WarmPaper => {
                ThemeMode::Light
            }
        }
    }

    pub const fn accent(self) -> RgbaColor {
        match self {
            OrielPreset::ObsidianGlass => RgbaColor::rgb8(79, 140, 255),
            OrielPreset::AlabasterLight => RgbaColor::rgb8(46, 98, 224),
            OrielPreset::NordicMist => RgbaColor::rgb8(74, 122, 148),
            OrielPreset::MidnightSlate => RgbaColor::rgb8(139, 140, 255),
            OrielPreset::WarmPaper => RgbaColor::rgb8(168, 98, 56),
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.id() == id)
    }

    pub fn theme(self) -> ProfileTheme {
        let look = match self {
            OrielPreset::ObsidianGlass => make_look(
                [rgb(14, 17, 22), rgb(22, 28, 39), rgb(38, 49, 71)],
                0.72,
                0.28,
                ThemeTexture::Grain,
                0.88,
                138.0,
            ),
            OrielPreset::AlabasterLight => make_look(
                [rgb(246, 247, 249), rgb(235, 239, 246), rgb(223, 230, 242)],
                0.55,
                0.18,
                ThemeTexture::Sand,
                0.92,
                145.0,
            ),
            OrielPreset::NordicMist => make_look(
                [rgb(226, 234, 239), rgb(206, 220, 228), rgb(184, 203, 214)],
                0.62,
                0.24,
                ThemeTexture::Grain,
                0.86,
                132.0,
            ),
            OrielPreset::MidnightSlate => make_look(
                [rgb(13, 16, 28), rgb(24, 30, 51), rgb(44, 42, 74)],
                0.76,
                0.32,
                ThemeTexture::Denim,
                0.85,
                128.0,
            ),
            OrielPreset::WarmPaper => make_look(
                [rgb(245, 241, 234), rgb(237, 230, 218), rgb(226, 216, 200)],
                0.52,
                0.26,
                ThemeTexture::Tweed,
                0.94,
                150.0,
            ),
        };
        let mode = self.mode();
        let dark = (mode == ThemeMode::Dark).then(|| look.clone());
        ProfileTheme { look, mode, dark }
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> ThemeColor {
    ThemeColor::new(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0, 1.0)
}

fn make_look(
    colors: [ThemeColor; 3],
    intensity: f64,
    grain: f64,
    texture: ThemeTexture,
    translucency: f64,
    angle: f64,
) -> ThemeLook {
    ThemeLook {
        stops: vec![
            ThemeStop {
                color: colors[0],
                x: 0.08,
                y: 0.12,
            },
            ThemeStop {
                color: colors[1],
                x: 0.52,
                y: 0.48,
            },
            ThemeStop {
                color: colors[2],
                x: 0.92,
                y: 0.88,
            },
        ],
        intensity,
        grain,
        texture,
        translucency,
        angle: Some(angle),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_oriel_presets_round_trip_and_carry_three_stops() {
        assert_eq!(OrielPreset::ALL.len(), 5);
        for preset in OrielPreset::ALL {
            assert_eq!(OrielPreset::from_id(preset.id()), Some(preset));
            let theme = preset.theme();
            assert_eq!(theme.look.stops.len(), 3);
            assert!(theme.look.grain > 0.0 && theme.look.grain <= 1.0);
            assert_eq!(theme.mode, preset.mode());
            let json = theme.look.to_value();
            assert!(ThemeLook::sanitize(&json).is_some());
        }
    }

    #[test]
    fn surface_spacing_scale_matches_four_pixel_grid() {
        assert_eq!(ORIEL_SURFACE.space_xs, 4.0);
        assert_eq!(ORIEL_SURFACE.space_sm, 8.0);
        assert_eq!(ORIEL_SURFACE.space_md, 12.0);
        assert_eq!(ORIEL_SURFACE.space_lg, 16.0);
        assert_eq!(ORIEL_SURFACE.space_xl, 20.0);
        assert_eq!(ORIEL_SURFACE.hairline_width, 1.0);
        assert!(ORIEL_SURFACE.tabular_numerals);
    }
}
