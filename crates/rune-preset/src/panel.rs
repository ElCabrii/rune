//! The customizer: shadcn's create-page card with its ten pickers, main menu, footer actions and
//! dialogs, always in the dark chrome kit.

use rune::{Color, El, Family, Tx, col, el, icon as draw, row, text};
use rune_kit_core::{Button, Dialog, Kit, Menu, MenuItem, Placement, TextInput};
use rune_theme_shadcn::fonts::{FontKind, font_file};
use rune_theme_shadcn::icons::{Ic, icon};
use rune_theme_shadcn::{BASE_COLORS, Colors, FIELDS, Key, Preset, Shadcn, Variant, button_skin, title};

use crate::app::{Open, State, themes_for};
use crate::fonts::Status;

const WIDTH: f32 = 192.0;
/// The chrome draws its own icons from Lucide, whatever the preset picks.
const LUCIDE: usize = 0;

fn ext(k: &Kit) -> &Shadcn {
    k.ext_override::<Shadcn>().expect("chrome is a shadcn kit")
}

fn button(k: &Kit, label: impl Into<String>, variant: Variant) -> Button {
    Button::new(label).skin(button_skin(k, variant))
}

pub(crate) fn view(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let c = &ext(k).colors;
    let line = || el().h(1.0).w_full().fill(c.border);
    let group = |keys: &[Key], layer: &mut Vec<El>| {
        col().w_full().gap(8.0).children(keys.iter().map(|key| picker(s, k, *key, layer)).collect::<Vec<_>>())
    };
    let pickers = col()
        .key("pickers")
        .w_full()
        .grow(1.0)
        .scroll(rune::ScrollSpec::default())
        .padding(12.0)
        .gap(12.0)
        .child(group(&[Key::Style], layer))
        .child(line())
        .child(group(&[Key::BaseColor, Key::Theme, Key::ChartColor], layer))
        .child(line())
        .child(group(&[Key::FontHeading, Key::Font], layer))
        .child(line())
        .child(group(&[Key::IconLibrary, Key::Radius], layer))
        .child(line())
        .child(group(&[Key::MenuColor, Key::MenuAccent], layer));
    let code = s.preset.encode();
    let copy = button(k, if s.copied { "Copied".to_owned() } else { format!("--preset {code}") }, Variant::Outline)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            tx.copy(format!("--preset {}", s.preset.encode()));
            s.copied = true;
        })
        .build(k)
        .key("copy-code")
        .w_full();
    let footer = col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .child(copy)
        .child(button(k, "Open Preset", Variant::Outline).on_press(|s: &mut State| s.toggle(Open::OpenPreset)).build(k).w_full())
        .child(button(k, "Shuffle", Variant::Outline).on_press(|s: &mut State| s.shuffle()).build(k).w_full())
        .child(el().h(4.0))
        .child(button(k, "Use in Rune", Variant::Default).on_press(|s: &mut State| s.toggle(Open::Code)).build(k).w_full());
    dialogs(s, k, layer);
    k.elevate(
        col()
            .key("customizer")
            .w(WIDTH)
            .h_full()
            .radius(16.0)
            .clip_rounded(16.0)
            .fill(c.card)
            .child(col().w_full().padding(12.0).child(main_menu(s, k, layer)))
            .child(line())
            .child(pickers)
            .child(line())
            .child(footer),
        &k.elevation.overlay,
    )
}

/// One picker: the card showing the field's value, a lock, and its menu of options.
fn picker(s: &State, k: &Kit, key: Key, layer: &mut Vec<El>) -> El {
    let ext = ext(k);
    let c = &ext.colors;
    let p = s.preset;
    let open = s.open == Open::Picker(key);
    let label = match key {
        Key::FontHeading => "Heading",
        Key::IconLibrary => "Icon Library",
        Key::BaseColor => "Base Color",
        Key::ChartColor => "Chart Color",
        Key::MenuColor => "Menu",
        Key::MenuAccent => "Menu Accent",
        Key::Font => "Font",
        Key::Radius => "Radius",
        Key::Style => "Style",
        Key::Theme => "Theme",
    };
    let value = match (key, p.get(key)) {
        (Key::FontHeading, "inherit") => title(Key::Font, p.get(Key::Font)),
        (key, v) => title(key, v),
    };
    let status = match key {
        Key::Font | Key::FontHeading => s.fonts.status(match p.get(key) {
            "inherit" => p.get(Key::Font),
            v => v,
        }),
        _ => Status::Ready,
    };
    let mut trigger = row()
        .key(format!("pick-{key:?}"))
        .w_full()
        .px(10.0)
        .py(8.0)
        .radius(8.0)
        .center_y()
        .border(1.0, c.foreground.alpha(0.1))
        .hover(c.muted)
        .role("button")
        .label(format!("{label}: {value}"))
        .focusable(true)
        .on_press(move |s: &mut State| s.toggle(Open::Picker(key)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .mr(20.0)
                .child(text(label).font(k.ty.small).color(c.muted_foreground))
                .child(text(value).font(k.ty.ui_medium).color(c.foreground).truncate()),
        )
        .child(hint(s, k, key));
    if open {
        trigger = trigger.fill(c.muted);
    }
    if let Status::Failed(e) = &status {
        trigger = trigger.help(e.clone());
    }
    let locked = s.locks[key as usize];
    let show_lock = locked || s.hot == Some(key);
    let lock = el()
        .key(format!("lock-{key:?}"))
        .size(16.0, 16.0)
        .center()
        .role("button")
        .label(if locked { "Unlock" } else { "Lock" })
        .on_press(move |s: &mut State| s.toggle_lock(key))
        .opacity(if show_lock { 1.0 } else { 0.0 })
        .child(draw(icon(LUCIDE, if locked { Ic::Lock } else { Ic::LockOpen }), 14.0).color(c.foreground))
        .pin(None, Some(18.0), Some(34.0), None);
    let mut menu = Menu::new(format!("menu-{key:?}"))
        .trigger(trigger)
        .placement(Placement::RightStart)
        .gutter(20.0)
        .min_width(208.0)
        .max_width(208.0)
        .open(open)
        .on_close(|s: &mut State| s.close());
    menu = options(menu, s, key);
    let built = menu.build(k, layer).w_full();
    let loading = (status == Status::Loading).then(|| text("Loading…").font(k.ty.small).color(c.muted_foreground));
    el().key(format!("picker-{key:?}"))
        .w_full()
        .on_hover_change(move |s: &mut State, on, _| {
            if on {
                s.hot = Some(key);
            } else if s.hot == Some(key) {
                s.hot = None;
            }
        })
        .child(built)
        .child(lock)
        .children(loading.map(|l| l.pin(None, None, Some(10.0), Some(-14.0))))
}

/// The small preview at a picker's right edge.
fn hint(s: &State, k: &Kit, key: Key) -> El {
    let c = &ext(k).colors;
    let p = s.preset;
    let dot = |color: Color| el().size(16.0, 16.0).radius(8.0).fill(color);
    match key {
        Key::Style => {
            let style = rune_theme_shadcn::kit(&Preset::FIRST.with(Key::Style, p.index(Key::Style)), true);
            let r = style.metrics.button.map_or(4.0, |b| b.regular.radius).min(5.0);
            el().size(16.0, 10.0).radius(r).border(1.5, c.foreground)
        }
        Key::BaseColor | Key::Theme | Key::ChartColor => dot(swatch(p, key, p.index(key))),
        Key::Font | Key::FontHeading => {
            let name = match p.get(key) {
                "inherit" => p.get(Key::Font),
                v => v,
            };
            let family = font_file(name).map_or(Family::Sans, |f| Family::Named(f.family));
            text("Aa").font(rune::TextStyle::new(16.0, 500.0).family(family)).color(c.foreground)
        }
        Key::IconLibrary => draw(icon(p.index(key), Ic::Settings), 16.0).color(c.foreground),
        Key::Radius => {
            let r = rune_theme_shadcn::radius(&p).min(12.0);
            el().size(12.0, 12.0).radius(r).border(1.5, c.foreground)
        }
        Key::MenuColor => draw(icon(LUCIDE, Ic::Menu), 16.0).color(c.foreground),
        Key::MenuAccent => draw(icon(LUCIDE, Ic::Paintbrush), 16.0).color(c.foreground),
    }
}

/// The colour a base colour, theme or chart colour option shows: shadcn's dot is the dark
/// theme's primary, or muted foreground for neutrals.
fn swatch(p: Preset, key: Key, i: usize) -> Color {
    let name = FIELDS[key as usize].values[i];
    let with = Preset::FIRST.with(Key::BaseColor, p.index(Key::BaseColor)).with(Key::Theme, 0);
    let mut probe = with;
    probe.set_name(Key::Theme, name);
    probe.set_name(Key::ChartColor, name);
    let colors = Colors::of(&probe, true);
    if BASE_COLORS.contains(&name) && key != Key::ChartColor {
        colors.muted_foreground
    } else if key == Key::ChartColor {
        colors.chart[2]
    } else {
        colors.primary
    }
}

/// The options of `key` as menu items: choosing one picks it, resting on one previews it.
fn options(mut menu: Menu, s: &State, key: Key) -> Menu {
    let p = s.preset;
    let item = |label: String, i: usize| {
        MenuItem::new(label)
            .radio(p.index(key) == i)
            .on_select(move |s: &mut State| s.pick(key, i))
            .on_hover(move |s: &mut State, on, _| {
                if on {
                    s.preview(key, i);
                }
            })
    };
    let values = FIELDS[key as usize].values;
    match key {
        Key::BaseColor => {
            for (i, v) in values.iter().enumerate().filter(|(_, v)| **v != "gray") {
                menu = menu.item(item(title(key, v), i));
            }
        }
        Key::Theme | Key::ChartColor => {
            // The base colour itself, then every coloured theme.
            let base = p.get(Key::BaseColor);
            let mut list: Vec<_> = themes_for(base).collect();
            list.sort_by_key(|(_, v)| *v != base);
            for (n, (i, v)) in list.into_iter().enumerate() {
                if n == 1 {
                    menu = menu.separator();
                }
                menu = menu.item(item(title(key, v), i));
            }
        }
        Key::Font | Key::FontHeading => {
            if key == Key::FontHeading {
                menu = menu.item(item("Inherit".into(), 0)).separator();
            }
            let offset = usize::from(key == Key::FontHeading);
            for (kind, label) in [(FontKind::Sans, "Sans"), (FontKind::Serif, "Serif"), (FontKind::Mono, "Mono")] {
                menu = menu.group_label(label);
                for (i, f) in rune_theme_shadcn::fonts::FONT_FILES.iter().enumerate().filter(|(_, f)| f.kind == kind) {
                    menu = menu.item(item(f.title.into(), i + offset));
                }
            }
        }
        Key::Radius => {
            menu = menu.item(item("Default".into(), 0)).separator();
            for (i, v) in values.iter().enumerate().skip(1) {
                menu = menu.item(item(title(key, v), i));
            }
        }
        Key::MenuColor => {
            // Two choices in one field: colour (default, inverted) and surface (solid, translucent).
            let i = p.index(key);
            let (inverted, translucent) = (i == 1 || i == 3, i >= 2);
            let set = move |inverted: bool, translucent: bool| [[0, 2], [1, 3]][inverted as usize][translucent as usize];
            let choice = |label: &str, on: bool, j: usize| {
                MenuItem::new(label)
                    .radio(on)
                    .on_select(move |s: &mut State| s.pick(Key::MenuColor, j))
                    .on_hover(move |s: &mut State, hovered, _| {
                        if hovered {
                            s.preview(Key::MenuColor, j);
                        }
                    })
            };
            menu = menu
                .group_label("Color")
                .item(choice("Default", !inverted, set(false, translucent)))
                .item(choice("Inverted", inverted, set(true, translucent)))
                .separator()
                .group_label("Appearance")
                .item(choice("Solid", !translucent, set(inverted, false)))
                .item(choice("Translucent", translucent, set(inverted, true)));
        }
        _ => {
            for (i, v) in values.iter().enumerate() {
                menu = menu.item(item(title(key, v), i));
            }
        }
    }
    menu
}

fn main_menu(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let c = &ext(k).colors;
    let open = s.open == Open::Menu;
    let trigger = row()
        .key("main-menu")
        .w_full()
        .h(36.0)
        .px(10.0)
        .radius(8.0)
        .center_y()
        .border(1.0, c.foreground.alpha(0.1))
        .hover(c.muted)
        .role("button")
        .label("Menu")
        .focusable(true)
        .on_press(|s: &mut State| s.toggle(Open::Menu))
        .child(text("Menu").font(k.ty.ui_medium).color(c.foreground).grow(1.0))
        .child(draw(icon(LUCIDE, Ic::Menu), 16.0).color(c.foreground));
    let item = |label: &str, shortcut: &str| MenuItem::new(label).shortcut(shortcut);
    let cmd = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl+" };
    let built = Menu::new("main-menu-list")
        .trigger(trigger)
        .placement(Placement::RightStart)
        .gutter(20.0)
        .min_width(208.0)
        .open(open)
        .on_close(|s: &mut State| s.close())
        .item(MenuItem::new("Preview 01").radio(s.page == 0).on_select(|s: &mut State| { s.page = 0; s.close(); }))
        .item(MenuItem::new("Preview 02").radio(s.page == 1).on_select(|s: &mut State| { s.page = 1; s.close(); }))
        .separator()
        .item(item("Open Preset…", "O").on_select(|s: &mut State| s.toggle(Open::OpenPreset)))
        .item(item("Shuffle", "R").on_select(|s: &mut State| s.shuffle()))
        .item(item("Light/Dark", "D").on_select(|s: &mut State| s.dark = !s.dark))
        .separator()
        .item(item("Undo", &format!("{cmd}Z")).aria_disabled(!s.can_undo()).on_select(|s: &mut State| s.undo()))
        .item(item("Redo", &format!("{cmd}Shift+Z")).aria_disabled(!s.can_redo()).on_select(|s: &mut State| s.redo()))
        .separator()
        .item(item("Reset", "⇧R").on_select(|s: &mut State| s.open = Open::Reset))
        .build(k, layer);
    built.w_full()
}

fn dialogs(s: &State, k: &Kit, layer: &mut Vec<El>) {
    let c = &ext(k).colors;
    // rune-kit dialogs leave their body's padding to the caller.
    let pad = k.metrics.dialog.map_or(16.0, |d| d.padding);
    let body = |e: El| col().w_full().px(pad).child(e);
    let actions = |cancel: El, ok: El| row().w_full().px(pad).pb(pad).gap(8.0).justify_end().child(cancel).child(ok);
    let cancel = || button(k, "Cancel", Variant::Outline).on_press(|s: &mut State| s.close()).build(k);
    let field = TextInput::new(&s.input)
        .width(None)
        .placeholder("b2D0wqNxT or --preset b2D0wqNxT")
        .invalid(s.input_bad)
        .on_edit(|s: &mut State| &mut s.input)
        .on_change(|s: &mut State, _| s.input_bad = false)
        .build(k)
        .key("preset-input");
    let error = s.input_bad.then(|| text("That isn't a preset code.").font(k.ty.small).color(c.destructive));
    Dialog::new("open-preset", "Open Preset")
        .description("Paste a preset code to load a saved configuration.")
        .width(384.0)
        .fit()
        .open(s.open == Open::OpenPreset)
        .on_close(|s: &mut State| s.close())
        .child(body(col().w_full().gap(8.0).child(field).children(error)))
        .child(actions(cancel(), button(k, "Open", Variant::Default).on_press(|s: &mut State| s.open_preset()).build(k)))
        .build(k, layer);

    let code = s.preset.encode();
    let snippet = format!(
        "// Cargo.toml: rune-theme-shadcn (themes/shadcn in this repository)\n\
         let preset = rune_theme_shadcn::Preset::decode(\"{code}\").unwrap();\n\
         cx.with_kit(&rune_theme_shadcn::theme(preset), |cx| view(s, cx))"
    );
    let fonts = font_note(s.preset);
    let block = col()
        .w_full()
        .padding(12.0)
        .radius(8.0)
        .fill(c.muted)
        .child(text(snippet.clone()).font(k.ty.mono).color(c.foreground).wrap().selectable(true));
    Dialog::new("use-in-rune", "Use in Rune")
        .description(format!("Build this preset's kit from its code. Reopen it here with `rune preset {code}`."))
        .width(560.0)
        .fit()
        .open(s.open == Open::Code)
        .on_close(|s: &mut State| s.close())
        .child(body(col().w_full().gap(12.0).child(block).child(text(fonts).font(k.ty.small).color(c.muted_foreground).wrap())))
        .child(actions(
            button(k, "Close", Variant::Outline).on_press(|s: &mut State| s.close()).build(k),
            button(k, "Copy Code", Variant::Default)
                .on_press(move |_: &mut State, tx: &mut Tx| tx.copy(snippet.clone()))
                .build(k),
        ))
        .build(k, layer);

    Dialog::new("reset", "Reset to defaults?")
        .description("Every option goes back to shadcn's defaults and every lock opens.")
        .width(384.0)
        .fit()
        .open(s.open == Open::Reset)
        .on_close(|s: &mut State| s.close())
        .child(actions(cancel(), button(k, "Reset", Variant::Destructive).on_press(|s: &mut State| s.reset()).build(k)))
        .build(k, layer);
}

/// Which font files the app must register, and where they come from.
fn font_note(p: Preset) -> String {
    let mut names = vec![p.get(Key::Font)];
    if p.get(Key::FontHeading) != "inherit" && p.get(Key::FontHeading) != p.get(Key::Font) {
        names.push(p.get(Key::FontHeading));
    }
    let files: Vec<String> = names
        .iter()
        .filter_map(|n| font_file(n))
        .map(|f| format!("{} ({}, Google Fonts)", f.title, f.license))
        .collect();
    format!(
        "Fonts are named, not bundled: register {} with Tx::add_font or AppSpec::fonts; rune_theme_shadcn::fonts lists each file's pinned URL and SHA-256.",
        files.join(" and ")
    )
}

/// The 01 / 02 switch floating over the preview's bottom-right corner.
pub(crate) fn switcher(s: &State, k: &Kit) -> El {
    let c = &ext(k).colors;
    let tab = |label: &'static str, page: usize| {
        let active = s.page == page;
        row()
            .key(format!("page-{label}"))
            .h(28.0)
            .min_w(32.0)
            .px(10.0)
            .radius(8.0)
            .center()
            .fill(if active { c.accent } else { Color::TRANSPARENT })
            .hover(c.muted)
            .role("tab")
            .label(format!("Preview {label}"))
            .on_press(move |s: &mut State| s.page = page)
            .child(text(label).font(k.ty.small_medium).color(if active { c.accent_foreground } else { c.muted_foreground }))
    };
    k.elevate(
        row().key("switcher").padding(4.0).gap(4.0).radius(12.0).fill(c.card.alpha(0.9)).child(tab("01", 0)).child(tab("02", 1)),
        &k.elevation.overlay,
    )
    .pin(None, None, Some(12.0), Some(12.0))
}
