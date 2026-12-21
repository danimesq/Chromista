//! Source-agnostic theme provider contract.

use crate::Theme;

/// Loads a theme from any external or programmatic source.
///
/// Implementations can read desktop settings, configuration files, remote
/// palettes, or an operating-system theme service. GUI toolkits are consumers
/// of the returned theme, never dependencies of this trait.
pub trait ThemeProvider {
    type Error: std::error::Error + Send + Sync + 'static;

    /// Load the currently selected theme.
    fn load_theme(&self) -> Result<Theme, Self::Error>;
}
