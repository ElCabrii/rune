//! shadcn's button variants as rune-kit [`ButtonSkin`]s.

use rune::Color;
use rune_kit_core::{ButtonSkin, ButtonVariant, Kit};

use crate::Shadcn;

/// shadcn's `Button` variants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Secondary,
    Outline,
    Ghost,
    Destructive,
    Link,
}

/// The skin for `variant` on a kit from [`crate::kit`]; rune-kit's own skins on other kits.
pub fn button_skin(k: &Kit, variant: Variant) -> ButtonSkin {
    let Some(s) = k.ext_override::<Shadcn>() else {
        return ButtonSkin::for_variant(k, ButtonVariant::Contrast);
    };
    let c = &s.colors;
    let base = |fill: Color, ink: Color, hover: Color| {
        ButtonSkin::for_variant(k, ButtonVariant::Ghost)
            .fill(fill)
            .sheen(None)
            .shadows(vec![])
            .ring(None)
            .hover(hover)
            .pressed(hover)
            .ink(ink)
            .icon(ink)
            .disabled_opacity(0.5)
    };
    let tint = if s.dark { 0.2 } else { 0.1 };
    match variant {
        Variant::Default => base(c.primary, c.primary_foreground, c.background.alpha(0.2)),
        Variant::Secondary => base(c.secondary, c.secondary_foreground, c.foreground.alpha(0.05)),
        Variant::Outline => base(s.outline, c.foreground, c.muted)
            .ring(Some((1.0, if s.dark { c.input } else { c.border })))
            .shadows(k.elevation.button_neutral.clone()),
        Variant::Ghost => base(Color::TRANSPARENT, c.foreground, c.muted),
        Variant::Destructive => base(c.destructive.alpha(tint), c.destructive, c.destructive.alpha(tint)),
        Variant::Link => base(Color::TRANSPARENT, c.primary, Color::TRANSPARENT),
    }
}
