//! Chromista is a toolkit-independent color and theme engine.
//!
//! The first provider reads Omarchy's `colors.toml` and watches for updates.
//! Presentation adapters belong in the consuming GUI toolkit, not here.

mod color;
mod omarchy;
mod theme;

pub use color::Color;
pub use omarchy::{
    OmarchyProvider, OmarchyWatcher, ThemeEvent, ThemeLoadError, ThemeWatchError,
};
pub use theme::{ColorScheme, Palette, Theme, ThemeError};
