use rune::{Env, Key as KeyCode, KeyEvent, Mods, Runtime};
use rune_theme_shadcn::{FIELDS, Key, Preset, STYLES};

use crate::app::{DEFAULT, Open, State, handle_key, view, with_option};

fn state() -> State {
    State::new(Preset::decode(DEFAULT).unwrap())
}

#[test]
fn picking_is_one_undoable_step_and_hover_only_previews() {
    let mut s = state();
    s.preview(Key::Theme, 5);
    assert_eq!(s.shown().get(Key::Theme), "blue", "the hovered option shows");
    assert_eq!(s.preset.get(Key::Theme), "neutral", "but isn't chosen");
    s.pick(Key::Theme, 5);
    assert_eq!((s.preset.get(Key::Theme), s.hover), ("blue", None));
    s.undo();
    assert_eq!(s.preset.get(Key::Theme), "neutral");
    s.redo();
    assert_eq!(s.preset.get(Key::Theme), "blue");
}

#[test]
fn shuffle_keeps_locked_fields() {
    let mut s = state();
    s.toggle_lock(Key::Style);
    s.toggle_lock(Key::Font);
    for _ in 0..20 {
        s.shuffle();
        assert_eq!(s.preset.get(Key::Style), "rhea");
        assert_eq!(s.preset.get(Key::Font), "inter");
    }
}

#[test]
fn a_base_colour_carries_a_theme_that_named_the_old_one() {
    let p = Preset::decode(DEFAULT).unwrap();
    let stone = FIELDS[Key::BaseColor as usize].values.iter().position(|v| *v == "stone").unwrap();
    let moved = with_option(p, Key::BaseColor, stone);
    assert_eq!((moved.get(Key::Theme), moved.get(Key::ChartColor)), ("stone", "stone"));
    let blue = p.with(Key::Theme, 5);
    assert_eq!(with_option(blue, Key::BaseColor, stone).get(Key::Theme), "blue", "a coloured theme stays");
}

#[test]
fn open_preset_takes_pasted_codes_and_flags_the_rest() {
    let mut s = state();
    s.input = rune::TextEdit::new("--preset buHOvz6");
    s.open = Open::OpenPreset;
    s.open_preset();
    assert_eq!(s.preset.encode(), "buHOvz6");
    assert_eq!(s.open, Open::Nothing);
    s.input = rune::TextEdit::new("hello");
    s.open_preset();
    assert!(s.input_bad);
    assert_eq!(s.preset.encode(), "buHOvz6");
}

#[test]
fn every_style_draws_both_pages_in_both_appearances() {
    for (i, style) in STYLES.iter().enumerate() {
        for dark in [false, true] {
            for page in [0, 1] {
                let mut s = state();
                s.preset = s.preset.with(Key::Style, i).with(Key::IconLibrary, i % 5);
                s.dark = dark;
                s.page = page;
                s.open = Open::Picker(Key::Font);
                let env = Env { system_dark: dark, scale: 1.0 };
                let mut rt = Runtime::new(s, view, (1440.0, 900.0), env);
                rt.frame(0.0);
                assert!(rt.find("customizer").is_some(), "{style} dark={dark} page={page}");
            }
        }
    }
}

#[test]
fn shortcuts_shuffle_toggle_dark_and_undo() {
    let mut s = state();
    let key = |t: &str| KeyEvent { key: KeyCode::Text(t.into()), mods: Mods::default() };
    let before = s.preset;
    handle_key(&mut s, &key("d"));
    assert!(s.dark);
    handle_key(&mut s, &key("r"));
    assert_ne!(s.preset, before);
    let undo = KeyEvent { key: KeyCode::Command('z'), mods: Mods { cmd: true, ..Mods::default() } };
    handle_key(&mut s, &undo);
    assert_eq!(s.preset, before);
}

/// Downloads one font from its pinned URL and checks it (network; `cargo test -p rune-preset --
/// --ignored`).
#[test]
#[ignore]
fn downloads_and_verifies_a_font() {
    let file = rune_theme_shadcn::fonts::font_file("figtree").unwrap();
    let bytes = crate::fonts::load(file).expect("downloads");
    assert_eq!(bytes.len() as u64, file.bytes);
}
