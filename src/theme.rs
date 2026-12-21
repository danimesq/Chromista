use std::collections::BTreeMap;
use std::fmt;
use std::fmt::Write as _;

use crate::Color;

/// The preferred light/dark appearance declared by a theme.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorScheme {
    /// Let the consuming application or desktop choose.
    #[default]
    Default,
    /// Prefer a light appearance.
    Light,
    /// Prefer a dark appearance.
    Dark,
}

/// A named, validated collection of colors.
///
/// Palette keys are source-format names (for Omarchy, keys from
/// `colors.toml`). Chromista does not assign GTK, Qt, or QML-specific meaning
/// to them. A renderer can map these names to its own design tokens.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Palette {
    colors: BTreeMap<String, Color>,
}

impl Palette {
    /// Return a color by its source key.
    pub fn get(&self, key: &str) -> Option<&Color> {
        self.colors.get(key)
    }

    /// Iterate through colors in deterministic key order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Color)> {
        self.colors.iter().map(|(key, color)| (key.as_str(), color))
    }

    /// Return the number of valid colors.
    pub fn len(&self) -> usize {
        self.colors.len()
    }

    /// Return whether the palette contains no valid colors.
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    /// Export colors as toolkit-neutral CSS custom properties.
    ///
    /// Keys are normalized to lowercase ASCII. Unsupported characters are
    /// replaced with hyphens, so source keys cannot inject CSS declarations.
    pub fn to_css_variables(&self) -> String {
        let mut css = String::new();

        for (key, color) in &self.colors {
            let normalized: String = key
                .chars()
                .map(|character| {
                    if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                        character.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .collect();

            let _ = writeln!(css, "--chromista-{normalized}: {};", color.as_css());
        }

        css
    }
}

/// Parsed theme metadata and its validated color palette.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Theme {
    color_scheme: ColorScheme,
    values: BTreeMap<String, String>,
    palette: Palette,
}

impl Theme {
    /// Parse an Omarchy `colors.toml` document.
    ///
    /// String values are preserved as metadata. Only valid CSS hexadecimal
    /// values become palette entries; unrelated strings and invalid colors
    /// remain available through `value` but are not exposed as colors.
    pub fn from_omarchy_toml(source: &str) -> Result<Self, ThemeError> {
        let table: toml::Table = source
            .parse()
            .map_err(|error| ThemeError::InvalidToml(error.to_string()))?;

        let values: BTreeMap<String, String> = table
            .iter()
            .filter_map(|(key, value)| {
                value.as_str().map(|value| (key.clone(), value.to_owned()))
            })
            .collect();

        let color_scheme = match values.get("mode").map(String::as_str) {
            Some("light") => ColorScheme::Light,
            Some("dark") => ColorScheme::Dark,
            _ => ColorScheme::Default,
        };

        let colors = values
            .iter()
            .filter_map(|(key, value)| Color::parse(value).map(|color| (key.clone(), color)))
            .collect();

        Ok(Self {
            color_scheme,
            values,
            palette: Palette { colors },
        })
    }

    /// Return the requested color scheme.
    pub fn color_scheme(&self) -> ColorScheme {
        self.color_scheme
    }

    /// Return a raw string value from the source theme.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    /// Return a validated color from the palette.
    pub fn color_ref(&self, key: &str) -> Option<&Color> {
        self.palette.get(key)
    }

    /// Return a validated color from the palette as an owned value.
    pub fn color(&self, key: &str) -> Option<Color> {
        self.color_ref(key).cloned()
    }

    /// Return the complete validated palette.
    pub fn palette(&self) -> &Palette {
        &self.palette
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

    const CATPPUCCIN: &str = r##"
mode = "dark"
accent = "#89b4fa"
selection = "#45475a"
muted = "#585b70"
background = "#1e1e2e"
dark_background = "#161622"
darker_background = "#101019"
lighter_background = "#313244"
foreground = "#cdd6f4"
dark_foreground = "#6c7086"
light_foreground = "#bac2de"
bright_foreground = "#cdd6f4"
red = "#f38ba8"
icon_mark = "#cba6f7"
"##;

    #[test]
    fn parses_real_world_omarchy_color_keys_without_gui_mappings() {
        let theme = Theme::from_omarchy_toml(CATPPUCCIN).unwrap();

        assert_eq!(theme.color_scheme(), ColorScheme::Dark);
        assert_eq!(theme.palette().len(), 13);
        assert_eq!(theme.color_ref("accent").unwrap().as_css(), "#89b4fa");
        assert_eq!(theme.color_ref("icon_mark").unwrap().as_css(), "#cba6f7");
    }

    #[test]
    fn exports_stable_toolkit_neutral_css_variables() {
        let theme = Theme::from_omarchy_toml(CATPPUCCIN).unwrap();
        let css = theme.palette().to_css_variables();

        assert!(css.contains("--chromista-accent: #89b4fa;"));
        assert!(css.contains("--chromista-background: #1e1e2e;"));
        assert!(!css.contains("@define-color"));
    }

    #[test]
    fn preserves_non_color_metadata_and_ignores_invalid_color_values() {
        let source = r##"mode = "light"
accent = "not-a-color"
background = "#ffffff"
"##;
        let theme = Theme::from_omarchy_toml(source).unwrap();

        assert_eq!(theme.color_scheme(), ColorScheme::Light);
        assert_eq!(theme.value("mode"), Some("light"));
        assert_eq!(theme.value("accent"), Some("not-a-color"));
        assert!(theme.color_ref("accent").is_none());
        assert_eq!(theme.color_ref("background").unwrap().as_css(), "#ffffff");
    }

    #[test]
    fn unknown_and_missing_modes_use_default() {
        for source in ["", r##"mode = "auto""##] {
            let theme = Theme::from_omarchy_toml(source).unwrap();
            assert_eq!(theme.color_scheme(), ColorScheme::Default);
        }
    }
}
