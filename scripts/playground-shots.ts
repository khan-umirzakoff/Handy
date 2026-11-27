// Screenshot every Hub section from the design playground, light and dark.
// Usage: bun run dev (or vite on another port), then
//   bun scripts/playground-shots.ts <out-dir> [base-url]
import { chromium } from "@playwright/test";
import { mkdirSync } from "fs";

const out = process.argv[2] ?? "playground-shots";
const base = process.argv[3] ?? "http://127.0.0.1:1420";
mkdirSync(out, { recursive: true });

const SECTIONS = [
  "Bosh sahifa",
  "Modellar",
  "Umumiy",
  "Qoʻshimcha",
  "Dastur haqida",
];

const browser = await chromium.launch({ channel: "chrome" });
const RUNS = [
  { theme: "light", w: 1180, h: 780, tag: "" },
  { theme: "dark", w: 1180, h: 780, tag: "" },
  // The window's minimum size: everything must still read here.
  { theme: "light", w: 720, h: 600, tag: "-small" },
] as const;
for (const { theme, w, h, tag } of RUNS) {
  const page = await browser.newPage({
    viewport: { width: w, height: h },
    deviceScaleFactor: 2,
    colorScheme: theme,
  });
  for (const [i, name] of SECTIONS.entries()) {
    await page.goto(`${base}/playground.html?theme=${theme}`);
    await page.getByRole("button", { name, exact: true }).click();
    await page.mouse.move(1, 1);
    await page.waitForTimeout(700);
    await page.screenshot({
      path: `${out}/${i}-${name.replace(/\W+/g, "")}-${theme}${tag}.png`,
    });
  }
  await page.goto(`${base}/playground.html?theme=${theme}&empty`);
  await page.waitForTimeout(2600);
  await page.screenshot({ path: `${out}/5-empty-${theme}${tag}.png` });
  await page.goto(`${base}/playground.html?theme=${theme}`);
  await page.waitForTimeout(800);
  await page.locator("li").nth(2).hover();
  await page.screenshot({ path: `${out}/6-home-hover-${theme}${tag}.png` });
  await page.close();
}
await browser.close();
console.log("shots in", out);
