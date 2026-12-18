//! shadcn/ui's preset codes, bit for bit: a version character, then the option indices packed
//! into one base62 number (`@shadcn/registry`'s `encodePreset`/`decodePreset`).

/// The ten preset fields, in the order their bits are packed (lowest first).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    MenuColor,
    MenuAccent,
    Radius,
    Font,
    IconLibrary,
    Theme,
    BaseColor,
    Style,
    ChartColor,
    FontHeading,
}

/// One preset field: its name in shadcn's config, its options and how many bits it packs into.
pub struct Field {
    pub key: Key,
    pub name: &'static str,
    pub values: &'static [&'static str],
    bits: u32,
}

pub const STYLES: &[&str] = &["nova", "vega", "maia", "lyra", "mira", "luma", "sera", "rhea"];
pub const BASE_COLORS: &[&str] = &["neutral", "stone", "zinc", "gray", "mauve", "olive", "mist", "taupe"];
pub const THEMES: &[&str] = &[
    "neutral", "stone", "zinc", "gray", "amber", "blue", "cyan", "emerald", "fuchsia", "green", "indigo", "lime",
    "orange", "pink", "purple", "red", "rose", "sky", "teal", "violet", "yellow", "mauve", "olive", "mist", "taupe",
];
pub const ICON_LIBRARIES: &[&str] = &["lucide", "hugeicons", "tabler", "phosphor", "remixicon"];
pub const FONTS: &[&str] = &[
    "inter",
    "noto-sans",
    "nunito-sans",
    "figtree",
    "roboto",
    "raleway",
    "dm-sans",
    "public-sans",
    "outfit",
    "jetbrains-mono",
    "geist",
    "geist-mono",
    "lora",
    "merriweather",
    "playfair-display",
    "noto-serif",
    "roboto-slab",
    "oxanium",
    "manrope",
    "space-grotesk",
    "montserrat",
    "ibm-plex-sans",
    "source-sans-3",
    "instrument-sans",
    "eb-garamond",
    "instrument-serif",
];
/// `inherit` followed by [`FONTS`].
pub const FONT_HEADINGS: &[&str] = &[
    "inherit",
    "inter",
    "noto-sans",
    "nunito-sans",
    "figtree",
    "roboto",
    "raleway",
    "dm-sans",
    "public-sans",
    "outfit",
    "jetbrains-mono",
    "geist",
    "geist-mono",
    "lora",
    "merriweather",
    "playfair-display",
    "noto-serif",
    "roboto-slab",
    "oxanium",
    "manrope",
    "space-grotesk",
    "montserrat",
    "ibm-plex-sans",
    "source-sans-3",
    "instrument-sans",
    "eb-garamond",
    "instrument-serif",
];
pub const RADII: &[&str] = &["default", "none", "small", "medium", "large"];
pub const MENU_ACCENTS: &[&str] = &["subtle", "bold"];
pub const MENU_COLORS: &[&str] = &["default", "inverted", "default-translucent", "inverted-translucent"];

/// Every field in bit order. Version `a` codes hold the first eight; `b` codes all ten.
pub const FIELDS: [Field; 10] = [
    Field { key: Key::MenuColor, name: "menuColor", values: MENU_COLORS, bits: 3 },
    Field { key: Key::MenuAccent, name: "menuAccent", values: MENU_ACCENTS, bits: 3 },
    Field { key: Key::Radius, name: "radius", values: RADII, bits: 4 },
    Field { key: Key::Font, name: "font", values: FONTS, bits: 6 },
    Field { key: Key::IconLibrary, name: "iconLibrary", values: ICON_LIBRARIES, bits: 6 },
    Field { key: Key::Theme, name: "theme", values: THEMES, bits: 6 },
    Field { key: Key::BaseColor, name: "baseColor", values: BASE_COLORS, bits: 6 },
    Field { key: Key::Style, name: "style", values: STYLES, bits: 6 },
    Field { key: Key::ChartColor, name: "chartColor", values: THEMES, bits: 6 },
    Field { key: Key::FontHeading, name: "fontHeading", values: FONT_HEADINGS, bits: 5 },
];

const V1_CHART_COLORS: [(&str, &str); 7] = [
    ("neutral", "blue"),
    ("stone", "lime"),
    ("zinc", "amber"),
    ("mauve", "emerald"),
    ("olive", "violet"),
    ("mist", "rose"),
    ("taupe", "cyan"),
];

const BASE62: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// A preset: one option index per field, in [`FIELDS`] order. Always valid: every index is in
/// range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Preset([u8; 10]);

impl Preset {
    /// shadcn's defaults: the first option of every field (`b0`).
    pub const FIRST: Preset = Preset([0; 10]);

    /// Decodes a preset code (`b0`, `b27GcrRo`). Accepts what shadcn accepts: version `a` or `b`,
    /// 1 to 9 base62 digits; an out-of-range option falls back to the field's first, as shadcn's
    /// does. Anything else is `None`.
    pub fn decode(code: &str) -> Option<Preset> {
        let bytes = code.as_bytes();
        if !(2..=10).contains(&bytes.len()) {
            return None;
        }
        let fields = match bytes[0] {
            b'a' => 8,
            b'b' => 10,
            _ => return None,
        };
        let mut n: u64 = 0;
        for &c in &bytes[1..] {
            let digit = BASE62.iter().position(|&d| d == c)? as u64;
            // Nine digits fit in a u64 (62^9 < 2^64), so this never overflows for valid lengths.
            n = n.checked_mul(62)?.checked_add(digit)?;
        }
        let mut preset = Preset::FIRST;
        let mut shift = 0;
        for (i, field) in FIELDS.iter().enumerate().take(fields) {
            let index = (n >> shift) & ((1 << field.bits) - 1);
            preset.0[i] = if (index as usize) < field.values.len() { index as u8 } else { 0 };
            shift += field.bits;
        }
        if fields == 8 {
            // Version `a` had no chart colour: shadcn's CLI derives it (`V1_CHART_COLOR_MAP`).
            let theme = preset.get(Key::Theme);
            let chart = V1_CHART_COLORS.iter().find(|(t, _)| *t == theme).map_or(theme, |(_, c)| *c);
            preset.set_name(Key::ChartColor, chart);
        }
        Some(preset)
    }

    /// Reads a code as a person pastes it: `b0`, `--preset b0`, or a URL with `preset=b0`.
    pub fn parse_input(input: &str) -> Option<Preset> {
        let s = input.trim();
        let s = s.strip_prefix("--preset").map(str::trim_start).unwrap_or(s);
        let s = match s.split_once("preset=") {
            Some((_, rest)) => rest.split(['&', '#', ' ']).next().unwrap_or(rest),
            None => s,
        };
        Preset::decode(s.trim())
    }

    /// The `b` code for this preset, as shadcn writes it.
    pub fn encode(&self) -> String {
        let mut n: u64 = 0;
        let mut shift = 0;
        for (i, field) in FIELDS.iter().enumerate() {
            n |= u64::from(self.0[i]) << shift;
            shift += field.bits;
        }
        let mut digits = Vec::new();
        loop {
            digits.push(BASE62[(n % 62) as usize]);
            n /= 62;
            if n == 0 {
                break;
            }
        }
        digits.push(b'b');
        digits.reverse();
        String::from_utf8(digits).expect("base62 digits are ASCII")
    }

    /// The selected option's index for `key`.
    pub fn index(&self, key: Key) -> usize {
        usize::from(self.0[key as usize])
    }

    /// The selected option's name for `key` (`"lyra"`, `"blue"`).
    pub fn get(&self, key: Key) -> &'static str {
        FIELDS[key as usize].values[self.index(key)]
    }

    /// Selects option `index` of `key`; out-of-range indices are ignored.
    pub fn set(&mut self, key: Key, index: usize) {
        if index < FIELDS[key as usize].values.len() {
            self.0[key as usize] = index as u8;
        }
    }

    /// Selects the option named `value` of `key`; unknown names are ignored.
    pub fn set_name(&mut self, key: Key, value: &str) {
        if let Some(i) = FIELDS[key as usize].values.iter().position(|v| *v == value) {
            self.0[key as usize] = i as u8;
        }
    }

    /// `self` with `key` set to option `index`.
    pub fn with(mut self, key: Key, index: usize) -> Preset {
        self.set(key, index);
        self
    }
}

#[cfg(test)]
#[path = "preset_tests.rs"]
mod tests;
