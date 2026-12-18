//! shadcn's registry as data: colour themes and per-style component measurements, generated
//! into `data.rs` by `tools/gen.mjs` from shadcn's repository.

mod data;

pub(crate) use data::STYLE_LIST;
pub(crate) use data::THEME_LIST;

/// One colour theme or base colour: CSS variables as oklch `[l, c, h, alpha]`, light and dark.
pub(crate) struct ThemeVars {
    pub name: &'static str,
    pub title: &'static str,
    /// `--radius` in points, or 0 when the theme leaves it to the base colour.
    pub radius: f32,
    pub light: &'static [(&'static str, [f32; 4])],
    pub dark: &'static [(&'static str, [f32; 4])],
}

/// A corner radius in terms of the preset's `--radius`: `min(mul * radius + px, max)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rad {
    pub mul: f32,
    pub px: f32,
    pub max: f32,
}

impl Rad {
    pub fn at(self, radius: f32) -> f32 {
        (self.mul * radius + self.px).min(self.max)
    }
}

/// A Tailwind text style: size and line height in points, weight, tracking in em, uppercase.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Txt {
    pub size: f32,
    pub line: f32,
    pub weight: f32,
    pub track: f32,
    pub upper: bool,
}

/// A background: a theme variable (`"input"`, `"background"`) at an opacity, or none (`""`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fill {
    pub var: &'static str,
    pub alpha: f32,
}

/// A box: height (or size), horizontal padding (or padding), corner radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bx {
    pub h: f32,
    pub px: f32,
    pub radius: Rad,
}

/// Fills are `[light, dark]`; shadows are Tailwind names (`""`, `"xs"`, `"md"`).
pub(crate) struct Style {
    pub name: &'static str,
    /// `xs`, `sm`, `default`, `lg`.
    pub button: [Bx; 4],
    /// `icon-xs`, `icon-sm`, `icon`, `icon-lg` (h is the square's side).
    pub icon_button: [Bx; 4],
    pub button_text: Txt,
    pub outline_fill: [Fill; 2],
    pub control_shadow: &'static str,
    pub input: Bx,
    pub input_text: Txt,
    pub input_fill: [Fill; 2],
    /// h is the vertical padding.
    pub textarea: Bx,
    pub card_radius: Rad,
    pub card_pad: f32,
    pub card_gap: f32,
    pub card_shadow: &'static str,
    pub card_text: Txt,
    pub card_title: Txt,
    pub badge: Bx,
    pub checkbox: Bx,
    pub checkbox_fill: [Fill; 2],
    pub radio: Bx,
    /// `[width, height]` at the default and small sizes.
    pub switch: [[f32; 2]; 2],
    pub switch_border: f32,
    pub progress: Bx,
    /// px is the padding.
    pub menu: Bx,
    pub menu_shadow: &'static str,
    /// h is the row height.
    pub menu_item: Bx,
    pub popover_shadow: &'static str,
    /// px is the padding.
    pub dialog: Bx,
    pub dialog_shadow: &'static str,
    /// h is the list's height, px its padding.
    pub tabs: Bx,
    pub tab: Bx,
    /// h is the header's vertical padding.
    pub accordion: Bx,
}

/// The theme named `name`, if shadcn's registry has it (`gray` has no registry entry).
pub(crate) fn theme(name: &str) -> Option<&'static ThemeVars> {
    THEME_LIST.iter().find(|t| t.name == name)
}

/// The style named `name`, falling back to the first (`nova`).
pub(crate) fn style(name: &str) -> &'static Style {
    STYLE_LIST.iter().find(|s| s.name == name).unwrap_or(&STYLE_LIST[0])
}
