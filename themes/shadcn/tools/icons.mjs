// Generate Rune icons from shadcn b19754fa65a9b47d361d1c4c3d4167505fdaf41c
// and the exact npm versions below. Run: node themes/shadcn/tools/icons.mjs
import { execFileSync } from "node:child_process"
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { pathToFileURL } from "node:url"

const versions = {
  lucide: ["lucide-static", "0.468.0", "ISC"],
  hugeicons: ["@hugeicons/core-free-icons", "4.5.0", "MIT"],
  tabler: ["@tabler/icons", "3.31.0", "MIT"],
  phosphor: ["@phosphor-icons/core", "2.1.1", "MIT"],
  remixicon: ["remixicon", "4.6.0", "Apache-2.0"],
}
const libraries = Object.keys(versions)
const variants = `Activity ArrowLeft ArrowLeftRight ArrowRight Bell BookOpen Building2 Car Check ChevronDown ChevronLeft ChevronRight ChevronUp CircleAlert CircleCheck CircleHelp CircleX Coffee Copy CreditCard Eye EyeOff FileBarChart FileText Info LayoutDashboard Loader2 Lock LockOpen Menu MessageSquare Minus Moon MoreHorizontal OctagonX Paintbrush PieChart Plus Search Settings Share Shield ShoppingBag ShoppingCart Sun Target Thermometer Timer Trash TrendingUp TriangleAlert Tv User Volume2 Wallet X`.split(" ")
const files = [
  ...`contribution-history empty-distribute-track dividend-income syncing-state payout-threshold claimable-balance preferences kitchen-island savings-targets recent-transactions sidebar-nav faq`.split(" ").map(x => `registry/bases/base/blocks/preview-02/cards/${x}.tsx`),
  ...`style-overview typography-specimen icon-preview-grid ui-elements environment-variables bar-chart-card`.split(" ").map(x => `registry/bases/base/blocks/preview/cards/${x}.tsx`),
  "app/(app)/(create)/components/picker.tsx",
  ...`select checkbox dialog accordion dropdown-menu radio-group input-group tabs toggle-group sonner native-select`.split(" ").map(x => `registry/bases/base/ui/${x}.tsx`),
]
// Values are in ICON_LIBRARIES order; missing mappings and one upstream correction.
const manual = {
  // shadcn's ActivityIcon does not exist in Phosphor.
  Activity: ["ActivityIcon", "ActivityIcon", "IconActivity", "HeartbeatIcon", "RiPulseLine"],
  ArrowLeftRight: ["ArrowLeftRightIcon", "ArrowLeftRightIcon", "IconArrowsLeftRight", "ArrowsLeftRightIcon", "RiArrowLeftRightLine"],
  Bell: ["BellIcon", "Notification01Icon", "IconBell", "BellIcon", "RiNotificationLine"],
  BookOpen: ["BookOpenIcon", "BookOpen01Icon", "IconBook", "BookOpenIcon", "RiBookOpenLine"],
  Building2: ["Building2Icon", "Building02Icon", "IconBuilding", "BuildingsIcon", "RiBuildingLine"],
  ChevronLeft: ["ChevronLeftIcon", "ArrowLeft01Icon", "IconChevronLeft", "CaretLeftIcon", "RiArrowLeftSLine"],
  CircleX: ["CircleXIcon", "CancelCircleIcon", "IconCircleX", "XCircleIcon", "RiCloseCircleLine"],
  CircleCheck: ["CircleCheckIcon", "CheckmarkCircle01Icon", "IconCircleCheck", "CheckCircleIcon", "RiCheckboxCircleLine"],
  CircleHelp: ["CircleHelpIcon", "HelpCircleIcon", "IconHelpCircle", "QuestionIcon", "RiQuestionLine"],
  CreditCard: ["CreditCardIcon", "CreditCardIcon", "IconCreditCard", "CreditCardIcon", "RiBankCardLine"],
  Eye: ["EyeIcon", "ViewIcon", "IconEye", "EyeIcon", "RiEyeLine"],
  EyeOff: ["EyeOffIcon", "ViewOffIcon", "IconEyeOff", "EyeSlashIcon", "RiEyeOffLine"],
  FileBarChart: ["FileBarChartIcon", "FileChartColumnIncreasingIcon", "IconFileAnalytics", "ChartBarIcon", "RiFileChartLine"],
  FileText: ["FileTextIcon", "File01Icon", "IconFileText", "FileTextIcon", "RiFileTextLine"],
  Info: ["InfoIcon", "InformationCircleIcon", "IconInfoCircle", "InfoIcon", "RiInformationLine"],
  LayoutDashboard: ["LayoutDashboardIcon", "DashboardSquare01Icon", "IconDashboard", "SquaresFourIcon", "RiDashboardLine"],
  Lock: ["LockIcon", "LockIcon", "IconLock", "LockIcon", "RiLockLine"],
  LockOpen: ["LockOpenIcon", "LockOpenIcon", "IconLockOpen", "LockOpenIcon", "RiLockUnlockLine"],
  MessageSquare: ["MessageSquareIcon", "Message01Icon", "IconMessage", "ChatIcon", "RiMessageLine"],
  Menu: ["MenuIcon", "Menu01Icon", "IconMenu2", "ListIcon", "RiMenuLine"],
  Moon: ["MoonIcon", "Moon02Icon", "IconMoon", "MoonIcon", "RiMoonLine"],
  OctagonX: ["OctagonXIcon", "OctagonXIcon", "IconSquareX", "XSquareIcon", "RiCloseCircleLine"],
  Paintbrush: ["PaintbrushIcon", "PaintBrush01Icon", "IconBrush", "PaintBrushIcon", "RiBrushLine"],
  PieChart: ["PieChartIcon", "PieChartIcon", "IconChartPie", "ChartPieIcon", "RiPieChartLine"],
  Shield: ["ShieldIcon", "Shield01Icon", "IconShield", "ShieldIcon", "RiShieldLine"],
  Target: ["TargetIcon", "Target01Icon", "IconTarget", "TargetIcon", "RiFocus3Line"],
  TrendingUp: ["TrendingUpIcon", "ChartIncreaseIcon", "IconTrendingUp", "TrendUpIcon", "RiLineChartLine"],
  TriangleAlert: ["TriangleAlertIcon", "Alert02Icon", "IconAlertTriangle", "WarningIcon", "RiAlertLine"],
  User: ["UserIcon", "UserIcon", "IconUser", "UserIcon", "RiUserLine"],
}

const tmp = mkdtempSync(join(tmpdir(), "rune-shadcn-icons-"))
try {
  execFileSync("pnpm", ["add", "--dir", tmp, ...Object.values(versions).map(([name, version]) => `${name}@${version}`)], { stdio: "inherit" })
  const root = join(tmp, "node_modules")
  const mappings = new Map(Object.entries(manual))
  const base = "https://raw.githubusercontent.com/shadcn-ui/ui/b19754fa65a9b47d361d1c4c3d4167505fdaf41c/apps/v4/"
  for (const file of files) {
    const response = await fetch(base + file)
    if (!response.ok) throw Error(`${file}: HTTP ${response.status}`)
    const text = await response.text()
    // Restrict matches to an individual JSX tag or object literal, never across blocks.
    for (const block of text.matchAll(/<IconPlaceholder\b[^>]*\/>|{[^{}]*}/gs)) {
      const values = Object.fromEntries([...block[0].matchAll(/\b(lucide|hugeicons|tabler|phosphor|remixicon)\s*(?:=|:)\s*["']([^"']+)["']/g)].map(m => [m[1], m[2]]))
      if (libraries.every(lib => values[lib])) {
        const key = values.lucide.replace(/Icon$/, "")
        if (!mappings.has(key)) mappings.set(key, libraries.map(lib => values[lib]))
      }
    }
  }
  const missing = variants.filter(v => !mappings.has(v))
  if (missing.length) throw Error(`Missing mappings: ${missing.join(", ")}`)
  const kebab = s => s.replace(/([a-z0-9])([A-Z])/g, "$1-$2").replace(/([A-Z])([A-Z][a-z])/g, "$1-$2").toLowerCase()
  const lucideExports = readFileSync(join(root, "lucide-static/dist/esm/lucide-static.js"), "utf8")
  const aliases = new Map()
  for (const line of lucideExports.split("\n")) {
    const path = line.match(/from '\.\/icons\/([^']+)\.js'/)?.[1]
    if (path) for (const m of line.matchAll(/default as (\w+)/g)) aliases.set(m[1], path)
  }
  const hugeAliases = new Map()
  for (const line of readFileSync(join(root, versions.hugeicons[0], "dist/esm/index.js"), "utf8").split("\n")) {
    const path = line.match(/from '\.\/([^']+\.js)'/)?.[1]
    if (path) for (const m of line.matchAll(/default as (\w+)/g)) hugeAliases.set(m[1], path)
  }
  const remixPaths = new Map()
  for (const dir of readdirSync(join(root, "remixicon/icons"))) {
    for (const file of readdirSync(join(root, "remixicon/icons", dir))) {
      if (file.endsWith(".svg")) remixPaths.set(file, join(root, "remixicon/icons", dir, file))
    }
  }
  const output = join("themes", "shadcn", "src", "icons")
  for (const [index, lib] of libraries.entries()) {
    const [pkg, version, license] = versions[lib]
    const meta = JSON.parse(readFileSync(join(root, pkg, "package.json")))
    if (meta.license !== license) throw Error(`${pkg}: expected ${license} licence, got ${meta.license}`)
    const entries = []
    for (const variant of variants) {
      const name = mappings.get(variant)[index]
      let svg
      if (lib === "hugeicons") {
        const file = hugeAliases.get(name)
        if (!file) throw Error(`No SVG for ${lib} ${name} (${variant})`)
        const path = join(root, pkg, "dist/esm", file)
        const nodes = (await import(pathToFileURL(path))).default
        svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">${nodes.map(([tag, attrs]) => `<${tag} ${Object.entries(attrs).filter(([key]) => key !== "key").map(([key, value]) => `${key.replace(/[A-Z]/g, c => "-" + c.toLowerCase())}="${String(value).replaceAll("&", "&amp;").replaceAll('"', "&quot;")}"`).join(" ")}/>`).join("")}</svg>`
      } else {
        let path
        if (lib === "lucide") path = join(root, pkg, "icons", `${aliases.get(name.replace(/Icon$/, ""))}.svg`)
        if (lib === "tabler") path = join(root, pkg, "icons/outline", `${kebab(name.replace(/^Icon/, "")).replace(/([a-z])(\d)/g, "$1-$2")}.svg`)
        if (lib === "phosphor") path = join(root, pkg, "assets/regular", `${kebab(name.replace(/Icon$/, ""))}.svg`)
        if (lib === "remixicon") path = remixPaths.get(`${kebab(name.replace(/^Ri/, "")).replace(/([a-z])(\d)/g, "$1-$2")}.svg`)
        if (!path) throw Error(`No SVG for ${lib} ${name} (${variant})`)
        try { svg = readFileSync(path, "utf8") } catch { throw Error(`No SVG for ${lib} ${name} (${variant}): ${path}`) }
      }
      svg = svg.replace(/<\?xml[^?]*\?>/g, "").replace(/<!--[\s\S]*?-->/g, "").trim()
        .replace(/\s+class="[^"]*"/g, "").replace(/<svg\b[^>]*>/, root => root.replace(/\s+(width|height)="[^"]*"/g, ""))
        .replace(/>\s+</g, "><").replace(/\s+/g, " ")
      if (!svg.startsWith("<svg") || !svg.includes("viewBox=")) throw Error(`Invalid SVG for ${lib} ${name}`)
      entries.push(`    Icon::svg(${JSON.stringify(name)}, ${JSON.stringify(svg)}),`)
    }
    writeFileSync(join(output, `${lib}.rs`), `//! Generated by tools/icons.mjs. Do not edit.\n//! ${pkg} ${version}, ${license}.\n\nuse rune::Icon;\n\n#[rustfmt::skip]\npub(super) static ICONS: [Icon; ${variants.length}] = [\n${entries.join("\n")}\n];\n`)
  }
  const enumLines = variants.map(v => `    ${v},`).join("\n")
  const allLines = variants.map(v => `        Ic::${v},`).join("\n")
  const names = variants.map(v => `            Ic::${v} => "${v}",`).join("\n")
  writeFileSync(join(output, "mod.rs"), `//! Generated by tools/icons.mjs. Do not edit.\n//! Sources: shadcn/ui (MIT), and icon packages as documented in each module.\n\nuse rune::Icon;\n\n${libraries.map(lib => `mod ${lib};`).join("\n")}\n\n/// One icon, named after its Lucide name, available in every icon library.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Ic {\n${enumLines}\n}\n\nimpl Ic {\n    /// All available icons, in table order.\n    pub const ALL: [Ic; ${variants.length}] = [\n${allLines}\n    ];\n\n    /// The Lucide name without its Icon suffix.\n    pub fn name(self) -> &'static str {\n        match self {\n${names}\n        }\n    }\n}\n\n/// \`ic\` drawn from \`library\`, an index into [\`crate::ICON_LIBRARIES\`].\npub fn icon(library: usize, ic: Ic) -> &'static Icon {\n    let icons = match library {\n${libraries.slice(1).map((lib, i) => `        ${i + 1} => &${lib}::ICONS,`).join("\n")}\n        _ => &lucide::ICONS,\n    };\n    &icons[ic as usize]\n}\n\n#[cfg(test)]\nmod tests;\n`)
} finally {
  rmSync(tmp, { recursive: true, force: true })
}
