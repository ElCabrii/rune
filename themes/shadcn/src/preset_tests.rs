use super::*;

/// Codes decoded by shadcn's own `decodePreset` (`@shadcn/registry` 0.3.1), fields in bit order.
/// The first three come from ui.shadcn.com/create, the next 25 are its Shuffle list, the rest
/// were made by its `encodePreset`.
const GOLDEN: &[(&str, [&str; 10])] = &[
    ("b0", ["default", "subtle", "default", "inter", "lucide", "neutral", "neutral", "nova", "neutral", "inherit"]),
    ("b27GcrRo", ["default", "subtle", "default", "inter", "lucide", "neutral", "neutral", "rhea", "neutral", "inherit"]),
    ("buHOvz6", ["default", "subtle", "default", "inter", "lucide", "blue", "neutral", "lyra", "neutral", "inherit"]),
    ("b6sUj34d9", ["inverted-translucent", "subtle", "default", "geist", "lucide", "olive", "olive", "maia", "olive", "inherit"]),
    ("b2tqYzpa88", ["default", "subtle", "large", "dm-sans", "lucide", "blue", "mist", "maia", "neutral", "outfit"]),
    ("b1W4tDrk", ["default", "subtle", "default", "inter", "lucide", "blue", "stone", "luma", "neutral", "inherit"]),
    ("b1aIuQ2XC", ["default-translucent", "subtle", "large", "raleway", "remixicon", "blue", "stone", "luma", "blue", "inherit"]),
    ("b7jsW1RxJ5", ["inverted-translucent", "subtle", "medium", "geist-mono", "remixicon", "green", "zinc", "nova", "stone", "instrument-sans"]),
    ("b870VEw0in", ["inverted", "bold", "small", "noto-sans", "remixicon", "cyan", "mist", "luma", "lime", "eb-garamond"]),
    ("b3Zheoix4U", ["default-translucent", "subtle", "default", "oxanium", "phosphor", "emerald", "stone", "sera", "cyan", "geist"]),
    ("b1x9M2c4aI", ["default-translucent", "bold", "medium", "outfit", "hugeicons", "gray", "taupe", "maia", "amber", "raleway"]),
    ("b1W7jDEW", ["default", "subtle", "large", "inter", "lucide", "red", "stone", "luma", "neutral", "inherit"]),
    ("b51GFh7y6", ["default-translucent", "subtle", "default", "public-sans", "phosphor", "rose", "mist", "luma", "rose", "inherit"]),
    ("b2fms620zo", ["default", "bold", "default", "roboto-slab", "phosphor", "mist", "mist", "nova", "violet", "public-sans"]),
    ("b1Q5GC", ["default", "subtle", "none", "ibm-plex-sans", "lucide", "blue", "neutral", "nova", "neutral", "inherit"]),
    ("buKEvLs", ["default", "subtle", "large", "inter", "lucide", "red", "neutral", "lyra", "neutral", "inherit"]),
    ("b5rR41Mtnc", ["default", "subtle", "default", "outfit", "hugeicons", "orange", "stone", "lyra", "orange", "oxanium"]),
    ("b6tOz2I0x", ["inverted-translucent", "subtle", "default", "geist", "hugeicons", "olive", "olive", "luma", "olive", "inherit"]),
    ("b2hNTREGRN", ["inverted", "subtle", "medium", "noto-serif", "remixicon", "olive", "mist", "sera", "taupe", "public-sans"]),
    ("bdIJ7Sq", ["default", "subtle", "medium", "inter", "lucide", "emerald", "mist", "maia", "neutral", "inherit"]),
    ("b6TqMNb5Wb", ["inverted", "subtle", "default", "ibm-plex-sans", "phosphor", "lime", "olive", "mira", "emerald", "space-grotesk"]),
    ("bJIirQ", ["default", "subtle", "none", "inter", "lucide", "amber", "stone", "nova", "neutral", "inherit"]),
    ("b4aRK5K0fb", ["inverted-translucent", "subtle", "default", "ibm-plex-sans", "hugeicons", "emerald", "mauve", "maia", "red", "merriweather"]),
    ("b5HCiD38LI", ["default", "subtle", "large", "dm-sans", "lucide", "amber", "taupe", "nova", "taupe", "noto-serif"]),
    ("bdHjvCi", ["default", "subtle", "medium", "inter", "lucide", "blue", "mist", "maia", "neutral", "inherit"]),
    ("b7QDHijUjj", ["inverted-translucent", "subtle", "large", "ibm-plex-sans", "phosphor", "green", "neutral", "vega", "zinc", "source-sans-3"]),
    ("b4ZVZIPi9h", ["inverted", "subtle", "none", "jetbrains-mono", "remixicon", "taupe", "taupe", "lyra", "orange", "merriweather"]),
    ("b1W4bcno", ["default", "subtle", "large", "inter", "lucide", "amber", "stone", "luma", "neutral", "inherit"]),
    ("b7TKYcEFdY", ["default", "subtle", "default", "playfair-display", "lucide", "cyan", "neutral", "nova", "orange", "source-sans-3"]),
    ("b1NrJneHEe", ["default", "subtle", "large", "roboto", "hugeicons", "mist", "neutral", "nova", "violet", "figtree"]),
    ("b4b3PmDDaS", ["default", "subtle", "medium", "dm-sans", "tabler", "red", "neutral", "nova", "sky", "merriweather"]),
    ("bkCud15AO", ["default", "subtle", "default", "eb-garamond", "phosphor", "fuchsia", "neutral", "nova", "yellow", "noto-sans"]),
    ("b6VhGsE69A", ["default", "subtle", "small", "source-sans-3", "tabler", "blue", "neutral", "nova", "pink", "space-grotesk"]),
];

#[test]
fn decodes_and_reencodes_shadcns_codes() {
    for (code, values) in GOLDEN {
        let preset = Preset::decode(code).unwrap_or_else(|| panic!("{code} decodes"));
        for (field, value) in FIELDS.iter().zip(values) {
            assert_eq!(preset.get(field.key), *value, "{code}: {}", field.name);
        }
        assert_eq!(preset.encode(), *code);
    }
}

#[test]
fn version_a_codes_derive_the_chart_colour_as_shadcn_does() {
    let p = Preset::decode("a0").unwrap();
    assert_eq!((p.get(Key::Theme), p.get(Key::ChartColor)), ("neutral", "blue"));
    let p = Preset::decode("a2r6bw").unwrap();
    assert_eq!((p.get(Key::Font), p.get(Key::Theme), p.get(Key::ChartColor)), ("roboto", "indigo", "indigo"));
    assert_eq!(p.get(Key::FontHeading), "inherit");
}

#[test]
fn rejects_what_is_not_a_code() {
    for bad in ["", "b", "c0", "b-1", "b0000000000", "bé", " b0", "b0 "] {
        assert_eq!(Preset::decode(bad), None, "{bad:?}");
    }
}

#[test]
fn out_of_range_options_fall_back_to_the_first() {
    // menuColor 7 does not exist (4 options): shadcn reads it as "default".
    let p = Preset::decode("b7").unwrap();
    assert_eq!(p.get(Key::MenuColor), "default");
}

#[test]
fn reads_pasted_forms() {
    let want = Preset::decode("b27GcrRo");
    assert_eq!(Preset::parse_input("  --preset b27GcrRo "), want);
    assert_eq!(Preset::parse_input("https://ui.shadcn.com/create?preset=b27GcrRo&x=1"), want);
    assert_eq!(Preset::parse_input("nonsense"), None);
}

#[test]
fn every_option_round_trips() {
    for field in &FIELDS {
        for i in 0..field.values.len() {
            let p = Preset::FIRST.with(field.key, i);
            assert_eq!(Preset::decode(&p.encode()), Some(p), "{} = {}", field.name, field.values[i]);
        }
    }
}
