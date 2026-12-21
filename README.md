# Chromista 🧬

Chromista is a Rust color and theme engine. It discovers theme sources, parses
palettes, validates color values, exposes semantic color tokens, and watches
for live changes. It deliberately does **not** create windows, widgets, or
depend on a GUI toolkit.

The first provider understands Omarchy's `colors.toml` format. Other providers
can be added without coupling the engine to GTK, Qt, QML, Slint, or any other
presentation layer.

## What belongs here

- Validated CSS hexadecimal colors (`#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`).
- Theme metadata such as light/dark mode.
- Named color palettes and source-format values.
- Omarchy theme discovery through XDG state/config directories.
- Poll-based live theme watching, including replacement of the active theme.
- Toolkit-neutral CSS custom-property export.

GUI widgets, window management, platform surfaces, and GUI-specific theme
adapters belong in GUI toolkits such as
[OmarchyRustEverything (ORE)](https://github.com/danimesq/OmarchyRustEverything).

## Quick start

```toml
[dependencies]
chromista = { git = "https://github.com/danimesq/Chromista" }
```

```rust
use chromista::OmarchyProvider;

let provider = OmarchyProvider::discover()
    .expect("no active Omarchy theme was found");

let theme = provider.load()?;
assert_eq!(theme.value("mode"), Some("dark"));

if let Some(accent) = theme.color_ref("accent") {
    println!("accent: {accent}");
}

println!("{}", theme.palette().to_css_variables());
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Test

```sh
cargo test
cargo fmt --check
```

Chromista has no GUI dependencies. The color engine can be used by a desktop
application, a shell plugin, a command-line tool, or another toolkit without
pulling in a graphical stack.
