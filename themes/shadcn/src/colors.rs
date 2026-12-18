//! A preset's CSS variables, merged as shadcn's `buildRegistryTheme` merges them: the base
//! colour, then the theme over it, the chart colour's `chart-*`, and the bold menu accent.

use rune::Color;

use crate::registry::{self, ThemeVars};
use crate::{Key, Preset};

/// shadcn's colour variables for one appearance, resolved to colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub card_foreground: Color,
    pub popover: Color,
    pub popover_foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    pub accent: Color,
    pub accent_foreground: Color,
    pub destructive: Color,
    pub border: Color,
    pub input: Color,
    pub ring: Color,
    pub chart: [Color; 5],
    pub sidebar: Color,
    pub sidebar_foreground: Color,
    pub sidebar_primary: Color,
    pub sidebar_primary_foreground: Color,
    pub sidebar_accent: Color,
    pub sidebar_accent_foreground: Color,
    pub sidebar_border: Color,
}

/// The theme for `name`, falling back to `neutral` for names shadcn's registry lacks (`gray`).
fn theme_or_neutral(name: &str) -> &'static ThemeVars {
    registry::theme(name).or_else(|| registry::theme("neutral")).expect("the registry has neutral")
}

fn find(vars: &[(&str, [f32; 4])], name: &str) -> Option<Color> {
    vars.iter().find(|(n, _)| *n == name).map(|(_, [l, c, h, a])| rune::oklcha(*l, *c, *h, *a))
}

impl Colors {
    /// The variables `preset` sets in the given appearance.
    pub fn of(preset: &Preset, dark: bool) -> Colors {
        let base = theme_or_neutral(preset.get(Key::BaseColor));
        let theme = theme_or_neutral(preset.get(Key::Theme));
        let chart = theme_or_neutral(preset.get(Key::ChartColor));
        let mode = |t: &'static ThemeVars| if dark { t.dark } else { t.light };
        let var = |name: &str| {
            find(mode(theme), name).or_else(|| find(mode(base), name)).unwrap_or_else(|| missing(name))
        };
        let chart_var = |i: usize| {
            let name = ["chart-1", "chart-2", "chart-3", "chart-4", "chart-5"][i];
            find(mode(chart), name).unwrap_or_else(|| var(name))
        };
        let primary = var("primary");
        let primary_foreground = var("primary-foreground");
        let bold = preset.get(Key::MenuAccent) == "bold";
        Colors {
            background: var("background"),
            foreground: var("foreground"),
            card: var("card"),
            card_foreground: var("card-foreground"),
            popover: var("popover"),
            popover_foreground: var("popover-foreground"),
            primary,
            primary_foreground,
            secondary: var("secondary"),
            secondary_foreground: var("secondary-foreground"),
            muted: var("muted"),
            muted_foreground: var("muted-foreground"),
            accent: if bold { primary } else { var("accent") },
            accent_foreground: if bold { primary_foreground } else { var("accent-foreground") },
            destructive: var("destructive"),
            border: var("border"),
            input: var("input"),
            ring: var("ring"),
            chart: std::array::from_fn(chart_var),
            sidebar: var("sidebar"),
            sidebar_foreground: var("sidebar-foreground"),
            sidebar_primary: var("sidebar-primary"),
            sidebar_primary_foreground: var("sidebar-primary-foreground"),
            sidebar_accent: var("sidebar-accent"),
            sidebar_accent_foreground: var("sidebar-accent-foreground"),
            sidebar_border: var("sidebar-border"),
        }
    }

    /// The variable `name` (`"input"`, `"muted"`), for a style's fills.
    pub(crate) fn by_name(&self, name: &str) -> Option<Color> {
        Some(match name {
            "background" => self.background,
            "foreground" => self.foreground,
            "card" => self.card,
            "popover" => self.popover,
            "primary" => self.primary,
            "secondary" => self.secondary,
            "muted" => self.muted,
            "accent" => self.accent,
            "destructive" => self.destructive,
            "border" => self.border,
            "input" => self.input,
            "ring" => self.ring,
            "white" => Color::WHITE,
            "black" => Color::BLACK,
            _ => return None,
        })
    }
}

/// `--radius` in points: the preset's choice, or its base colour's (10 by default).
pub fn radius(preset: &Preset) -> f32 {
    match preset.get(Key::Radius) {
        "none" => 0.0,
        "small" => 7.2,
        "medium" => 10.0,
        "large" => 14.0,
        _ => {
            let own = |name| registry::theme(name).map_or(0.0, |t| t.radius);
            let r = own(preset.get(Key::Theme));
            if r > 0.0 { r } else if own(preset.get(Key::BaseColor)) > 0.0 { own(preset.get(Key::BaseColor)) } else { 10.0 }
        }
    }
}

#[cold]
#[inline(never)]
fn missing(name: &str) -> Color {
    panic!("shadcn's base colours all define --{name}")
}
