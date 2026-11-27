// UI rules audit over the design playground: text contrast (WCAG 1.4.3), border radii and type
// sizes in use, per section, light and dark. Run the playground first, then:
//   bun scripts/ui-audit.ts [base-url]
import { chromium } from "@playwright/test";

const base = process.argv[2] ?? "http://127.0.0.1:1420";
const SECTIONS = [
  "Bosh sahifa",
  "Modellar",
  "Umumiy",
  "Qoʻshimcha",
  "Dastur haqida",
];

type Finding = {
  text: string;
  ratio: number;
  need: number;
  fg: string;
  bg: string;
  size: number;
};
type Report = {
  fails: Finding[];
  radii: Record<string, number>;
  sizes: Record<string, number>;
};

// Runs in the page: walks visible text and boxes, composites colours over their backgrounds.
const audit = (): Report => {
  // Any CSS colour (rgb, oklch, color-mix…) through a 1px canvas, so HeroUI's OKLCH tokens resolve.
  const ctx = document.createElement("canvas").getContext("2d", {
    willReadFrequently: true,
  })!;
  const parse = (c: string): number[] => {
    if (!c || c === "transparent") return [0, 0, 0, 0];
    ctx.clearRect(0, 0, 1, 1);
    ctx.fillStyle = "rgba(0,0,0,0)";
    ctx.fillStyle = c;
    ctx.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = ctx.getImageData(0, 0, 1, 1).data;
    return [r, g, b, a / 255];
  };
  const over = (top: number[], bottom: number[]) => {
    const a = top[3] + bottom[3] * (1 - top[3]);
    if (a === 0) return [0, 0, 0, 0];
    return [0, 1, 2]
      .map((i) => (top[i] * top[3] + bottom[i] * bottom[3] * (1 - top[3])) / a)
      .concat(a);
  };
  const bgOf = (el: Element | null): number[] => {
    const chain: number[][] = [];
    for (let e = el; e; e = e.parentElement) {
      const c = parse(getComputedStyle(e).backgroundColor);
      if (c[3] > 0) chain.push(c);
      if (c[3] >= 1) break;
    }
    let acc = [255, 255, 255, 1];
    for (let i = chain.length - 1; i >= 0; i--) acc = over(chain[i], acc);
    return acc;
  };
  const lum = (c: number[]) => {
    const f = (v: number) => {
      v /= 255;
      return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    };
    return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]);
  };
  const ratio = (a: number[], b: number[]) => {
    const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
    return (x + 0.05) / (y + 0.05);
  };
  const hex = (c: number[]) =>
    "#" +
    c
      .slice(0, 3)
      .map((v) => Math.round(v).toString(16).padStart(2, "0"))
      .join("");
  const fails: Finding[] = [];
  const radii: Record<string, number> = {};
  const sizes: Record<string, number> = {};
  const visible = (el: Element) => {
    const r = el.getBoundingClientRect();
    const s = getComputedStyle(el);
    return (
      r.width > 0 &&
      r.height > 0 &&
      s.visibility !== "hidden" &&
      Number(s.opacity) > 0.05 &&
      r.bottom > 0 &&
      r.top < innerHeight
    );
  };
  for (const el of Array.from(document.querySelectorAll("body *"))) {
    if (!visible(el)) continue;
    const s = getComputedStyle(el);
    const r = s.borderTopLeftRadius;
    if (r && r !== "0px") radii[r] = (radii[r] ?? 0) + 1;
    const own = Array.from(el.childNodes).some(
      (n) => n.nodeType === 3 && n.textContent!.trim().length > 0,
    );
    if (!own) continue;
    const size = parseFloat(s.fontSize);
    sizes[s.fontSize] = (sizes[s.fontSize] ?? 0) + 1;
    const bg = bgOf(el);
    const fg = over(parse(s.color), bg);
    const bold = Number(s.fontWeight) >= 700;
    const need = size >= 24 || (bold && size >= 18.66) ? 3 : 4.5;
    // Disabled controls are exempt (WCAG 1.4.3).
    if (el.closest("[disabled], [aria-disabled='true']")) continue;
    const k = ratio(fg, bg);
    if (k < need)
      fails.push({
        text: el.textContent!.trim().slice(0, 40),
        ratio: Math.round(k * 100) / 100,
        need,
        fg: hex(fg),
        bg: hex(bg),
        size,
      });
  }
  return { fails, radii, sizes };
};

const browser = await chromium.launch({ channel: "chrome" });
const all: Record<string, Report> = {};
for (const theme of ["light", "dark"] as const) {
  const page = await browser.newPage({
    viewport: { width: 1180, height: 780 },
    colorScheme: theme,
  });
  for (const name of SECTIONS) {
    await page.goto(`${base}/playground.html?theme=${theme}`);
    await page.getByRole("button", { name, exact: true }).click();
    await page.mouse.move(1, 1);
    await page.waitForTimeout(600);
    all[`${theme} · ${name}`] = await page.evaluate(audit);
  }
  await page.goto(`${base}/playground.html?theme=${theme}&empty`);
  await page.waitForTimeout(1200);
  all[`${theme} · empty Home`] = await page.evaluate(audit);
  await page.close();
}
await browser.close();

const radii: Record<string, number> = {};
const sizes: Record<string, number> = {};
let failCount = 0;
for (const [where, r] of Object.entries(all)) {
  for (const [k, v] of Object.entries(r.radii)) radii[k] = (radii[k] ?? 0) + v;
  for (const [k, v] of Object.entries(r.sizes)) sizes[k] = (sizes[k] ?? 0) + v;
  const seen = new Set<string>();
  for (const f of r.fails) {
    const key = `${f.text}|${f.fg}|${f.bg}`;
    if (seen.has(key)) continue;
    seen.add(key);
    failCount++;
    console.log(
      `FAIL ${where}: "${f.text}" ${f.ratio}:1 < ${f.need} (${f.fg} on ${f.bg}, ${f.size}px)`,
    );
  }
}
console.log(`\ncontrast failures: ${failCount}`);
console.log(
  "radii in use:",
  Object.entries(radii)
    .sort((a, b) => parseFloat(a[0]) - parseFloat(b[0]))
    .map(([k, v]) => `${k}×${v}`)
    .join("  "),
);
console.log(
  "font sizes in use:",
  Object.entries(sizes)
    .sort((a, b) => parseFloat(a[0]) - parseFloat(b[0]))
    .map(([k, v]) => `${k}×${v}`)
    .join("  "),
);
