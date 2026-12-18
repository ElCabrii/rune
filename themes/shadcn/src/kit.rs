//! A preset as a rune-kit [`Kit`]: shadcn's colours on the palette, the style's measurements on
//! the metrics, its fonts on the type scale and its icon library on the glyphs.

use rune::{Color, Family, Shadow, TextStyle};
use rune_kit_core::{
    AccordionMetrics, BadgeMetrics, ButtonMetrics, BySize, CheckboxColors, DialogMetrics, Elevation, FieldMetrics,
    Glyphs, IconButtonMetrics, Kit, MenuMetrics, PaletteFocus, PaletteSeed, PopoverMetrics, PopupBackdrop,
    PopupRowMetrics, ProgressMetrics, RadioLook, Radius, SegmentedLook, SegmentedMetrics, StateColors, SwitchLook,
    SwitchMetrics, TextAreaMetrics, Type,
};

use crate::colors::{self, Colors};
use crate::fonts::{FontKind, font_file};
use crate::icons::{Ic, icon};
use crate::registry::{self, Bx, Fill, Style, Txt};
use crate::{Key, Preset};

/// What a shadcn kit carries beyond rune-kit's tokens, attached as a kit extension: read it
/// with `k.ext_override::<Shadcn>()` (`None` on kits this crate didn't build).
#[derive(Clone, Debug)]
pub struct Shadcn {
    pub preset: Preset,
    pub dark: bool,
    /// `--radius` in points.
    pub radius: f32,
    pub colors: Colors,
    /// Index into [`crate::ICON_LIBRARIES`]; draw icons with [`Shadcn::icon`].
    pub icon_library: usize,
    /// The heading font at the card title's size (`--font-heading`).
    pub heading: TextStyle,
    pub card: CardLook,
    /// The outline button's fill (`.cn-button-variant-outline`).
    pub outline: Color,
    /// Menus draw in the dark theme whatever the window's (`Inverted`).
    pub menu_inverted: bool,
    /// Menus are translucent over a backdrop blur.
    pub menu_translucent: bool,
}

/// A shadcn card (`.cn-card`): rune-kit's `Card` is a different design, so the look is data.
#[derive(Clone, Debug)]
pub struct CardLook {
    pub fill: Color,
    pub ink: Color,
    pub radius: f32,
    pub padding: f32,
    pub gap: f32,
    /// Shadow layers, ending with the 1 point ring.
    pub shadows: Vec<Shadow>,
    pub title: TextStyle,
    pub text: TextStyle,
}

impl Shadcn {
    /// `ic` from the preset's icon library.
    pub fn icon(&self, ic: Ic) -> &'static rune::Icon {
        icon(self.icon_library, ic)
    }
}

/// The kit `preset` describes in one appearance.
pub fn kit(preset: &Preset, dark: bool) -> Kit {
    let style = registry::style(preset.get(Key::Style));
    let c = Colors::of(preset, dark);
    let r = colors::radius(preset);
    let seed = PaletteSeed { bg: c.background, fg: c.foreground, accent: c.primary };
    let mut k = Kit::from_palette_focus(seed, PaletteFocus::Custom(c.ring));
    let fill = |f: Fill, under: Color| match c.by_name(f.var) {
        Some(col) if f.alpha > 0.0 => over(col.alpha(col.a * f.alpha), under),
        _ => under,
    };
    let mode = dark as usize;
    let field = fill(style.input_fill[mode], c.card);

    let p = &mut k.c;
    p.page = c.background;
    p.bg_deep = c.background;
    p.bg_base = field;
    p.bg_button_neutral = c.secondary;
    p.bg_inverse = c.foreground;
    p.bg_contrast = c.primary;
    p.bg_icon_button_contrast = c.primary;
    p.bg_accent = c.primary;
    p.submit_fg = c.primary_foreground;
    p.submit_icon = c.primary_foreground;
    p.submit_highlight = Color::TRANSPARENT;
    p.text_base = c.foreground;
    p.text_strong = c.foreground;
    p.std_text = c.foreground;
    p.text_muted = c.muted_foreground;
    p.text_weak = c.muted_foreground;
    p.text_inverse = c.background;
    p.text_contrast = c.primary_foreground;
    p.text_accent = c.primary;
    p.icon_base = c.foreground;
    p.std_icon_strong = c.foreground;
    p.icon_muted = c.muted_foreground;
    p.std_icon = c.muted_foreground;
    p.icon_inverse = c.background;
    p.icon_contrast = c.primary_foreground;
    p.icon_accent = c.primary;
    p.border_base = c.border;
    p.border_muted = c.border;
    p.border_weak = c.input;
    p.std_border = c.input;
    p.border_focus = c.ring;
    p.border_active = c.primary;
    // `hover:bg-primary/80`: the page showing through a fifth of the fill.
    p.contrast_hover = c.background.alpha(0.2);
    p.contrast_pressed = c.background.alpha(0.3);
    p.surface_base = c.input;
    p.surface_raised = c.popover;
    p.surface_raised_base = c.card;
    p.knob = if dark { c.foreground } else { c.background };
    p.knob_on = if dark { c.primary_foreground } else { c.background };
    p.danger = StateColors {
        bg: over(c.destructive.alpha(if dark { 0.2 } else { 0.1 }), c.card),
        fg: c.destructive,
        border: c.destructive,
        icon: c.destructive,
    };
    k.blend_over = Some(c.background);
    k.ring = None;
    k.radius = Radius { xs: 0.4 * r, sm: 0.6 * r, md: 0.8 * r, lg: r, xl: 1.4 * r };

    let family = |name: &str| font_file(name).map_or(Family::Sans, |f| Family::Named(f.family));
    let body = preset.get(Key::Font);
    let sans = family(body);
    let heading_name = match preset.get(Key::FontHeading) {
        "inherit" => body,
        other => other,
    };
    let mono = match font_file(body) {
        Some(f) if f.kind == FontKind::Mono => sans,
        _ => Family::Mono,
    };
    k.ty = type_scale(style, sans, mono);

    let menu_color = preset.get(Key::MenuColor);
    let menu_inverted = menu_color.starts_with("inverted");
    let menu_translucent = menu_color.ends_with("translucent");
    let menu_c = if menu_inverted && !dark { Colors::of(preset, true) } else { c };
    k.metrics = metrics(&k, style, &c, &menu_c, r, mode, menu_translucent);
    k.elevation = elevation(style, &c);
    k.glyph = glyphs(preset.index(Key::IconLibrary));

    let mut card_shadows = shadows(style.card_shadow);
    card_shadows.push(ring(c.foreground.alpha(0.1)));
    let card = CardLook {
        fill: c.card,
        ink: c.card_foreground,
        radius: style.card_radius.at(r),
        padding: style.card_pad,
        gap: style.card_gap,
        shadows: card_shadows,
        title: text(style.card_title, family(heading_name)),
        text: text(style.card_text, sans),
    };
    let ext = Shadcn {
        preset: *preset,
        dark,
        radius: r,
        colors: c,
        icon_library: preset.index(Key::IconLibrary),
        heading: card.title,
        outline: fill(style.outline_fill[mode], c.card),
        card,
        menu_inverted,
        menu_translucent,
    };
    k.set_ext(ext);
    k
}

/// `top` composited over opaque `base`, in OKLab.
fn over(top: Color, base: Color) -> Color {
    let (t, b) = (top.to_oklab(), base.to_oklab());
    let a = t[3];
    Color::from_oklab([b[0] + (t[0] - b[0]) * a, b[1] + (t[1] - b[1]) * a, b[2] + (t[2] - b[2]) * a, 1.0])
}

fn text(t: Txt, family: Family) -> TextStyle {
    TextStyle::new(t.size, t.weight).lh(t.line).tracking(t.track * t.size).family(family)
}

fn type_scale(s: &Style, sans: Family, mono: Family) -> Type {
    let ui = text(Txt { weight: 400.0, ..s.button_text }, sans);
    let body = text(Txt { weight: 400.0, ..s.card_text }, sans);
    let small = TextStyle::new(12.0, 400.0).lh(16.0).family(sans);
    Type {
        ui,
        ui_medium: TextStyle { weight: s.button_text.weight, ..ui },
        ui_compact: ui.lh(ui.size + 4.0),
        small,
        small_medium: TextStyle { weight: 500.0, ..small },
        body,
        body_medium: TextStyle { weight: 500.0, ..body },
        text_small: body,
        text_small_medium: TextStyle { weight: 500.0, ..body },
        text_xsmall: small,
        text_xsmall_medium: TextStyle { weight: 500.0, ..small },
        mono: TextStyle::new(12.0, 400.0).lh(18.0).family(mono),
    }
}

fn metrics(
    k: &Kit,
    s: &Style,
    c: &Colors,
    menu: &Colors,
    r: f32,
    mode: usize,
    translucent: bool,
) -> rune_kit_core::Metrics {
    let rad = |b: Bx| b.radius.at(r);
    let fill_or = |f: Fill, none: Color| match c.by_name(f.var) {
        Some(col) if f.alpha > 0.0 => col.alpha(col.a * f.alpha),
        _ => none,
    };
    let button = |b: Bx, icon: f32| ButtonMetrics { height: b.h, padding_x: b.px, radius: rad(b), icon };
    let icon_button = |b: Bx, icon: f32| IconButtonMetrics { size: b.h, radius: rad(b), icon };
    let [xs, sm, md, lg] = s.button;
    let xl = Bx { h: lg.h + 4.0, px: lg.px + 4.0, ..lg };
    let [ixs, ism, imd, ilg] = s.icon_button;
    let ixl = Bx { h: ilg.h + 4.0, ..ilg };
    let switch = |[w, h]: [f32; 2]| {
        let inset = s.switch_border;
        SwitchMetrics { track_width: w, track_height: h, knob_width: h - 2.0 * inset, knob_height: h - 2.0 * inset, inset }
    };
    let (sw, ssm) = (switch(s.switch[0]), switch(s.switch[1]));
    let unchecked = fill_or(s.checkbox_fill[mode], Color::TRANSPARENT);
    let borderless = s.checkbox_fill[mode].alpha >= 0.9;
    let line = c.foreground.alpha(0.1);
    let mut m = k.metrics;
    m.button = Some(BySize {
        mini: button(xs, 12.0),
        small: button(sm, 14.0),
        regular: button(md, 16.0),
        large: button(lg, 16.0),
        extra_large: button(xl, 18.0),
    });
    m.icon_button = Some(BySize {
        mini: icon_button(ixs, 12.0),
        small: icon_button(ism, 14.0),
        regular: icon_button(imd, 16.0),
        large: icon_button(ilg, 16.0),
        extra_large: icon_button(ixl, 18.0),
    });
    m.field = Some(FieldMetrics {
        height: s.input.h,
        large_height: s.input.h + 8.0,
        padding_x: s.input.px,
        radius: rad(s.input),
        ..FieldMetrics::kit(k)
    });
    m.text_area = Some(TextAreaMetrics { style: text(s.input_text, k.ty.ui.family), padding: s.textarea.h });
    m.text_area_min_height = Some(64.0);
    m.checkbox = Some(CheckboxColors {
        fill: c.primary,
        border: c.primary,
        mark: c.primary_foreground,
        unchecked_fill: Some(unchecked),
        unchecked_border: Some(if borderless { Color::TRANSPARENT } else { c.input }),
        size: s.checkbox.h,
        radius: rad(s.checkbox),
        border_width: 1.0,
    });
    m.radio_look = Some(RadioLook {
        size: s.radio.h,
        dot_size: (s.radio.h * 0.5).round(),
        sheen: false,
        dot_depth: false,
        border_width: 1.0,
        unchecked_fill: Some(unchecked),
        unchecked_border: Some(if borderless { Color::TRANSPARENT } else { c.input }),
        checked_fill: Some(c.primary),
        checked_border: Some(c.primary),
        dot_fill: Some(c.primary_foreground),
    });
    m.switch = Some(BySize { mini: ssm, small: ssm, regular: sw, large: sw, extra_large: sw });
    m.switch_look = Some(SwitchLook {
        sheen: false,
        knob_depth: false,
        track_border: 0.0,
        track_border_off: Color::TRANSPARENT,
        track_border_on: Color::TRANSPARENT,
    });
    m.badge = Some(BadgeMetrics { height: s.badge.h, padding_x: s.badge.px, radius: rad(s.badge), border_width: 1.0 });
    m.segmented = Some(SegmentedMetrics {
        height: s.tabs.h,
        padding_x: s.tab.px,
        radius: rad(s.tabs),
        inset: s.tabs.px,
        gap: 0.0,
    });
    m.segmented_look = Some(SegmentedLook {
        track_fill: c.muted,
        track_border_width: 0.0,
        track_border_color: Color::TRANSPARENT,
        indicator_fill: if mode == 1 { over(c.input.alpha(c.input.a * 0.3), c.muted) } else { c.background },
        indicator_border_width: if mode == 1 { 1.0 } else { 0.0 },
        indicator_border_color: c.input,
        active_ink: c.foreground,
        inactive_ink: c.foreground.alpha(0.6),
        flat: true,
    });
    m.progress =
        Some(ProgressMetrics { height: s.progress.h, border_width: 0.0, track_radius: rad(s.progress), fill_radius: rad(s.progress) });
    m.accordion = Some(AccordionMetrics {
        radius: rad(s.accordion),
        header_padding_x: s.accordion.px,
        header_padding_y: s.accordion.h,
        ..AccordionMetrics::kit(k)
    });
    m.dialog = Some(DialogMetrics {
        radius: rad(s.dialog),
        padding: s.dialog.px,
        title: Some(text(s.card_title, k.ty.ui.family)),
        fill: Some(c.popover),
        border_width: 1.0,
        border_color: Some(line),
        close_button_size: None,
    });
    let menu_fill = if translucent { menu.popover.alpha(0.7) } else { menu.popover };
    m.menu = Some(MenuMetrics {
        padding: s.menu.px,
        standard_padding: s.menu.px,
        border_width: 1.0,
        border_color: Some(menu.foreground.alpha(0.1)),
        fill: Some(menu_fill),
        selected_fill: Some(if translucent { menu.foreground.alpha(0.1) } else { menu.accent }),
        ..MenuMetrics::kit(k)
    });
    m.popup_row = Some(PopupRowMetrics { height: s.menu_item.h, radius: rad(s.menu_item), selected_fill: Some(menu.accent) });
    m.popover = Some(PopoverMetrics { border_width: 1.0, border_color: Some(line), ..PopoverMetrics::kit(k) });
    m.popup_backdrop = translucent.then_some(PopupBackdrop { sigma: 20.0, fill_alpha: 0.7, fill: Some(menu_fill) });
    m
}

/// Tailwind's `shadow-*` layers (black, as Tailwind 4 draws them).
fn shadows(name: &str) -> Vec<Shadow> {
    let s = |y: f32, blur: f32, spread: f32, a: f32| Shadow {
        y,
        blur,
        spread,
        color: Color::BLACK.alpha(a),
        ..Shadow::default()
    };
    match name {
        "2xs" => vec![s(1.0, 0.0, 0.0, 0.05)],
        "xs" => vec![s(1.0, 2.0, 0.0, 0.05)],
        "sm" => vec![s(1.0, 3.0, 0.0, 0.1), s(1.0, 2.0, -1.0, 0.1)],
        "md" => vec![s(4.0, 6.0, -1.0, 0.1), s(2.0, 4.0, -2.0, 0.1)],
        "lg" => vec![s(10.0, 15.0, -3.0, 0.1), s(4.0, 6.0, -4.0, 0.1)],
        "xl" => vec![s(20.0, 25.0, -5.0, 0.1), s(8.0, 10.0, -6.0, 0.1)],
        "2xl" => vec![s(25.0, 50.0, -12.0, 0.25)],
        _ => vec![],
    }
}

fn ring(color: Color) -> Shadow {
    Shadow { spread: 1.0, color, ..Shadow::default() }
}

fn elevation(s: &Style, c: &Colors) -> Elevation {
    let with_ring = |name: &str| {
        let mut v = shadows(name);
        v.push(ring(c.foreground.alpha(0.1)));
        v
    };
    let mut input = shadows(s.control_shadow);
    input.push(ring(c.input));
    let mut e = Elevation::default();
    e.raised = with_ring(s.card_shadow);
    e.floating = with_ring(s.popover_shadow);
    e.overlay = with_ring(s.dialog_shadow);
    e.button_neutral = shadows(s.control_shadow);
    e.md = with_ring(s.menu_shadow);
    e.knob = if s.switch_border > 1.0 { shadows("sm") } else { vec![] };
    e.with_input(input)
}

fn glyphs(library: usize) -> Glyphs {
    let i = |ic| icon(library, ic);
    Glyphs {
        check: i(Ic::Check),
        check_small: i(Ic::Check),
        chevron_down: i(Ic::ChevronDown),
        chevron_up: i(Ic::ChevronUp),
        caret_right: i(Ic::ChevronRight),
        triangle_down: i(Ic::ChevronDown),
        triangle_right: i(Ic::ChevronRight),
        close: i(Ic::X),
        clear: i(Ic::CircleX),
        copy: i(Ic::Copy),
        search: i(Ic::Search),
        lock: i(Ic::Lock),
        eye: i(Ic::Eye),
        eye_off: i(Ic::EyeOff),
        circle_x: i(Ic::CircleX),
        dash: i(Ic::Minus),
    }
}

#[cfg(test)]
#[path = "kit_tests.rs"]
mod tests;
