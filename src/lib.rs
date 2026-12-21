//! Chromista: adaptive theme discovery and propagation for Rust applications.
//!
//! The first provider reproduces the Omarchy colors.toml contract. The core
//! has no GUI dependency; toolkit adapters are opt-in Cargo features.

mod color;
mod omarchy;
mod theme;

#[cfg(feature = "gtk-adapter")]
pub mod gtk;

pub use color::Color;
pub use omarchy::{
    OmarchyProvider, OmarchyWatcher, ThemeEvent, ThemeLoadError, ThemeWatchError,
};
pub use theme::{ColorScheme, GtkPalette, Theme, ThemeError};
