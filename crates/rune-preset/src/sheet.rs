//! Preview 02: shadcn's design-system sheet (`blocks/preview`): the style and font, colour
//! swatches, a type specimen, the icon set and every control.

use rune::{Color, El, TextStyle, col, el, icon as draw, row, text};
use rune_kit_core::{Badge, Checkbox, Kit, RadioGroup, RadioItem, Slider, Switch, TextArea, TextInput};
use rune_theme_shadcn::icons::Ic;
use rune_theme_shadcn::{Key, Variant, title};

use crate::app::State;
use crate::preview::{button, card, ext, inner_radius, muted, strong};

pub(crate) fn page(s: &State, k: &Kit, _layer: &mut Vec<El>) -> El {
    let column = |cards: Vec<El>| col().w(380.0).gap(40.0).children(cards);
    row()
        .key("preview-02")
        .padding(40.0)
        .gap(40.0)
        .items_start()
        .child(column(vec![style_overview(k), typography(k)]))
        .child(column(vec![icon_grid(k), ui_elements(s, k)]))
        .child(column(vec![environment(k)]))
}

fn style_overview(k: &Kit) -> El {
    let x = ext(k);
    let c = &x.colors;
    let p = x.preset;
    let swatch = |name: &str, color: Color| {
        col()
            .w(52.0)
            .gap(6.0)
            .child(el().size(52.0, 52.0).radius(inner_radius(k)).fill(color).border(1.0, c.border))
            .child(text(format!("--{name}")).font(TextStyle { size: 10.0, line_height: 14.0, ..k.ty.mono }).color(c.muted_foreground).truncate())
    };
    let first = [("background", c.background), ("foreground", c.foreground), ("primary", c.primary), ("secondary", c.secondary), ("muted", c.muted), ("accent", c.accent)];
    let second = [("border", c.border), ("chart-1", c.chart[0]), ("chart-2", c.chart[1]), ("chart-3", c.chart[2]), ("chart-4", c.chart[3]), ("chart-5", c.chart[4])];
    let heading = format!("{} - {}", title(Key::Style, p.get(Key::Style)), title(Key::Font, p.get(Key::Font)));
    let body = col()
        .w_full()
        .gap(20.0)
        .child(text(heading).font(TextStyle { size: 24.0, line_height: 30.0, ..x.heading }).color(c.foreground))
        .child(muted(k, "Designers love packing quirky glyphs into test phrases. This is a preview of the typography styles."))
        .child(row().w_full().justify_between().children(first.map(|(n, c)| swatch(n, c))))
        .child(row().w_full().justify_between().children(second.map(|(n, c)| swatch(n, c))));
    card(k, "style-overview", None, None, body, None)
}

fn typography(k: &Kit) -> El {
    let x = ext(k);
    let p = x.preset;
    let heading_name = match p.get(Key::FontHeading) {
        "inherit" => "Inherit".to_owned(),
        h => title(Key::FontHeading, h),
    };
    let body = col()
        .w_full()
        .gap(12.0)
        .child(muted(k, format!("{} - {}", heading_name, title(Key::Font, p.get(Key::Font))).to_uppercase()))
        .child(text("Designing with rhythm and hierarchy.").font(TextStyle { size: 30.0, line_height: 36.0, weight: 600.0, ..x.heading }).color(x.colors.foreground).wrap())
        .child(muted(k, "A strong body style keeps long-form content readable and balances the visual weight of headings."))
        .child(muted(k, "Thoughtful spacing and cadence help paragraphs scan quickly without feeling dense."))
        .child(el().h(4.0))
        .child(button(k, "Share Feedback", Variant::Outline).build(k).w_full());
    card(k, "typography", None, None, body, None)
}

const ICONS: [Ic; 16] = [
    Ic::Copy, Ic::CircleAlert, Ic::Trash, Ic::Share, Ic::ShoppingBag, Ic::MoreHorizontal, Ic::Loader2, Ic::Plus,
    Ic::Minus, Ic::ArrowLeft, Ic::ArrowRight, Ic::Check, Ic::ChevronDown, Ic::ChevronRight, Ic::Search, Ic::Settings,
];

fn icon_grid(k: &Kit) -> El {
    let x = ext(k);
    let cell = |ic: Ic| {
        let side = k.metrics.icon_button.map_or(32.0, |b| b.regular.size);
        let radius = k.metrics.icon_button.map_or(6.0, |b| b.regular.radius);
        el().size(side, side)
            .radius(radius)
            .center()
            .border(1.0, x.colors.border)
            .hover(x.colors.muted)
            .child(draw(x.icon(ic), 16.0).color(x.colors.foreground))
    };
    let line = |icons: &[Ic]| row().w_full().justify_between().children(icons.iter().map(|ic| cell(*ic)).collect::<Vec<_>>());
    card(k, "icons", None, None, col().w_full().gap(12.0).child(line(&ICONS[..8])).child(line(&ICONS[8..])), None)
}

fn ui_elements(s: &State, k: &Kit) -> El {
    let x = ext(k);
    let c = &x.colors;
    let buttons = row()
        .gap(8.0)
        .child(button(k, "Button", Variant::Default).build(k))
        .child(button(k, "Secondary", Variant::Secondary).build(k))
        .child(button(k, "Outline", Variant::Outline).build(k))
        .child(button(k, "Ghost", Variant::Ghost).build(k));
    let item = row()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .center_y()
        .radius(inner_radius(k))
        .border(1.0, c.border)
        .child(col().grow(1.0).child(strong(k, "Two-factor authentication")).child(muted(k, "Verify via email or phone number.")))
        .child(button(k, "Enable", Variant::Secondary).control_size(rune_kit_core::ControlSize::Small).build(k));
    let slider = Slider::new("sheet-slider", 60.0).range(0.0..=100.0).label("Volume").hide_label().fill().build(k);
    let search = TextInput::new(&s.demo.search)
        .width(None)
        .placeholder("Name")
        .on_edit(|s: &mut State| &mut s.demo.search)
        .build(k)
        .key("sheet-name");
    let message = TextArea::new(&s.demo.notes).width(None).placeholder("Message").on_edit(|s: &mut State| &mut s.demo.notes).build(k).key("sheet-message");
    let badges = row()
        .gap(6.0)
        .center_y()
        .child(Badge::new("Badge").colors(c.primary, c.primary_foreground, None).build(k))
        .child(Badge::new("Secondary").colors(c.secondary, c.secondary_foreground, None).build(k))
        .child(Badge::new("Outline").colors(Color::TRANSPARENT, c.foreground, Some(c.border)).build(k))
        .child(el().grow(1.0))
        .child(
            RadioGroup::new()
                .label("Choice")
                .hide_label()
                .horizontal()
                .item(RadioItem::new("A", s.demo.radio == 0).hide_label().on_select(|s: &mut State| s.demo.radio = 0))
                .item(RadioItem::new("B", s.demo.radio == 1).hide_label().on_select(|s: &mut State| s.demo.radio = 1))
                .build(k),
        )
        .child(Checkbox::new(s.demo.agree).label("Agree").hide_label().on_toggle(|s: &mut State| s.demo.agree = !s.demo.agree).build(k));
    let last = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(button(k, "Alert Dialog", Variant::Outline).build(k))
        .child(button(k, "Button Group", Variant::Outline).build(k))
        .child(el().grow(1.0))
        .child(Switch::new(s.demo.toggle).label("Toggle").hide_label().on_toggle(|s: &mut State| s.demo.toggle = !s.demo.toggle).build(k));
    let body = col().w_full().gap(16.0).child(buttons).child(item).child(slider).child(search).child(message).child(badges).child(last);
    card(k, "ui-elements", None, None, body, None)
}

fn environment(k: &Kit) -> El {
    let x = ext(k);
    let rows = [("DATABASE_URL", ""), ("NEXT_PUBLIC_API", "https://api.example.com"), ("STRIPE_SECRET", "")];
    let mono = TextStyle { size: 12.0, line_height: 16.0, ..k.ty.mono };
    let field = |name: &str, value: &str| {
        row()
            .w_full()
            .h(32.0)
            .px(10.0)
            .gap(12.0)
            .center_y()
            .radius(k.metrics.field.map_or(6.0, |f| f.radius))
            .border(1.0, x.colors.input)
            .child(text(name.to_owned()).font(TextStyle { weight: 600.0, ..mono }).color(x.colors.foreground).grow(1.0))
            .child(text(if value.is_empty() { "••••••••".to_owned() } else { value.to_owned() }).font(mono).color(x.colors.muted_foreground).truncate())
    };
    let body = col()
        .w_full()
        .gap(8.0)
        .children(rows.map(|(n, v)| field(n, v)))
        .child(el().h(4.0))
        .child(row().child(button(k, "Edit", Variant::Outline).control_size(rune_kit_core::ControlSize::Small).build(k)));
    card(k, "environment", Some(("Environment Variables", "Production · 8 variables")), None, body, None)
}
