//! State, actions, shortcuts and the window: the customizer on the left, the preview on the right.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

use rune::{AppSpec, Cx, El, Key as KeyCode, KeyEvent, TextEdit, Tx, col, el, row};
use rune_kit_core::Kit;
use rune_theme_shadcn::{FIELDS, Key, Preset, kit};

use crate::fonts::Fonts;
use crate::{panel, preview, sheet};

/// shadcn's starting point (`DEFAULT_CONFIG`): Rhea, neutral, Inter, Lucide.
pub(crate) const DEFAULT: &str = "b27GcrRo";

/// Shuffle draws from shadcn's curated presets (`SHUFFLE_PRESETS`), keeping locked fields.
const SHUFFLE: [&str; 25] = [
    "b6sUj34d9", "b2tqYzpa88", "b1W4tDrk", "b1aIuQ2XC", "b7jsW1RxJ5", "b870VEw0in", "b3Zheoix4U", "b1x9M2c4aI",
    "b1W7jDEW", "b51GFh7y6", "b2fms620zo", "b1Q5GC", "buKEvLs", "b5rR41Mtnc", "b6tOz2I0x", "b2hNTREGRN", "bdIJ7Sq",
    "b6TqMNb5Wb", "bJIirQ", "b4aRK5K0fb", "b5HCiD38LI", "bdHjvCi", "b7QDHijUjj", "b4ZVZIPi9h", "b1W4bcno",
];

/// What is open over the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Open {
    Nothing,
    Picker(Key),
    Menu,
    OpenPreset,
    Code,
    Reset,
    /// A menu inside the preview (`"currency"`, `"order"`).
    Demo(&'static str),
}

/// The preview's own widgets.
pub(crate) struct Demo {
    pub(crate) payout: f32,
    pub(crate) notes: TextEdit,
    pub(crate) currency: usize,
    pub(crate) public_stats: bool,
    pub(crate) email: bool,
    pub(crate) island: bool,
    pub(crate) scene: usize,
    pub(crate) lights: [f32; 4],
    pub(crate) faq_tab: usize,
    pub(crate) faq_open: usize,
    pub(crate) search: TextEdit,
    pub(crate) agree: bool,
    pub(crate) radio: usize,
    pub(crate) toggle: bool,
}

pub(crate) struct State {
    pub(crate) preset: Preset,
    /// The option under the pointer in an open picker, shown until the pointer leaves.
    pub(crate) hover: Option<Preset>,
    pub(crate) open: Open,
    pub(crate) locks: [bool; 10],
    pub(crate) hot: Option<Key>,
    back: Vec<Preset>,
    forward: Vec<Preset>,
    pub(crate) dark: bool,
    pub(crate) page: usize,
    pub(crate) input: TextEdit,
    pub(crate) input_bad: bool,
    pub(crate) copied: bool,
    pub(crate) fonts: Fonts,
    seed: u64,
    pub(crate) demo: Demo,
    kits: RefCell<Vec<((Preset, bool), Rc<Kit>)>>,
}

impl State {
    pub(crate) fn new(preset: Preset) -> State {
        let mut s = State {
            preset,
            hover: None,
            open: Open::Nothing,
            locks: [false; 10],
            hot: None,
            back: vec![],
            forward: vec![],
            dark: false,
            page: 0,
            input: TextEdit::new(""),
            input_bad: false,
            copied: false,
            fonts: Fonts::default(),
            seed: 0x9E37_79B9_7F4A_7C15,
            demo: Demo {
                payout: 2500.0,
                notes: TextEdit::new(""),
                currency: 0,
                public_stats: true,
                email: true,
                island: true,
                scene: 0,
                lights: [90.0, 70.0, 30.0, 0.0],
                faq_tab: 0,
                faq_open: 0,
                search: TextEdit::new(""),
                agree: true,
                radio: 0,
                toggle: true,
            },
            kits: RefCell::new(vec![]),
        };
        s.want_fonts(preset);
        s
    }

    /// The preset on screen: the hovered option's, else the chosen one.
    pub(crate) fn shown(&self) -> Preset {
        self.hover.unwrap_or(self.preset)
    }

    /// The kit for `preset` in the window's appearance, built once and kept for the last few.
    pub(crate) fn kit(&self, preset: Preset, dark: bool) -> Rc<Kit> {
        let mut kits = self.kits.borrow_mut();
        if let Some(i) = kits.iter().position(|(k, _)| *k == (preset, dark)) {
            return kits[i].1.clone();
        }
        let built = Rc::new(kit(&preset, dark));
        kits.insert(0, ((preset, dark), built.clone()));
        kits.truncate(6);
        built
    }

    fn want_fonts(&mut self, p: Preset) {
        self.fonts.want(p.get(Key::Font));
        self.fonts.want(p.get(Key::FontHeading));
    }

    /// Makes `p` the preset, as one undoable step.
    pub(crate) fn set(&mut self, p: Preset) {
        self.hover = None;
        if p == self.preset {
            return;
        }
        self.back.push(self.preset);
        self.forward.clear();
        self.preset = p;
        self.copied = false;
        self.want_fonts(p);
    }

    /// Picks option `i` of `key`. A base colour also moves a theme and chart colour that were on
    /// the old base colour, as shadcn's picker does.
    pub(crate) fn pick(&mut self, key: Key, i: usize) {
        self.set(with_option(self.preset, key, i));
    }

    /// Shows option `i` of `key` while the pointer rests on it.
    pub(crate) fn preview(&mut self, key: Key, i: usize) {
        let p = with_option(self.preset, key, i);
        self.hover = (p != self.preset).then_some(p);
        self.want_fonts(p);
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.back.is_empty()
    }

    pub(crate) fn can_redo(&self) -> bool {
        !self.forward.is_empty()
    }

    pub(crate) fn undo(&mut self) {
        if let Some(p) = self.back.pop() {
            self.forward.push(self.preset);
            self.preset = p;
            self.want_fonts(p);
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some(p) = self.forward.pop() {
            self.back.push(self.preset);
            self.preset = p;
            self.want_fonts(p);
        }
    }

    pub(crate) fn shuffle(&mut self) {
        // xorshift64: shuffle only needs to vary, not to be unpredictable.
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let mut next = Preset::decode(SHUFFLE[(self.seed % SHUFFLE.len() as u64) as usize]).expect("curated codes decode");
        for (field, locked) in FIELDS.iter().zip(self.locks) {
            if locked {
                next.set(field.key, self.preset.index(field.key));
            }
        }
        self.set(next);
    }

    pub(crate) fn reset(&mut self) {
        self.locks = [false; 10];
        self.set(Preset::decode(DEFAULT).expect("default code decodes"));
        self.open = Open::Nothing;
    }

    pub(crate) fn toggle_lock(&mut self, key: Key) {
        self.locks[key as usize] = !self.locks[key as usize];
    }

    pub(crate) fn open_preset(&mut self) {
        match Preset::parse_input(&self.input.text) {
            Some(p) => {
                self.set(p);
                self.open = Open::Nothing;
                self.input = TextEdit::new("");
                self.input_bad = false;
            }
            None => self.input_bad = true,
        }
    }

    pub(crate) fn close(&mut self) {
        self.open = Open::Nothing;
        self.hover = None;
    }

    pub(crate) fn toggle(&mut self, open: Open) {
        self.hover = None;
        self.open = if self.open == open { Open::Nothing } else { open };
        if open == Open::OpenPreset {
            self.input = TextEdit::new("");
            self.input.focused = true;
            self.input_bad = false;
        }
    }
}

/// `p` with option `i` of `key`, keeping a theme or chart colour that named the old base colour
/// on the new one (shadcn offers each base colour only as its own theme).
pub(crate) fn with_option(p: Preset, key: Key, i: usize) -> Preset {
    let mut next = p.with(key, i);
    if key == Key::BaseColor {
        let (old, new) = (p.get(Key::BaseColor), next.get(Key::BaseColor));
        for k in [Key::Theme, Key::ChartColor] {
            if p.get(k) == old {
                next.set_name(k, new);
            }
        }
    }
    next
}

/// The themes shadcn offers on base colour `base`: itself, then every non-neutral colour.
pub(crate) fn themes_for(base: &str) -> impl Iterator<Item = (usize, &'static str)> + '_ {
    rune_theme_shadcn::THEMES
        .iter()
        .copied()
        .enumerate()
        .filter(move |(_, t)| *t == base || !rune_theme_shadcn::BASE_COLORS.contains(t))
}

fn on_key(s: &mut State, ev: &KeyEvent, _: &mut Tx) -> bool {
    handle_key(s, ev)
}

pub(crate) fn handle_key(s: &mut State, ev: &KeyEvent) -> bool {
    if matches!(ev.key, KeyCode::Escape) && s.open != Open::Nothing {
        s.close();
        return true;
    }
    if ev.is_command('z') {
        if ev.mods.shift { s.redo() } else { s.undo() }
        return true;
    }
    if ev.is_command('y') {
        s.redo();
        return true;
    }
    if ev.is_command('p') {
        s.toggle(Open::Menu);
        return true;
    }
    // Single-letter shortcuts stay out of text fields and dialogs, as shadcn's do.
    if s.open != Open::Nothing || ev.mods.cmd || ev.mods.alt {
        return false;
    }
    let KeyCode::Text(t) = &ev.key else { return false };
    match t.as_str() {
        "r" => s.shuffle(),
        "R" => s.open = Open::Reset,
        "d" | "D" => s.dark = !s.dark,
        "o" | "O" => s.toggle(Open::OpenPreset),
        _ => return false,
    }
    true
}

/// The neutral, always-dark kit the customizer and its menus wear (shadcn's site `dark` card).
pub(crate) fn chrome() -> &'static Kit {
    static CHROME: OnceLock<Kit> = OnceLock::new();
    CHROME.get_or_init(|| kit(&Preset::FIRST, true))
}

pub(crate) fn view(s: &State, _: &mut Cx<State>) -> El {
    let shown = s.shown();
    let k = s.kit(shown, s.dark);
    let site = s.kit(Preset::FIRST, s.dark);
    let mut layer = Vec::new();
    let customizer = panel::view(s, chrome(), &mut layer);
    let page_fill = if s.dark { k.c.page } else { site.c.surface_raised_base.mix(site.c.text_base, 0.04) };
    let page = if s.page == 0 { preview::page(s, &k, &mut layer) } else { sheet::page(s, &k, &mut layer) };
    let switcher = panel::switcher(s, chrome());
    let stage = el()
        .key("stage")
        .grow(1.0)
        .h_full()
        .radius(16.0)
        .clip_rounded(16.0)
        .fill(page_fill)
        .child(col().key("page").w_full().h_full().scroll_xy().child(page))
        .child(switcher);
    let frame = row().key("frame").w_full().h_full().padding(16.0).gap(16.0).fill(site.c.page).child(customizer).child(stage);
    rune_kit_core::root(frame, layer)
}

/// The code on the command line (`rune preset b0`), else shadcn's default.
fn init() -> State {
    let initial = std::env::args().skip(1).find_map(|a| Preset::parse_input(&a));
    State::new(initial.unwrap_or_else(|| Preset::decode(DEFAULT).expect("default code decodes")))
}

fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    s.fonts.poll(tx)
}

pub(crate) fn run() {
    rune::App::new(AppSpec {
        scenes: &[
            ("dark", |s: &mut State| s.dark = true),
            ("sheet", |s: &mut State| s.page = 1),
            ("lyra", |s: &mut State| s.preset = Preset::decode("buHOvz6").unwrap()),
            ("picker", |s: &mut State| s.open = Open::Picker(Key::Theme)),
            ("menu", |s: &mut State| s.open = Open::Menu),
            ("open-preset", |s: &mut State| s.open = Open::OpenPreset),
            ("code", |s: &mut State| s.open = Open::Code),
        ],
        setup: Some(|s: &mut State, waker| {
            s.fonts.set_waker(waker);
            s.want_fonts(s.preset);
        }),
        poll: Some(poll),
        on_key: Some(on_key),
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        ..AppSpec::new("Preset", (1440.0, 900.0), init, view)
    })
    .run();
}
