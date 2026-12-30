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

const mouse = async (dx) => { await page.mouse.move(200, 600); await wait(100); await page.mouse.down(); for (let i = 1; i <= 15; i++) { await page.mouse.move(200 + dx / 15 * i, 600); await wait(40); } await page.mouse.up(); await wait(200); await page.mouse.move(200, 640); };
const tap = async (x, y) => { await send("touchStart", [[0, x, y]]); await wait(80); await send("touchEnd", []); };
await mouse(120); await snap("mouse-drag-first");
await mouse(-120); await snap("mouse-back");
await tap(445, 330); await snap("tap-on-ring");
await tap(100, 600); await snap("tap-on-nothing");
await mouse(120); await snap("mouse-drag-after-taps");
await mouse(-120); await snap("mouse-back-2");
await tap(445, 330); await snap("tap-on-ring-again");
await go((t) => [[330 + 60 * t, 600]], 10, 30, false); await send("touchCancel", []); await snap("cancelled");
await tap(800, 500); await snap("tap-on-panel-after-cancel");
await go((t) => [[330 + 60 * t, 600]], 10, 30, false); await send("touchCancel", []); await snap("cancelled-2");
await go((t) => [[800 - 60 * t, 200]], 10, 30); await snap("drag-on-graph-after-cancel");
await mouse(120); await snap("mouse-after-cancel");
await go(pair(60, 120, 0.3, 1.0, 40, 20)); await snap("pinch-and-twist");
await send("touchStart", [[0, 300, 300]]); await send("touchStart", [[0, 300, 300], [1, 400, 300]]); await send("touchStart", [[0, 300, 300], [1, 400, 300], [2, 350, 400]]); await wait(100); await send("touchMove", [[0, 250, 300], [1, 450, 300], [2, 350, 420]]); await wait(100); await send("touchEnd", []); await snap("three-fingers");
await tap(445, 330); await snap("tap-last");
await browser.close(); server.close(); console.log("TOUCHDONE");
