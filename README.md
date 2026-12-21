# Chromista 🧬

Chromista is a Rust color and theme engine. It discovers theme sources, parses
palettes, validates color values, exposes semantic color tokens, and watches
for live changes. It deliberately does **not** create windows, widgets, or
depend on a GUI toolkit.

The first parser and optional provider understand Omarchy's `colors.toml`
format. Other providers can be added without coupling the engine to GTK, Qt,
QML, Slint, or any other presentation layer.

## What belongs here

- Validated CSS hexadecimal colors (`#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`).
- Theme metadata such as light/dark mode.
- Named color palettes and source-format values.
- Optional Omarchy theme discovery through XDG state/config directories.
- Optional polling-based live theme watching, including theme replacement.
- Toolkit-neutral CSS custom-property export.

GUI widgets, window management, platform surfaces, and GUI-specific theme
adapters belong in GUI toolkits such as
[OmarchyRustEverything (ORE)](https://github.com/danimesq/OmarchyRustEverything).

## Quick start

```toml
[dependencies]
chromista = { git = "https://github.com/danimesq/Chromista" }
```

To use the color/theme parser without the XDG Omarchy discovery and watcher
module, disable default features:

```toml
[dependencies]
chromista = { git = "https://github.com/danimesq/Chromista", default-features = false }
```

```rust
use chromista::Theme;

let theme = Theme::from_omarchy_toml(
    r##"mode = "dark"
accent = "#89b4fa"
background = "#1e1e2e"
"##,
)?;

assert_eq!(theme.value("mode"), Some("dark"));
println!("{}", theme.palette().to_css_variables());

# Ok::<(), Box<dyn std::error::Error>>(())
```

Themes do not need to come from TOML. Build one directly from Rust values:

```rust
use chromista::{Color, ColorScheme, Theme};

let theme = Theme::builder()
    .color_scheme(ColorScheme::Dark)
    .value("name", "Midnight")
    .color("background", Color::parse("#10131a").unwrap())
    .color("foreground", Color::parse("#e6eaf2").unwrap())
    .color("accent", Color::parse("#9bc2ff").unwrap())
    .build();
```

For integrations that load palettes from other sources, implement
`ThemeProvider` and return a `Theme`. This keeps source discovery separate
from GUI presentation. Omarchy is the first optional provider:

```rust
use chromista::{OmarchyProvider, ThemeProvider};

let provider = OmarchyProvider::discover()
    .expect("no active Omarchy theme was found");
let theme = provider.load_theme()?;
```

## Test

```sh
cargo fmt --all -- --check
cargo test --no-default-features
cargo test
```

Chromista has no GUI dependencies. The color engine can be used by a desktop
application, a shell plugin, a command-line tool, or another toolkit without
pulling in a graphical stack.
