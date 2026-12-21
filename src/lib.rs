//! Chromista is a toolkit-independent color and theme engine.
//!
//! The first optional provider reads Omarchy's `colors.toml` and watches for
//! updates. Presentation adapters belong in the consuming GUI toolkit, not here.

mod color;
mod theme;

#[cfg(feature = "provider-omarchy")]
mod omarchy;
mod provider;

pub use color::Color;
pub use provider::ThemeProvider;
pub use theme::{ColorScheme, Palette, Theme, ThemeBuilder, ThemeError};

#[cfg(feature = "provider-omarchy")]
pub use omarchy::{
    OmarchyProvider, OmarchyWatcher, ThemeEvent, ThemeLoadError, ThemeWatchError,
};
