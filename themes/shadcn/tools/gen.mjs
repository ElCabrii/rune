#!/usr/bin/env node
// Regenerates src/registry/data.rs from shadcn/ui's repository at the commit pinned below:
// - colour themes and base colours from apps/v4/registry/themes.ts (oklch CSS variables);
// - per-style component measurements from apps/v4/registry/styles/style-<name>.css, resolving the
//   Tailwind classes each `.cn-*` component applies (desktop width, light and dark).
//
// usage (from the repo root): node themes/shadcn/tools/gen.mjs
// To follow a newer shadcn, change SHA, rerun, and review the diff.

import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const SHA = "b19754fa65a9b47d361d1c4c3d4167505fdaf41c";
const RAW = `https://raw.githubusercontent.com/shadcn-ui/ui/${SHA}/apps/v4/registry/`;
const STYLES = ["nova", "vega", "maia", "lyra", "mira", "luma", "sera", "rhea"];
const OUT = join(dirname(fileURLToPath(import.meta.url)), "../src/registry/data.rs");

async function get(path) {
  const res = await fetch(RAW + path);
  if (!res.ok) throw new Error(`${path}: HTTP ${res.status}`);
  return res.text();
}

const num = (x) => {
  const s = Number(x.toFixed(4)).toString();
  return s.includes(".") || s.includes("e") ? s : `${s}.0`;
};

// Themes ------------------------------------------------------------------------------------

function oklch(value) {
  const m = value.match(/^oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)\s*(?:\/\s*([\d.]+)(%?))?\s*\)$/);
  if (!m) throw new Error(`not an oklch colour: ${value}`);
  const alpha = m[4] === undefined ? 1 : m[5] ? Number(m[4]) / 100 : Number(m[4]);
  return [Number(m[1]), Number(m[2]), Number(m[3]), alpha];
}

function vars(block) {
  const out = [];
  let radius = 0;
  for (const m of block.matchAll(/"?([a-z0-9-]+)"?:\s*"([^"]+)"/g)) {
    if (m[1] === "radius") radius = Number(m[2].replace("rem", "")) * 16;
    else out.push([m[1], oklch(m[2])]);
  }
  return { out, radius };
}

function parseThemes(src) {
  const themes = [];
  const re = /name:\s*"([a-z]+)",\s*title:\s*"([^"]+)",[\s\S]*?light:\s*\{([^}]*)\},\s*dark:\s*\{([^}]*)\}/g;
  for (const m of src.matchAll(re)) {
    const light = vars(m[3]);
    const dark = vars(m[4]);
    themes.push({ name: m[1], title: m[2], radius: light.radius, light: light.out, dark: dark.out });
  }
  if (themes.length < 20) throw new Error(`only ${themes.length} themes parsed`);
  return themes;
}

function rustThemes(themes) {
  const list = (vs) => `&[${vs.map(([k, v]) => `("${k}", [${v.map(num).join(", ")}])`).join(", ")}]`;
  return themes
    .map(
      (t) =>
        `    ThemeVars { name: "${t.name}", title: "${t.title}", radius: ${num(t.radius)},\n` +
        `        light: ${list(t.light)},\n        dark: ${list(t.dark)} },`,
    )
    .join("\n");
}

// Styles ------------------------------------------------------------------------------------

function parseCss(src) {
  const map = new Map();
  for (const m of src.matchAll(/\.(cn-[a-z0-9-]+)\s*\{\s*@apply\s+([^;]+);/g)) map.set(m[1], m[2].trim().split(/\s+/));
  return map;
}

// Splits a class on `:` outside brackets and parentheses: variants, then the utility.
function split(token) {
  const parts = [];
  let depth = 0;
  let cur = "";
  for (const ch of token) {
    if (ch === "[" || ch === "(") depth++;
    if (ch === "]" || ch === ")") depth--;
    if (ch === ":" && depth === 0) {
      parts.push(cur);
      cur = "";
    } else cur += ch;
  }
  parts.push(cur);
  return { variants: parts.slice(0, -1), utility: parts.at(-1).replace(/!$/, "") };
}

// The utilities that apply at desktop width in `dark` (or light) mode, later ones winning, with
// `extra` variants (like `data-[size=default]`) treated as active.
function resolve(css, name, dark, extra = []) {
  const tokens = css.get(name);
  if (!tokens) throw new Error(`no .${name}`);
  const active = new Set(["md", ...(dark ? ["dark"] : []), ...extra]);
  return tokens
    .map(split)
    .filter((t) => t.variants.every((v) => active.has(v)))
    .sort((a, b) => a.variants.length - b.variants.length)
    .map((t) => t.utility);
}

const last = (us, re) => {
  let found = null;
  for (const u of us) {
    const m = u.match(re);
    if (m) found = m;
  }
  return found;
};

function spacing(v) {
  if (v === "px") return 1;
  let m = v.match(/^\[([\d.]+)px\]$/);
  if (m) return Number(m[1]);
  m = v.match(/^\[calc\(--spacing\(([\d.]+)\)\)\]$/) || v.match(/^\(--spacing\(([\d.]+)\)\)$/);
  if (m) return Number(m[1]) * 4;
  if (/^[\d.]+$/.test(v)) return Number(v) * 4;
  return null;
}

const len = (us, prefix) => {
  const m = last(us, new RegExp(`^${prefix}-(.+)$`));
  return m ? spacing(m[1]) : null;
};

const RADII = { none: [0, 0], sm: [0.6, 0], md: [0.8, 0], lg: [1, 0], xl: [1.4, 0], "2xl": [1.8, 0], "3xl": [2.2, 0], "4xl": [2.6, 0] };

function radius(us, fallback = "none") {
  const m = last(us, /^rounded(?:-(none|sm|md|lg|xl|2xl|3xl|4xl|full|\[.+\]))?$/);
  const v = m ? (m[1] ?? "sm") : fallback;
  if (v === "full") return { mul: 0, px: 9999, max: 9999 };
  if (RADII[v]) return { mul: RADII[v][0], px: RADII[v][1], max: 9999 };
  let b = v.match(/^\[([\d.]+)px\]$/);
  if (b) return { mul: 0, px: Number(b[1]), max: 9999 };
  b = v.match(/^\[min\(var\(--radius-(\w+)\),([\d.]+)px\)\]$/);
  if (b) return { mul: RADII[b[1]][0], px: 0, max: Number(b[2]) };
  throw new Error(`unknown radius ${v}`);
}

const SIZES = { xs: [12, 16], sm: [14, 20], base: [16, 24], lg: [18, 28] };
const LEADING = { none: 1, tight: 1.25, snug: 1.375, normal: 1.5, relaxed: 1.625 };
const WEIGHTS = { normal: 400, medium: 500, semibold: 600, bold: 700 };
const TRACKING = { tighter: -0.05, tight: -0.025, normal: 0, wide: 0.025, wider: 0.05, widest: 0.1 };

function text(us, fallback = "sm") {
  const m = last(us, /^text-(xs|sm|base|lg)(?:\/(\w+))?$/);
  const [size, line] = SIZES[m ? m[1] : fallback];
  const lead = m && m[2] ? LEADING[m[2]] * size : line;
  const w = last(us, /^font-(normal|medium|semibold|bold)$/);
  const t = last(us, /^tracking-(tighter|tight|normal|wide|wider|widest)$/);
  return { size, line: lead, weight: w ? WEIGHTS[w[1]] : 400, track: t ? TRACKING[t[1]] : 0, upper: us.includes("uppercase") };
}

function fill(us) {
  const m = last(us, /^bg-([a-z-]+?)(?:\/(\d+))?$/);
  if (!m || m[1] === "transparent" || m[1] === "clip-padding") return { var: "", alpha: 0 };
  return { var: m[1], alpha: m[2] ? Number(m[2]) / 100 : 1 };
}

const shadow = (us) => {
  const m = last(us, /^shadow(?:-(2xs|xs|sm|md|lg|xl|2xl|none))?$/);
  return !m || m[1] === "none" ? "" : (m[1] ?? "sm");
};

const box = (h, px, r) => ({ h: h ?? 0, px: px ?? 0, radius: r });
const vpad = (us) => len(us, "py") ?? len(us, "p") ?? 0;
const hpad = (us) => len(us, "px") ?? len(us, "pl") ?? len(us, "p") ?? 0;

function style(name, css) {
  const L = (c, extra) => resolve(css, c, false, extra);
  const D = (c, extra) => resolve(css, c, true, extra);
  const both = (c) => [fill(L(c)), fill(D(c))];
  const btn = L("cn-button");
  const btnRadius = radius(btn);
  const sized = (size) => {
    const us = L(`cn-button-size-${size}`);
    const own = last(us, /^rounded/) ? radius(us) : btnRadius;
    const side = len(us, "size");
    return side !== null ? box(side, 0, own) : box(len(us, "h"), len(us, "px"), own);
  };
  const input = L("cn-input");
  const card = L("cn-card");
  const cardSpacing = last(card, /^\[--card-spacing:--spacing\(([\d.]+)\)\]$/);
  const badge = L("cn-badge");
  const check = L("cn-checkbox");
  const sw = (size) => resolve(css, "cn-switch", false, [`data-[size=${size}]`]);
  const menu = L("cn-dropdown-menu-content");
  const item = L("cn-dropdown-menu-item");
  const itemText = text(item);
  const tabs = resolve(css, "cn-tabs-list", false, ["group-data-horizontal/tabs"]);
  const tab = L("cn-tabs-trigger");
  const tabsPad = len(tabs, "p") ?? 3;
  const tabsH = len(tabs, "h") ?? 32;
  const acc = L("cn-accordion-trigger");
  const dialog = L("cn-dialog-content");
  const textarea = L("cn-textarea");
  const progress = L("cn-progress-track");
  return {
    name,
    button: ["xs", "sm", "default", "lg"].map(sized),
    icon_button: ["icon-xs", "icon-sm", "icon", "icon-lg"].map(sized),
    button_text: text(btn),
    outline_fill: both("cn-button-variant-outline"),
    control_shadow: shadow(L("cn-button-variant-outline")),
    input: box(len(input, "h"), hpad(input), radius(input)),
    input_text: text(input),
    input_fill: both("cn-input"),
    textarea: box(vpad(textarea), hpad(textarea), radius(textarea)),
    card_radius: radius(card),
    card_pad: cardSpacing ? Number(cardSpacing[1]) * 4 : 16,
    card_gap: cardSpacing ? Number(cardSpacing[1]) * 4 : 16,
    card_shadow: shadow(card),
    card_text: text(card),
    card_title: text(L("cn-card-title"), "base"),
    badge: box(len(badge, "h") ?? 20, hpad(badge), radius(badge)),
    checkbox: box(len(check, "size"), 0, radius(check)),
    checkbox_fill: both("cn-checkbox"),
    radio: box(len(L("cn-radio-group-item"), "size"), 0, radius(L("cn-radio-group-item"))),
    switch: ["default", "sm"].map((s) => [len(sw(s), "w"), len(sw(s), "h")]),
    switch_border: L("cn-switch").includes("border-2") ? 2 : 1,
    progress: box(len(progress, "h"), 0, radius(progress)),
    menu: box(0, len(menu, "p") ?? 0, radius(menu)),
    menu_shadow: shadow(menu),
    menu_item: box(Math.max(len(item, "min-h") ?? 0, vpad(item) * 2 + itemText.line), hpad(item), radius(item)),
    popover_shadow: shadow(L("cn-popover-content")),
    dialog: box(0, len(dialog, "p") ?? 0, radius(dialog)),
    dialog_shadow: shadow(dialog),
    tabs: box(tabsH, tabsPad, radius(tabs)),
    tab: box(tabsH - 2 * tabsPad, hpad(tab), radius(tab)),
    accordion: box(vpad(acc), len(acc, "px") ?? len(acc, "p") ?? 0, radius(acc)),
  };
}

function rust(v) {
  if (typeof v === "string") return `"${v}"`;
  if (typeof v === "number") {
    if (!Number.isFinite(v)) throw new Error(`bad number ${v}`);
    return num(v);
  }
  if (typeof v === "boolean") return String(v);
  if (Array.isArray(v)) return `[${v.map(rust).join(", ")}]`;
  if ("mul" in v) return `Rad { mul: ${num(v.mul)}, px: ${num(v.px)}, max: ${num(v.max)} }`;
  if ("size" in v) return `Txt { size: ${num(v.size)}, line: ${num(v.line)}, weight: ${num(v.weight)}, track: ${num(v.track)}, upper: ${v.upper} }`;
  if ("var" in v) return `Fill { var: "${v.var}", alpha: ${num(v.alpha)} }`;
  if ("radius" in v && "h" in v) return `Bx { h: ${num(v.h)}, px: ${num(v.px)}, radius: ${rust(v.radius)} }`;
  throw new Error(`can't write ${JSON.stringify(v)}`);
}

const rustStyle = (s) =>
  `    Style {\n${Object.entries(s)
    .map(([k, v]) => `        ${k}: ${rust(v)},`)
    .join("\n")}\n    },`;

// Main --------------------------------------------------------------------------------------

const themes = parseThemes(await get("themes.ts"));
const styles = [];
for (const name of STYLES) styles.push(style(name, parseCss(await get(`styles/style-${name}.css`))));

const out = `//! Generated by tools/gen.mjs from shadcn/ui ${SHA}. Do not edit.
//! Copyright (c) 2023 shadcn, MIT licence (THIRD_PARTY_NOTICES.md).

use super::{Bx, Fill, Rad, Style, ThemeVars, Txt};

#[rustfmt::skip]
pub(crate) static THEME_LIST: &[ThemeVars] = &[
${rustThemes(themes)}
];

#[rustfmt::skip]
pub(crate) static STYLE_LIST: &[Style] = &[
${styles.map(rustStyle).join("\n")}
];
`;
writeFileSync(OUT, out);
console.log(`wrote ${OUT}: ${themes.length} themes, ${styles.length} styles`);
