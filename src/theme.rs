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
    /// Create an empty palette.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace a named color.
    pub fn insert(&mut self, key: impl Into<String>, color: Color) -> Option<Color> {
        self.colors.insert(key.into(), color)
    }

    /// Remove a color by its source key.
    pub fn remove(&mut self, key: &str) -> Option<Color> {
        self.colors.remove(key)
    }

    /// Add one color using builder-style composition.
    pub fn with_color(mut self, key: impl Into<String>, color: Color) -> Self {
        self.insert(key, color);
        self
    }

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
    /// Start constructing a theme independently of any source file format.
    pub fn builder() -> ThemeBuilder {
        ThemeBuilder::default()
    }

    /// Parse an Omarchy `colors.toml` document.
    ///
    /// String values are preserved as metadata. Only valid CSS hexadecimal
    /// values become palette entries; unrelated strings and invalid colors
    /// remain available through `value` but are not exposed as colors.
    pub fn from_omarchy_toml(source: &str) -> Result<Self, ThemeError> {
        let table: toml::Table = source
            .parse::<toml::Table>()
            .map_err(|error| ThemeError::InvalidToml(error.to_string()))?;

        let color_scheme = match table.get("mode").and_then(toml::Value::as_str) {
            Some("light") => ColorScheme::Light,
            Some("dark") => ColorScheme::Dark,
            _ => ColorScheme::Default,
        };

        let mut builder = Theme::builder().color_scheme(color_scheme);
        for (key, value) in &table {
            if let Some(value) = value.as_str() {
                builder = builder.value(key, value);
            }
        }

        Ok(builder.build())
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

/// Builder for source-independent themes.
///
/// Values preserve arbitrary source metadata. Values that parse as CSS
/// hexadecimal colors are also inserted into the validated palette.
#[derive(Clone, Debug, Default)]
pub struct ThemeBuilder {
    color_scheme: ColorScheme,
    values: BTreeMap<String, String>,
    palette: Palette,
}

impl ThemeBuilder {
    /// Choose the preferred light/dark appearance.
    pub fn color_scheme(mut self, color_scheme: ColorScheme) -> Self {
        self.color_scheme = color_scheme;
        self
    }

    /// Add arbitrary source metadata, automatically indexing valid hex colors.
    pub fn value(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let key = key.into();
        let value = value.into();
        if let Some(color) = Color::parse(&value) {
            self.palette.insert(key.clone(), color);
        } else {
            self.palette.remove(&key);
        }
        self.values.insert(key, value);
        self
    }

    /// Add a validated color directly.
    pub fn color(mut self, key: impl Into<String>, color: Color) -> Self {
        let key = key.into();
        self.values.insert(key.clone(), color.to_string());
        self.palette.insert(key, color);
        self
    }

    /// Finish building the theme.
    pub fn build(self) -> Theme {
        Theme {
            color_scheme: self.color_scheme,
            values: self.values,
            palette: self.palette,
        }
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
    fn builds_a_theme_without_an_omarchy_file() {
        let theme = Theme::builder()
            .color_scheme(ColorScheme::Light)
            .value("name", "Paper")
            .value("mode", "custom")
            .value("background", "#faf7f0")
            .value("foreground", "#29251f")
            .build();

        assert_eq!(theme.color_scheme(), ColorScheme::Light);
        assert_eq!(theme.value("name"), Some("Paper"));
        assert_eq!(
            theme.color_ref("background").unwrap().as_css(),
            "#faf7f0"
        );
        assert_eq!(theme.palette().len(), 2);
    }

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
