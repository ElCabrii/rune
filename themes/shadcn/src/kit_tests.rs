use super::*;
use crate::{FIELDS, STYLES};

fn preset(code: &str) -> Preset {
    Preset::decode(code).unwrap()
}

#[test]
fn neutral_takes_shadcns_exact_variables() {
    let k = kit(&preset("b0"), false);
    assert_eq!(k.c.page, rune::oklch(1.0, 0.0, 0.0));
    assert_eq!(k.c.bg_contrast, rune::oklch(0.205, 0.0, 0.0), "primary");
    assert_eq!(k.c.text_contrast, rune::oklch(0.985, 0.0, 0.0), "primary-foreground");
    assert_eq!(k.c.text_muted, rune::oklch(0.556, 0.0, 0.0), "muted-foreground");
    let dark = kit(&preset("b0"), true);
    assert_eq!(dark.c.page, rune::oklch(0.145, 0.0, 0.0));
}

#[test]
fn the_theme_overrides_the_base_colour_and_charts_come_from_their_own_theme() {
    // buHOvz6: lyra, blue theme on neutral, neutral charts.
    let k = kit(&preset("buHOvz6"), false);
    let s = k.ext_override::<Shadcn>().unwrap();
    assert_eq!(s.colors.primary, rune::oklch(0.488, 0.243, 264.376));
    assert_eq!(s.colors.background, rune::oklch(1.0, 0.0, 0.0));
    assert_eq!(s.colors.chart[0], rune::oklch(0.87, 0.0, 0.0));
}

#[test]
fn bold_menus_highlight_in_primary() {
    let bold = preset("b0").with(Key::MenuAccent, 1);
    let k = kit(&bold, false);
    let menu = k.metrics.menu.unwrap();
    assert_eq!(menu.selected_fill, Some(k.c.bg_contrast));
}

#[test]
fn inverted_menus_draw_dark_in_a_light_window() {
    let inverted = preset("b0").with(Key::MenuColor, 1);
    let k = kit(&inverted, false);
    assert_eq!(k.metrics.menu.unwrap().fill, Some(rune::oklch(0.205, 0.0, 0.0)), "dark popover");
}

#[test]
fn radius_follows_the_preset_and_the_style() {
    let nova = kit(&preset("b0"), false);
    assert_eq!(nova.metrics.button.unwrap().regular.radius, 10.0, "rounded-lg is --radius");
    let large = kit(&preset("b0").with(Key::Radius, 4), false);
    assert_eq!(large.metrics.button.unwrap().regular.radius, 14.0);
    let lyra = kit(&preset("buHOvz6"), false);
    assert_eq!(lyra.metrics.button.unwrap().regular.radius, 0.0, "lyra is square");
}

#[test]
fn every_style_and_icon_library_builds_in_both_appearances() {
    let icon_libraries = FIELDS[Key::IconLibrary as usize].values.len();
    for (i, style) in STYLES.iter().enumerate() {
        for dark in [false, true] {
            let p = Preset::FIRST.with(Key::Style, i).with(Key::IconLibrary, i % icon_libraries);
            let k = kit(&p, dark);
            assert_eq!(k.ext_override::<Shadcn>().unwrap().preset, p, "{style}");
            let _ = rune_kit_core::Button::new("Save").skin(crate::button_skin(&k, crate::Variant::Outline)).build(&k);
            let _ = rune_kit_core::Switch::new(true).build(&k);
        }
    }
}
