//! `rune preset`: shadcn/ui's preset builder (ui.shadcn.com/create) as a Rune app. Pick a style,
//! colours, fonts, icons, radius and menus, see them on two preview pages, and copy the preset
//! code for `rune_theme_shadcn`. The `rune` CLI runs it as `rune preset [CODE]` once `rune-preset`
//! is on `PATH` (`cargo install --path crates/rune-preset`); `cargo run -p rune-preset -- [CODE]`
//! works from a checkout.

#![forbid(unsafe_code)]

mod app;
mod fonts;
mod panel;
mod preview;
mod sheet;
#[cfg(test)]
mod tests;

fn main() {
    app::run();
}
