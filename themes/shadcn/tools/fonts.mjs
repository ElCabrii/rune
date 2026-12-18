// Generate src/fonts.rs from shadcn b19754fa65a9b47d361d1c4c3d4167505fdaf41c
// and google/fonts ff5f6bca9517e1875f133deba6cc680c1212a936.
// Run from the repository root: node themes/shadcn/tools/fonts.mjs
import { createHash } from "node:crypto"
import { writeFile } from "node:fs/promises"

const shadcn = "b19754fa65a9b47d361d1c4c3d4167505fdaf41c"
const google = "ff5f6bca9517e1875f133deba6cc680c1212a936"
// Explicit paths make both the choice of face and the output independent of directory ordering.
const paths = [
  ["inter", "ofl/inter/Inter[opsz,wght].ttf"],
  ["noto-sans", "ofl/notosans/NotoSans[wdth,wght].ttf"],
  ["nunito-sans", "ofl/nunitosans/NunitoSans[YTLC,opsz,wdth,wght].ttf"],
  ["figtree", "ofl/figtree/Figtree[wght].ttf"],
  ["roboto", "ofl/roboto/Roboto[wdth,wght].ttf"],
  ["raleway", "ofl/raleway/Raleway[wght].ttf"],
  ["dm-sans", "ofl/dmsans/DMSans[opsz,wght].ttf"],
  ["public-sans", "ofl/publicsans/PublicSans[wght].ttf"],
  ["outfit", "ofl/outfit/Outfit[wght].ttf"],
  ["jetbrains-mono", "ofl/jetbrainsmono/JetBrainsMono[wght].ttf"],
  ["geist", "ofl/geist/Geist[wght].ttf"],
  ["geist-mono", "ofl/geistmono/GeistMono[wght].ttf"],
  ["lora", "ofl/lora/Lora[wght].ttf"],
  ["merriweather", "ofl/merriweather/Merriweather[opsz,wdth,wght].ttf"],
  ["playfair-display", "ofl/playfairdisplay/PlayfairDisplay[wght].ttf"],
  ["noto-serif", "ofl/notoserif/NotoSerif[wdth,wght].ttf"],
  ["roboto-slab", "apache/robotoslab/RobotoSlab[wght].ttf"],
  ["oxanium", "ofl/oxanium/Oxanium[wght].ttf"],
  ["manrope", "ofl/manrope/Manrope[wght].ttf"],
  ["space-grotesk", "ofl/spacegrotesk/SpaceGrotesk[wght].ttf"],
  ["montserrat", "ofl/montserrat/Montserrat[wght].ttf"],
  ["ibm-plex-sans", "ofl/ibmplexsans/IBMPlexSans[wdth,wght].ttf"],
  ["source-sans-3", "ofl/sourcesans3/SourceSans3[wght].ttf"],
  ["instrument-sans", "ofl/instrumentsans/InstrumentSans[wdth,wght].ttf"],
  ["eb-garamond", "ofl/ebgaramond/EBGaramond[wght].ttf"],
  ["instrument-serif", "ofl/instrumentserif/InstrumentSerif-Regular.ttf"],
]

async function download(url) {
  const response = await fetch(url)
  if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`)
  return Buffer.from(await response.arrayBuffer())
}

function familyName(font) {
  const count = font.readUInt16BE(4)
  let offset
  let tableLength
  for (let i = 0; i < count; i++) {
    const p = 12 + i * 16
    if (font.toString("ascii", p, p + 4) === "name") {
      offset = font.readUInt32BE(p + 8)
      tableLength = font.readUInt32BE(p + 12)
      break
    }
  }
  if (offset === undefined || offset + tableLength > font.length) throw new Error("Missing or invalid name table")
  const table = font.subarray(offset, offset + tableLength)
  const records = table.readUInt16BE(2)
  const strings = table.readUInt16BE(4)
  for (const id of [16, 1]) {
    const matches = []
    for (let i = 0; i < records; i++) {
      const p = 6 + i * 12
      const platform = table.readUInt16BE(p)
      const encoding = table.readUInt16BE(p + 2)
      const language = table.readUInt16BE(p + 4)
      if (platform !== 3 || ![1, 10].includes(encoding) || table.readUInt16BE(p + 6) !== id) continue
      const length = table.readUInt16BE(p + 8)
      const start = strings + table.readUInt16BE(p + 10)
      if (!length || length % 2 || start + length > table.length) throw new Error("Invalid name record")
      const text = new TextDecoder("utf-16be", { fatal: true }).decode(table.subarray(start, start + length))
      if (text.trim()) matches.push({ language, text })
    }
    if (matches.length) return (matches.find(x => x.language === 0x409) ?? matches[0]).text
  }
  throw new Error("No Windows Unicode family name")
}

const definitions = (await download(`https://raw.githubusercontent.com/shadcn-ui/ui/${shadcn}/apps/v4/lib/font-definitions.ts`)).toString()
const entries = [...definitions.matchAll(/\{\s*name: "([^"]+)",\s*title: "([^"]+)",\s*type: "(sans|serif|mono)"/g)]
const byName = new Map(entries.map(([, name, title, type]) => [name, { title, type }]))
if (byName.size !== 26 || entries.length !== 26 || paths.length !== 26 || new Set(paths.map(([n]) => n)).size !== 26) {
  throw new Error("Unexpected font definitions")
}

const licenses = { ofl: ["OFL", "OFL-1.1"], apache: ["APACHE2", "Apache-2.0"], ufl: ["UFL", "UFL-1.0"] }
const fonts = await Promise.all(paths.map(async ([name, path]) => {
  const definition = byName.get(name)
  if (!definition) throw new Error(`Missing shadcn font ${name}`)
  const [directory, folder, file] = path.split("/")
  const license = licenses[directory]
  if (!license) throw new Error(`Unknown license directory ${directory}`)
  const root = `https://raw.githubusercontent.com/google/fonts/${google}/`
  const url = root + path.split("/").map(encodeURIComponent).join("/")
  const [font, metadata] = await Promise.all([
    download(url),
    download(`${root}${directory}/${folder}/METADATA.pb`),
  ])
  const meta = metadata.toString()
  if (!new RegExp(`^license: "${license[0]}"$`, "m").test(meta) ||
      !meta.includes(`filename: "${file}"`)) throw new Error(`Metadata mismatch: ${path}`)
  return { name, ...definition, family: familyName(font), url, sha256: createHash("sha256").update(font).digest("hex"), bytes: font.length, license: license[1] }
}))

const quote = value => JSON.stringify(value)
const rows = fonts.map(f => `    FontFile {
        name: ${quote(f.name)},
        title: ${quote(f.title)},
        kind: FontKind::${f.type[0].toUpperCase() + f.type.slice(1)},
        family: ${quote(f.family)},
        url: ${quote(f.url)},
        sha256: ${quote(f.sha256)},
        bytes: ${f.bytes},
        license: ${quote(f.license)},
    },`).join("\n")

const output = `//! Generated by tools/fonts.mjs. Do not edit.

/// Whether a font is a sans, serif or monospace face (shadcn's font picker groups).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontKind {
    Sans,
    Serif,
    Mono,
}

/// Where one of shadcn's fonts comes from: a file in Google Fonts' repository, pinned to a commit
/// and checked by SHA-256.
#[derive(Debug)]
pub struct FontFile {
    /// shadcn's name (\`"inter"\`), as in [\`crate::FONTS\`].
    pub name: &'static str,
    /// shadcn's title (\`"Inter"\`).
    pub title: &'static str,
    pub kind: FontKind,
    /// The family name the file registers, for \`rune::Family::Named\`.
    pub family: &'static str,
    pub url: &'static str,
    /// Lowercase hex SHA-256 of the file.
    pub sha256: &'static str,
    pub bytes: u64,
    /// SPDX identifier of the font's licence.
    pub license: &'static str,
}

/// Every font in [\`crate::FONTS\`] order.
pub static FONT_FILES: [FontFile; 26] = [
${rows}
];

/// The file for shadcn's font \`name\`.
pub fn font_file(name: &str) -> Option<&'static FontFile> {
    FONT_FILES.iter().find(|f| f.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_files_match_presets_and_have_integrity_metadata() {
        assert_eq!(FONT_FILES.len(), 26);
        assert_eq!(FONT_FILES.iter().map(|f| f.name).collect::<Vec<_>>(), crate::FONTS);
        for font in &FONT_FILES {
            assert_eq!(font.sha256.len(), 64);
            assert!(font.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert!(font.url.starts_with("https://raw.githubusercontent.com/google/fonts/"));
        }
    }
}
`
await writeFile("themes/shadcn/src/fonts.rs", output)
console.log(`Generated ${fonts.length} fonts, ${fonts.reduce((n, f) => n + f.bytes, 0)} bytes total`)
