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
const ctx = await browser.newContext({ viewport: { width: 1000, height: 700 }, hasTouch: true, deviceScaleFactor: 1 });
const page = await ctx.newPage();
page.on("pageerror", (e) => console.log("page error: " + e));
page.on("console", (m) => { if (["error", "warning"].includes(m.type())) console.log("console " + m.type() + ": " + m.text().slice(0, 300)); });
await page.goto(`http://127.0.0.1:${server.address().port}/`);
await page.locator("input[type=file]").waitFor({ state: "attached", timeout: 120000 });
await page.locator("input[type=file]").setInputFiles(file);
await page.waitForTimeout(20000);
const cdp = await ctx.newCDPSession(page);
const send = (type, pts) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: pts.map(([id, x, y]) => ({ id, x, y })) });
const wait = (ms) => page.waitForTimeout(ms);
let shot = 0;
const snap = async (name) => { await wait(1200); await page.screenshot({ path: `${out}/${String(shot++).padStart(2, "0")}-${name}.png` }); console.log("shot " + name); };
const [cx, cy] = (process.argv[5] ?? "560,360").split(",").map(Number);
await snap("start");
// path(t) gives the fingers' places.
const go = async (path, n = 25, ms = 30, end = true) => {
  const at = (t) => path(t).map(([x, y], i) => [i, x, y]);
  await send("touchStart", [at(0)[0]]); if (path(0).length > 1) await send("touchStart", at(0));
  for (let i = 1; i <= n; i++) { await send("touchMove", at(i / n)); await wait(ms); }
  if (end) await send("touchEnd", []);
};
const pair = (h0, h1, a0, a1, dx = 0, dy = 0, ox = 0, oy = 0) => (t) => { const h = h0 + (h1 - h0) * t, a = a0 + (a1 - a0) * t, x = cx + ox + dx * t, y = cy + oy + dy * t; return [[x - h * Math.cos(a), y - h * Math.sin(a)], [x + h * Math.cos(a), y + h * Math.sin(a)]]; };
await go((t) => [[cx, cy], ].map(([x, y]) => [x + 120 * t, y + 60 * t])); await snap("one-finger-120-60");
await go((t) => [[cx, cy], ].map(([x, y]) => [x - 120 * t, y - 60 * t])); await snap("and-back");
await go(pair(80, 80, 0, 0, 0, 110)); await snap("tilt-down-110");
await go(pair(80, 80, 0, 0, 0, -110)); await snap("tilt-back");
await go(pair(80, 80, 0, 0.8)); await snap("twist-46-deg-clockwise");
await go(pair(80, 80, 0, -0.8)); await snap("twist-back");
await go(pair(50, 100, 0.4, 0.4, 0, 0, 90, -60)); await snap("pinch-x2-about-right-and-above");
await go(pair(100, 50, 0.4, 0.4, 0, 0, 90, -60)); await snap("pinch-back");
await go((t) => [[cx, cy]], 1, 60); await snap("tap");
// A cancel, then a tap on the panel at the left.
await go((t) => [[cx + 100 * t, cy]], 10, 30, false); await send("touchCancel", []); await snap("cancelled");
await send("touchStart", [[0, 60, 300]]); await wait(60); await send("touchEnd", []); await snap("tap-on-the-side");
await page.mouse.move(cx, cy); await page.mouse.down(); for (let i = 1; i <= 15; i++) { await page.mouse.move(cx + 8 * i, cy); await wait(20); } await page.mouse.up(); await snap("mouse-drag-120");
await browser.close(); server.close(); console.log("TOUCHDONE");
