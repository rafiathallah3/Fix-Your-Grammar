use crate::config::ThemePreference;
use iced::{Color, Font, Theme};
use std::path::PathBuf;

pub const FONT_UI: Font = Font::with_name("Inter");
pub const FONT_UI_MEDIUM: Font = Font {
    weight: iced::font::Weight::Medium,
    ..Font::with_name("Inter")
};
pub const FONT_UI_SEMIBOLD: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..Font::with_name("Inter")
};
pub const FONT_UI_BOLD: Font = Font {
    weight: iced::font::Weight::Bold,
    ..Font::with_name("Inter")
};
pub const FONT_MONO: Font = Font::with_name("JetBrainsMono Nerd Font");

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppPalette {
    pub name: &'static str,
    pub is_light: bool,
    /// Outer popup frosted glass (~92% opacity)
    pub popup_bg: Color,
    /// Inner text & suggestion card surface (~96% opacity)
    pub card_bg: Color,
    /// Card hover surface
    pub card_hover_bg: Color,
    /// Card pressed surface
    pub card_pressed_bg: Color,
    /// Recessed surface (settings outer background / text input fill)
    pub surface_recessed: Color,
    /// Settings card surface
    pub settings_card_bg: Color,
    /// Primary text (high contrast)
    pub text: Color,
    /// Secondary / subtitle text
    pub subtext: Color,
    /// Muted hint / footer text
    pub muted: Color,
    /// Primary accent (Rem blue / Ocean blue)
    pub accent: Color,
    /// Deeper accent for hover / active pills
    pub accent_deep: Color,
    /// Secondary accent (Ribbon pink / Crimson) for "Improved" pill & highlights
    pub secondary_accent: Color,
    /// Outer glacial border (1.5px)
    pub outer_border: Color,
    /// Inner subtle card border
    pub inner_border: Color,
    /// Selected card highlight border
    pub selected_border: Color,
    /// Badge pill background for "Corrected"
    pub badge_corrected_bg: Color,
    /// Badge pill background for "Improved"
    pub badge_improved_bg: Color,
    /// Shadow color
    pub shadow: Color,
    /// Success / error
    pub success: Color,
    pub danger: Color,
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba8(r, g, b, a)
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

impl AppPalette {
    /// Re:Zero — "Rem Sky 2.0" (Misty Semi-Light Blue) matching ~/.config/waybar/style-rezero.css
    pub fn rem_sky() -> Self {
        Self {
            name: "Rem Sky 2.0",
            is_light: true,
            popup_bg: rgba(0xdd, 0xe9, 0xf8, 0.92),         // @base #dde9f8 @ 92%
            card_bg: rgba(0xe6, 0xf0, 0xfb, 0.96),          // @mantle #e6f0fb @ 96%
            card_hover_bg: rgba(0xcf, 0xe0, 0xf5, 0.98),    // @crust #cfe0f5
            card_pressed_bg: rgba(0xc2, 0xd7, 0xf0, 1.0),   // @surface0 #c2d7f0
            surface_recessed: rgb(0xcf, 0xe0, 0xf5),        // @crust #cfe0f5
            settings_card_bg: rgb(0xe6, 0xf0, 0xfb),        // @mantle #e6f0fb
            text: rgb(0x1e, 0x2b, 0x54),                    // @text #1e2b54 (deep crisp navy)
            subtext: rgb(0x2e, 0x3d, 0x6b),                 // @subtext1 #2e3d6b
            muted: rgb(0x47, 0x56, 0x85),                   // @subtext0 #475685
            accent: rgb(0x4b, 0x83, 0xd1),                  // @blue #4b83d1 (primary Rem blue)
            accent_deep: rgb(0x3b, 0x6c, 0xb8),             // @sapphire #3b6cb8
            secondary_accent: rgb(0xd1, 0x4f, 0x82),        // @rose #d14f82 (ribbon-pink high contrast)
            outer_border: rgba(0x4b, 0x83, 0xd1, 0.62),     // glacial Rem-blue border
            inner_border: rgba(0x4b, 0x83, 0xd1, 0.28),
            selected_border: rgb(0x3b, 0x6c, 0xb8),         // @sapphire
            badge_corrected_bg: rgba(0x4b, 0x83, 0xd1, 0.16),
            badge_improved_bg: rgba(0xe8, 0x6a, 0x9a, 0.18), // @pink #e86a9a tint
            shadow: rgba(0x1e, 0x2b, 0x54, 0.20),
            success: rgb(0x2b, 0x96, 0x88),                 // @mint #2b9688
            danger: rgb(0xd6, 0x45, 0x6b),                  // @red #d6456b
        }
    }

    /// SNBP × SNBT Glacial Sky Mist (Light) matching ~/.config/waybar/style-revenge.css
    pub fn glacial_sky() -> Self {
        Self {
            name: "Glacial Sky Mist",
            is_light: true,
            popup_bg: rgba(0xf0, 0xf6, 0xfb, 0.92),         // @base #f0f6fb @ 92%
            card_bg: rgba(0xe4, 0xef, 0xf8, 0.96),          // @mantle #e4eff8 @ 96%
            card_hover_bg: rgba(0xd5, 0xe5, 0xf2, 0.98),    // @crust #d5e5f2
            card_pressed_bg: rgba(0xc7, 0xdb, 0xed, 1.0),   // @surface0 #c7dbed
            surface_recessed: rgb(0xd5, 0xe5, 0xf2),        // @crust #d5e5f2
            settings_card_bg: rgb(0xf0, 0xf6, 0xfb),        // @base #f0f6fb
            text: rgb(0x1e, 0x29, 0x3b),                    // @text #1e293b
            subtext: rgb(0x33, 0x41, 0x55),
            muted: rgb(0x47, 0x55, 0x69),                   // @subtext0 #475569
            accent: rgb(0x02, 0x84, 0xc7),                  // @sky #0284c7 (Ocean Blue)
            accent_deep: rgb(0x03, 0x69, 0xa1),             // @sapphire #0369a1
            secondary_accent: rgb(0xe1, 0x1d, 0x48),        // @red #e11d48 (Crimson)
            outer_border: rgba(0x02, 0x84, 0xc7, 0.58),
            inner_border: rgba(0x02, 0x84, 0xc7, 0.26),
            selected_border: rgb(0x03, 0x69, 0xa1),
            badge_corrected_bg: rgba(0x02, 0x84, 0xc7, 0.15),
            badge_improved_bg: rgba(0xe1, 0x1d, 0x48, 0.13),
            shadow: rgba(0x1e, 0x29, 0x3b, 0.18),
            success: rgb(0x16, 0xa3, 0x4a),                 // @green #16a34a
            danger: rgb(0xe1, 0x1d, 0x48),                  // @red #e11d48
        }
    }

    /// Dark Slate fallback (great for Windows dark mode or users who prefer dark UI)
    pub fn dark_slate() -> Self {
        Self {
            name: "Dark Slate",
            is_light: false,
            popup_bg: rgba(0x11, 0x18, 0x27, 0.92),
            card_bg: rgba(0x1f, 0x29, 0x37, 0.96),
            card_hover_bg: rgba(0x28, 0x35, 0x48, 0.98),
            card_pressed_bg: rgba(0x1e, 0x29, 0x3b, 1.0),
            surface_recessed: rgb(0x0b, 0x12, 0x20),
            settings_card_bg: rgb(0x11, 0x18, 0x27),
            text: rgb(0xf3, 0xf4, 0xf6),
            subtext: rgb(0xcb, 0xd5, 0xe1),
            muted: rgb(0x9c, 0xa3, 0xaf),
            accent: rgb(0x60, 0xa5, 0xfa),
            accent_deep: rgb(0x3b, 0x82, 0xf6),
            secondary_accent: rgb(0xf4, 0x72, 0xb6),
            outer_border: rgba(0x60, 0xa5, 0xfa, 0.45),
            inner_border: rgba(0x4b, 0x55, 0x63, 0.55),
            selected_border: rgb(0x60, 0xa5, 0xfa),
            badge_corrected_bg: rgba(0x60, 0xa5, 0xfa, 0.18),
            badge_improved_bg: rgba(0xf4, 0x72, 0xb6, 0.18),
            shadow: rgba(0x00, 0x00, 0x00, 0.40),
            success: rgb(0x34, 0xd3, 0x99),
            danger: rgb(0xf8, 0x71, 0x71),
        }
    }

    /// Converts this palette into a custom `iced::Theme` so pick_lists, inputs, and scrollbars match.
    pub fn to_iced_theme(self) -> Theme {
        Theme::custom(
            self.name.to_string(),
            iced::theme::Palette {
                background: self.settings_card_bg,
                text: self.text,
                primary: self.accent,
                success: self.success,
                danger: self.danger,
            },
        )
    }
}

/// Resolves the active palette from `ThemePreference`, reading `~/.config/hypr/current_theme.txt` in `Auto` mode.
pub fn resolve_palette(pref: ThemePreference) -> AppPalette {
    match pref {
        ThemePreference::RemSky => AppPalette::rem_sky(),
        ThemePreference::GlacialSky => AppPalette::glacial_sky(),
        ThemePreference::DarkSlate => AppPalette::dark_slate(),
        ThemePreference::Auto => detect_hyprland_palette().unwrap_or_else(|| {
            #[cfg(target_os = "linux")]
            {
                AppPalette::rem_sky()
            }
            #[cfg(not(target_os = "linux"))]
            {
                AppPalette::dark_slate()
            }
        }),
    }
}

fn hypr_theme_file() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("hypr")
            .join("current_theme.txt"),
    )
}

pub fn detect_hyprland_palette() -> Option<AppPalette> {
    let path = hypr_theme_file()?;
    let raw = std::fs::read_to_string(path).ok()?;
    parse_hypr_theme_name(&raw)
}

pub fn parse_hypr_theme_name(raw: &str) -> Option<AppPalette> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "rezero" | "rem" | "rem-sky" => Some(AppPalette::rem_sky()),
        "revenge" | "glacial" | "snbp" => Some(AppPalette::glacial_sky()),
        "dark" | "dark-slate" => Some(AppPalette::dark_slate()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hyprland_theme_names() {
        assert_eq!(parse_hypr_theme_name("rezero\n"), Some(AppPalette::rem_sky()));
        assert_eq!(
            parse_hypr_theme_name("  revenge "),
            Some(AppPalette::glacial_sky())
        );
        assert_eq!(parse_hypr_theme_name("unknown"), None);
    }

    #[test]
    fn explicit_preferences_resolve_deterministically() {
        assert_eq!(resolve_palette(ThemePreference::RemSky).name, "Rem Sky 2.0");
        assert_eq!(
            resolve_palette(ThemePreference::GlacialSky).name,
            "Glacial Sky Mist"
        );
        assert_eq!(
            resolve_palette(ThemePreference::DarkSlate).name,
            "Dark Slate"
        );
    }
}
