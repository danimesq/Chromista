use std::collections::BTreeMap;
use std::fmt;

use crate::Color;

/// The preferred light/dark appearance requested by a theme.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorScheme {
    /// Let the toolkit or desktop choose.
    #[default]
    Default,
    /// Force a light appearance.
    Light,
    /// Force a dark appearance.
    Dark,
}

/// GTK/libadwaita named colors populated from an Omarchy palette.
///
/// Missing source colors remain None; GTK then keeps its normal fallback.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GtkPalette {
    pub accent_bg_color: Option<Color>,
    pub accent_color: Option<Color>,
    pub accent_fg_color: Option<Color>,
    pub window_bg_color: Option<Color>,
    pub window_fg_color: Option<Color>,
    pub view_bg_color: Option<Color>,
    pub view_fg_color: Option<Color>,
    pub headerbar_bg_color: Option<Color>,
    pub headerbar_fg_color: Option<Color>,
    pub card_bg_color: Option<Color>,
    pub card_fg_color: Option<Color>,
    pub dialog_bg_color: Option<Color>,
    pub dialog_fg_color: Option<Color>,
    pub popover_bg_color: Option<Color>,
    pub popover_fg_color: Option<Color>,
    pub destructive_bg_color: Option<Color>,
    pub destructive_color: Option<Color>,
    pub error_color: Option<Color>,
}

impl GtkPalette {
    /// Render GTK named-color definitions, omitting unavailable colors.
    pub fn to_css(&self) -> String {
        let mut css = String::new();
        let definitions = [
            ("accent_bg_color", &self.accent_bg_color),
            ("accent_color", &self.accent_color),
            ("accent_fg_color", &self.accent_fg_color),
            ("window_bg_color", &self.window_bg_color),
            ("window_fg_color", &self.window_fg_color),
            ("view_bg_color", &self.view_bg_color),
            ("view_fg_color", &self.view_fg_color),
            ("headerbar_bg_color", &self.headerbar_bg_color),
            ("headerbar_fg_color", &self.headerbar_fg_color),
            ("card_bg_color", &self.card_bg_color),
            ("card_fg_color", &self.card_fg_color),
            ("dialog_bg_color", &self.dialog_bg_color),
            ("dialog_fg_color", &self.dialog_fg_color),
            ("popover_bg_color", &self.popover_bg_color),
            ("popover_fg_color", &self.popover_fg_color),
            ("destructive_bg_color", &self.destructive_bg_color),
            ("destructive_color", &self.destructive_color),
            ("error_color", &self.error_color),
        ];

        for (name, color) in definitions {
            if let Some(color) = color {
                use fmt::Write as _;
                let _ = writeln!(css, "@define-color {name} {};", color.as_css());
            }
        }

        css
    }
}

/// A parsed theme palette and its GTK/libadwaita projection.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Theme {
    color_scheme: ColorScheme,
    colors: BTreeMap<String, String>,
    gtk: GtkPalette,
}

impl Theme {
    /// Parse an Omarchy colors.toml document.
    ///
    /// The mapping follows the behavior of the original Media Writer
    /// integration while keeping the parsed palette toolkit-independent.
    pub fn from_omarchy_toml(source: &str) -> Result<Self, ThemeError> {
        let table: toml::Table = source
            .parse()
            .map_err(|error| ThemeError::InvalidToml(error.to_string()))?;

        // Omarchy palettes use top-level string values. Non-string TOML
        // values are ignored, matching the original application.
        let colors: BTreeMap<String, String> = table
            .iter()
            .filter_map(|(key, value)| {
                value
                    .as_str()
                    .map(|value| (key.clone(), value.to_owned()))
            })
            .collect();

        let color_scheme = match colors.get("mode").map(String::as_str) {
            Some("light") => ColorScheme::Light,
            Some("dark") => ColorScheme::Dark,
            _ => ColorScheme::Default,
        };

        let get = |key: &str| colors.get(key).and_then(|value| Color::parse(value));
        let accent = get("accent").or_else(|| get("blue"));

        let gtk = GtkPalette {
            accent_bg_color: accent.clone(),
            accent_color: accent,
            accent_fg_color: get("background"),
            window_bg_color: get("background"),
            window_fg_color: get("foreground"),
            view_bg_color: get("dark_background").or_else(|| get("background")),
            view_fg_color: get("foreground"),
            headerbar_bg_color: get("background"),
            headerbar_fg_color: get("foreground"),
            card_bg_color: get("lighter_background"),
            card_fg_color: get("foreground"),
            dialog_bg_color: get("lighter_background"),
            dialog_fg_color: get("foreground"),
            popover_bg_color: get("lighter_background"),
            popover_fg_color: get("foreground"),
            destructive_bg_color: get("red"),
            destructive_color: get("red"),
            error_color: get("red"),
        };

        Ok(Self {
            color_scheme,
            colors,
            gtk,
        })
    }

    /// Return the requested color scheme.
    pub fn color_scheme(&self) -> ColorScheme {
        self.color_scheme
    }

    /// Return a raw string value from the Omarchy palette.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.colors.get(key).map(String::as_str)
    }

    /// Return a validated color from the Omarchy palette.
    pub fn color(&self, key: &str) -> Option<Color> {
        self.value(key).and_then(Color::parse)
    }

    /// Return the GTK/libadwaita color projection.
    pub fn gtk_palette(&self) -> &GtkPalette {
        &self.gtk
    }

    /// Render GTK named-color definitions for this theme.
    pub fn gtk_css(&self) -> String {
        self.gtk.to_css()
    }
}

/// Errors produced while parsing a theme.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ThemeError {
    InvalidToml(String),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidToml(message) => {
                write!(formatter, "invalid Omarchy colors.toml: {message}")
            }
        }
    }
}

impl std::error::Error for ThemeError {}

#[cfg(test)]
mod tests {
    use super::{ColorScheme, Theme};

    const TOKYO_NIGHT: &str = r##"
mode = "dark"
accent = "#7aa2f7"
background = "#1a1b26"
dark_background = "#13141c"
lighter_background = "#24283b"
foreground = "#a9b1d6"
red = "#f7768e"
"##;

    #[test]
    fn maps_omarchy_colors_to_libadwaita_names() {
        let theme = Theme::from_omarchy_toml(TOKYO_NIGHT).unwrap();

        assert_eq!(theme.color_scheme(), ColorScheme::Dark);
        let css = theme.gtk_css();
        assert!(css.contains("@define-color accent_bg_color #7aa2f7;"));
        assert!(css.contains("@define-color window_bg_color #1a1b26;"));
        assert!(css.contains("@define-color view_bg_color #13141c;"));
        assert!(css.contains("@define-color card_bg_color #24283b;"));
        assert!(css.contains("@define-color error_color #f7768e;"));
    }

    #[test]
    fn falls_back_to_blue_when_accent_is_missing_or_invalid() {
        let source = r##"mode = "light"
accent = "not-a-color"
blue = "#336699"
"##;
        let theme = Theme::from_omarchy_toml(source).unwrap();

        assert_eq!(theme.color_scheme(), ColorScheme::Light);
        assert!(theme.gtk_css().contains("@define-color accent_color #336699;"));
    }

    #[test]
    fn missing_and_unknown_modes_use_the_toolkit_default() {
        let theme = Theme::from_omarchy_toml(r##"foreground = "#ffffff""##).unwrap();
        assert_eq!(theme.color_scheme(), ColorScheme::Default);
    }

    #[test]
    fn non_string_values_are_ignored() {
        let source = r##"mode = "dark"
ignored = 42
"##;
        let theme = Theme::from_omarchy_toml(source).unwrap();
        assert_eq!(theme.value("ignored"), None);
    }
}
