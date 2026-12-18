//! shadcn/ui presets as rune-kit themes. A preset code from ui.shadcn.com/create (or `rune
//! preset`) decodes to a [`Preset`], and [`kit`] builds the rune-kit [`Kit`](rune_kit_core::Kit)
//! it describes: shadcn's colours, radius, style metrics, fonts and icon library. What rune-kit
//! has no token for (chart colours, the card look, the heading font) rides along as the
//! [`Shadcn`] kit extension.
//!
//! ```
//! let preset = rune_theme_shadcn::Preset::decode("b27GcrRo").unwrap();
//! let k = rune_theme_shadcn::kit(&preset, true);
//! let _ = rune_kit_core::Button::new("Save").skin(rune_theme_shadcn::button_skin(&k, Default::default())).build(&k);
//! ```
//!
//! Fonts are named, not bundled: register the [`fonts::FontFile`] the preset names (for example
//! with `Tx::add_font`) and text switches to it; until then it falls back to the sans slot.

#![forbid(unsafe_code)]

mod colors;
pub mod fonts;
pub mod icons;
mod kit;
mod preset;
mod registry;
mod skin;

pub use colors::Colors;
pub use colors::radius;
pub use kit::CardLook;
pub use kit::Shadcn;
pub use kit::kit;
pub use preset::BASE_COLORS;
pub use preset::FIELDS;
pub use preset::FONTS;
pub use preset::FONT_HEADINGS;
pub use preset::Field;
pub use preset::ICON_LIBRARIES;
pub use preset::Key;
pub use preset::MENU_ACCENTS;
pub use preset::MENU_COLORS;
pub use preset::Preset;
pub use preset::RADII;
pub use preset::STYLES;
pub use preset::THEMES;
pub use skin::Variant;
pub use skin::button_skin;

/// A [`rune_kit_core::KitTheme`] for `preset` that follows the window's light or dark appearance.
pub fn theme(preset: Preset) -> rune_kit_core::KitTheme {
    rune_kit_core::KitTheme::new(move |env| kit(&preset, env.dark))
}

/// shadcn's title for an option (`"Rhea"`, `"Blue"`, `"Inverted / Translucent"`).
pub fn title(key: Key, value: &str) -> String {
    match key {
        Key::Theme | Key::BaseColor | Key::ChartColor => match registry::theme(value) {
            Some(t) => t.title.to_owned(),
            None => capitalize(value),
        },
        Key::Font | Key::FontHeading => match fonts::font_file(value) {
            Some(f) => f.title.to_owned(),
            None => capitalize(value),
        },
        Key::IconLibrary => match value {
            "lucide" => "Lucide".into(),
            "hugeicons" => "HugeIcons".into(),
            "tabler" => "Tabler Icons".into(),
            "phosphor" => "Phosphor Icons".into(),
            _ => "Remix Icon".into(),
        },
        Key::MenuColor => match value {
            "default" => "Default / Solid".into(),
            "default-translucent" => "Default / Translucent".into(),
            "inverted" => "Inverted / Solid".into(),
            _ => "Inverted / Translucent".into(),
        },
        _ => capitalize(value),
    }
}

fn capitalize(s: &str) -> String {
    let mut out: String = s.split('-').map(|w| [&w[..1].to_uppercase(), &w[1..]].concat()).collect::<Vec<_>>().join(" ");
    if out.is_empty() {
        out.push('?');
    }
    out
}
