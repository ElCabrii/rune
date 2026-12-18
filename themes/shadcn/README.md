# rune-theme-shadcn

shadcn/ui presets as rune-kit themes. A preset code from ui.shadcn.com/create decodes to a
`Preset`, and `kit` builds the rune-kit `Kit` it describes: shadcn's colours, radius, style
metrics, fonts and icon library.

```rust
use rune_theme_shadcn::{button_skin, Preset, Variant};

let preset = Preset::decode("b27GcrRo").unwrap();      // ui.shadcn.com/create's default
let k = rune_theme_shadcn::kit(&preset, cx.system_dark());
let _ = rune_kit_core::Button::new("Save").skin(button_skin(&k, Variant::Default)).build(&k);
```

Or follow the window's appearance: `rune_theme_shadcn::theme(preset)` returns a `KitTheme` to
hold in app state and wrap around a view with `KitCx::with_kit`.

Codes are bit-compatible with shadcn's: the same code on ui.shadcn.com/create and here picks the
same colours, radius, fonts and icons (styles are as close as rune-kit's components allow), and
`Preset::encode` writes codes shadcn reads. Every field decodes and re-encodes against
`@shadcn/registry`'s own encoder (`preset_tests.rs`).

What the kit carries beyond rune-kit's tokens rides along as the `Shadcn` kit extension:
`colors` (all 31 CSS variables, so apps can reach `--accent`, `--ring`, the charts), the card
look (`card`: fill, radius, padding, shadows, text styles), `chart` series colours, the heading
font, and `icon(Ic)` for drawing any of the preset's icons.

## Regenerating

- `node themes/shadcn/tools/gen.mjs` — colour themes and per-style metrics from shadcn/ui at the
  commit pinned in the script → `src/registry/data.rs`.
- `node themes/shadcn/tools/fonts.mjs` — each font's file in Google Fonts' repository at a pinned
  commit, with SHA-256, size, licence and the exact family name it registers → `src/fonts.rs`.
- `node themes/shadcn/tools/icons.mjs` — the five icon libraries from their official npm
  packages → `src/icons/`.

Fonts are named, not bundled: register the file `fonts::font_file(name)` points at (for example
`Tx::add_font(bytes)`), and text switches to it; until then it falls back to the sans slot.
`rune-preset` (`rune preset` from the `rune` CLI) downloads and caches them on first use.

Licences for the generated data and icon sets are in the repository's `THIRD_PARTY_NOTICES.md`.

## Notes

- shadcn's preset codec lists a `gray` base colour its own registry doesn't define; a code
  carrying it falls back to `neutral`, as does shadcn's app.
- Version `a` codes (nine fields) derive their chart colour through shadcn's v1 map, as its CLI
  does.
- `rune-kit-core` itself is untouched: everything ships as tokens and metrics on a `Kit`.
