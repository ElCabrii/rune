# TRD — Rune (ElCabrii fork)

## Purpose & scope

A fork of [anomalyco/rune](https://github.com/anomalyco/rune), a Rust GPU UI framework for desktop, web, iOS and Android. The fork adds shadcn-style presets: a short code (identical to shadcn/ui's) that picks a rune-kit theme, and a local dashboard that builds codes with a live Rune preview.

Fork-only: nothing here is planned for upstream.

Non-goals: changing Rune's runtime, renderer or core crates; rewriting rune-kit's components; matching shadcn's React components pixel for pixel.

## Stack

Upstream's stack, unchanged (see `ARCHITECTURE.md` and `AGENTS.md`): Rust 1.99.1, edition 2024 (`rust-toolchain.toml`), one Cargo workspace of first-party crates. On the web: `wasm32` with `wasm-bindgen`, bundled with Vite and TypeScript, served as Cloudflare Workers static assets through the `cf` CLI (unchanged; this feature adds no web target).

Deviations from the global default stack:

- **UI in Rust with Rune**, not Vite + React + shadcn: the dashboard is a Rune app, so its preview is real Rune rendering.
- **bun, not pnpm**, in `www/` and `site/`: upstream's choice, kept so merging upstream stays cheap. The theme crate's generators are plain Node scripts with no dependencies.
- **No backend, auth, database or proto contract**: the feature is a library plus a local app.

## Architecture

Upstream's crate layering is in `ARCHITECTURE.md`: `rune-core` up through `rune`, then `rune-kit-core` and `rune-kit`, with themes in `themes/`. Nothing beneath `rune-kit-core` changed.

- **`themes/shadcn`** (crate `rune-theme-shadcn`), next to `themes/opencode`. Depends on `rune` and `rune-kit-core` (feature `chart`).
  - `preset`: the 10-field codec, bit-compatible with shadcn's (`b` version; `a` decodes with shadcn's v1 chart-colour map). `decode`, `encode`, `parse_input`.
  - `registry`: generated data (`tools/gen.mjs`, pinned shadcn commit): colour themes (oklch CSS variables) and per-style component measurements (Tailwind classes resolved to numbers).
  - `colors`: a preset's CSS variables merged as shadcn merges them (base colour ← theme ← chart colour ← bold accent).
  - `kit`: the mapping to a rune-kit `Kit` — palette, radius, type, metrics, elevation, glyphs — plus shadcn's button variants as `ButtonSkin`s. What rune-kit has no token for (chart colours, the card look, the heading font) rides as the `Shadcn` kit extension.
  - `fonts`: one table row per shadcn font — its file in Google Fonts' repository at a pinned commit, SHA-256, size, licence, registered family name.
  - `icons`: the 5 icon libraries, 56 icons each, generated from their official npm packages.
- **`crates/rune-preset`** (binary `rune-preset`): the dashboard. The `rune` CLI runs it as `rune preset [CODE]` through its external-subcommand mechanism (no CLI changes). Copies ui.shadcn.com/create: the dark customizer card with its 10 pickers (hover previews an option, a lock keeps a field through Shuffle, which draws from shadcn's curated presets), the main menu with shortcuts (Ctrl+P, O, R, D, ⌘Z, ⇧⌘Z, ⇧R), the Open Preset dialog, a Use-in-Rune dialog with the Rust snippet, and two preview pages (01: the dashboard mock-up, 12 cards from shadcn's `preview-02` block; 02: the design-system sheet). Fonts download on first use, off the UI thread, through `rune-update`'s OS-native-TLS transport, checked against the table's SHA-256 and cached under the app cache directory.

Data flow: code string → `decode` → `Preset` → `kit()` → `Kit` → components.

## API contract

No network API. The public Rust API of `rune-theme-shadcn`: `Preset` (decode/encode/parse_input/get/set), `kit`, `theme`, `Colors`, `radius`, `button_skin`/`Variant`, `fonts`, `icons`, `title`.

Preset code format: shadcn's, unchanged (see `themes/shadcn/src/preset.rs`). A `gray` base colour (in the codec, not in shadcn's registry) falls back to `neutral`. Rune-only fields, if ever needed, get a new version prefix.

## Data model

Nothing is persisted except downloaded font files in the app cache directory, named `<font>-<sha256-prefix>.ttf` and re-verified on use.

## Auth & security

No auth and no secrets. Two trust boundaries: preset codes arrive from pasted text and (later) URLs — decoding rejects bad input and never panics; font downloads are verified against a pinned URL and SHA-256 before use.

## Infrastructure

None new. Upstream's `www/`/`site/` deploy workflows stay unconfigured (no Cloudflare secrets in the fork). The dashboard is a local command.

## Non-functional reqs

- **No per-frame cost:** kits are built once per (preset, appearance) and cached (6 in the dashboard; `KitTheme` caches per environment).
- **Contrast:** secondary text keeps `Kit::from_palette`'s legibility floors; the chrome and menus always draw dark, as shadcn's do.
- **Accessibility:** every preview control carries a label (the headless a11y checks warn otherwise, and stay clean).
- **Network:** fonts load off the UI thread on a task worker; a failed download leaves the sans fallback and a hint on the picker.

## Testing & verification

- **Codec:** round-trip over every option; golden codes decoded by shadcn's own `decodePreset` re-encode bit-identically (ui.shadcn.com/create's default, its 25 Shuffle presets, generated codes); `a`-codes' derived chart colour; malformed input rejected.
- **Kit mapping:** exact variables for neutral light and dark, theme-over-base merging, bold/inverted menus, per-style radii, every style × icon library × appearance building.
- **Icons:** all 280 icons rasterize non-empty through Rune's icon path.
- **Dashboard:** picker picks are one undoable step; hover only previews; Shuffle keeps locks; a base colour moves a theme named after the old one; Open Preset takes pasted codes; shortcuts work; every style draws both pages in both appearances headless; one font download verified against its SHA-256 over HTTPS (`--ignored`).
- **Visual:** headless `--snap` renders compared against screenshots of ui.shadcn.com/create taken in the user's browser (light/dark, Lyra, page 01/02, menus, dialogs).
- **Repo checks:** `cargo test -p rune-theme-shadcn -p rune-preset`, `cargo clippy` on both crates clean, `cargo check -p rune-theme-shadcn --target wasm32-unknown-unknown`, `scripts/file-size.sh`, public-repo hygiene grep.

## Decisions log

- 2026-12-18 — Fork anomalyco/rune to ElCabrii/rune, fork-only — add presets without needing upstream review — upstreaming rejected for now.
- 2026-12-18 — Inherit upstream's stack and conventions (`AGENTS.md`, `ARCHITECTURE.md`) — keeps merging upstream `dev` cheap — moving JS tooling to pnpm rejected.
- 2026-12-18 — Preset codes use shadcn's `b` format — codes work on ui.shadcn.com/create too, shadcn's encoder supplies the golden tests, and there is no format to design — a Rune-specific format rejected.
- 2026-12-18 — Presets live in a theme crate, `themes/shadcn` — follows `themes/opencode` and leaves the core untouched — adding them to `rune-kit-core` rejected.
- 2026-12-18 — The dashboard is a Rune app — the preview is real Rune rendering — a React + shadcn dashboard, and relying on ui.shadcn.com alone, rejected.
- 2026-12-18 — The dashboard is a local command, `rune preset`, via the CLI's external-subcommand mechanism — no hosting, no web build — a hosted web dashboard deferred.
- 2026-12-18 — Fonts download on first use from Google Fonts' repository at a pinned commit, SHA-256-verified, cached in the app cache — the user's choice of "download and cache, from a reliable source"; no fonts committed — bundling 16 MB into the repo rejected.
- 2026-12-18 — Icon libraries are generated from their official npm packages at pinned versions — reproducible and licence-checked per package — hand-drawn or CDN-loaded icons rejected.
- 2026-12-18 — Preview pages copy shadcn's (12 of its 35 `preview-02` cards, and its design-system sheet) — the dashboard should read exactly like ui.shadcn.com/create — an original layout rejected.
- 2026-12-18 — Per-style measurements are resolved from shadcn's Tailwind classes by a generator — reproducible when shadcn updates, no hand-copied numbers — hand-tuned tables rejected.

## Open questions

- **Style fidelity:** metrics cover buttons, fields, cards, badges, switches, checkboxes, radios, tabs, menus, dialogs, popovers, progress and accordion; components whose structure differs (lyra's all-mono text, sera's typography) are approximations to judge by eye.
- **Icon approximations:** a few of the 56 icons have no close equivalent in every library (the generator's equivalence table notes them).
- **Upstream sync:** how often to merge upstream `dev` into the fork.
- **Distribution:** how apps consume `rune-theme-shadcn` once the fork moves (git dependency today).
