import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";
import { createRequire } from "node:module";
const { chromium } = createRequire("/usr/lib/node_modules/x.js")("playwright");
const S = process.argv[2], file = process.argv[3], out = process.argv[4];
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
const server = createServer(async (q, r) => {
  const path = new URL(q.url, "http://page").pathname;
  try { const b = await readFile(join(S, path === "/" ? "index.html" : path)); r.writeHead(200, { "content-type": TYPES[extname(path)] ?? "text/html" }).end(b); } catch { r.writeHead(404).end(); }
});
await new Promise((up) => server.listen(0, "127.0.0.1", up));
const browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist"] });
const ctx = await browser.newContext({ viewport: { width: 1000, height: 700 }, hasTouch: process.argv[6] === "touch", deviceScaleFactor: 1 });
const page = await ctx.newPage();
page.on("pageerror", (e) => console.log("page error: " + e));
page.on("console", (m) => { if (["error", "warning"].includes(m.type())) console.log("console " + m.type() + ": " + m.text().slice(0, 300)); });
await page.goto(`http://127.0.0.1:${server.address().port}/`);
await page.locator("input[type=file]").waitFor({ state: "attached", timeout: 120000 });
await page.locator("input[type=file]").setInputFiles(file);
await page.waitForTimeout(20000);

const wait = (ms) => page.waitForTimeout(ms);
await page.evaluate(() => { window.__n = {}; for (const k of ["mousedown","mousemove","mouseup","touchstart","pointerdown","pointermove"]) document.addEventListener(k, (e) => { const t = k + ">" + e.target.tagName + " b" + e.buttons; window.__n[t] = (window.__n[t] ?? 0) + 1; }, true); });
const same = async (f) => { const a = await page.screenshot(); await f(); await wait(1200); const b = await page.screenshot(); return a.equals(b) ? "unchanged" : "changed"; };
await page.mouse.move(150, 600); await wait(1500);
for (const button of ["left", "middle", "right"]) console.log(button, await same(async () => { await page.mouse.move(150, 600); await wait(200); await page.mouse.down({ button }); await wait(100); for (let i = 1; i <= 20; i++) { await page.mouse.move(150 + 8 * i, 600); await wait(60); } await page.mouse.up({ button }); await wait(100); await page.mouse.move(150, 600); }));
console.log("wheel", await same(async () => { await page.mouse.wheel(0, -240); }));
console.log(JSON.stringify(await page.evaluate(() => window.__n)));
await page.screenshot({ path: `${out}/mouse.png` });
await browser.close(); server.close(); console.log("TOUCHDONE");
