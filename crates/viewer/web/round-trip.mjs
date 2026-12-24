// The browser's own half of the file controls, run once over a built
// page: a document is given to the page, by its file chooser and then by
// a drop on it, the toolbar's save is pressed, and the file the browser
// saves is compared with the one it was given, byte for byte.
//
//   node round-trip.mjs <site> <document.pncad> [browser executable]
//
// Needs `playwright-core` and a Chromium. The page is one canvas, so the
// save is found by pressing along the toolbar until a download starts:
// where a button stands is not this check's to know. The presses go from
// the right, since New... at the left opens a field that moves the rest.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { basename, extname, join } from "node:path";
import { createRequire } from "node:module";

const { chromium } = createRequire(join(process.cwd(), "x.js"))("playwright-core");
const [site, file, executablePath] = process.argv.slice(2);
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://page").pathname;
  try {
    const body = await readFile(join(site, path === "/" ? "index.html" : path));
    response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "text/html" }).end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((up) => server.listen(0, "127.0.0.1", up));
const browser = await chromium.launch({
  ...(executablePath ? { executablePath } : { channel: "chrome" }),
  args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist"],
});

/** The ways `page` is given `file`. */
const GIVEN = {
  chosen: (page) =>
    page.locator("input[type=file]").setInputFiles(file, { timeout: 60_000 }),
  dropped: async (page) => {
    // The input is the page's own, made once the app has started.
    await page.locator("input[type=file]").waitFor({ state: "attached", timeout: 60_000 });
    const held = [basename(file), (await readFile(file)).toString("base64")];
    const carried = await page.evaluateHandle(([name, text]) => {
      const bytes = Uint8Array.from(atob(text), (each) => each.charCodeAt(0));
      const carried = new DataTransfer();
      carried.items.add(new File([bytes], name));
      return carried;
    }, held);
    for (const event of ["dragover", "drop"]) {
      await page.locator("canvas").dispatchEvent(event, { dataTransfer: carried });
      await page.waitForTimeout(500);
    }
  },
};

/** The file the page saves after it is given `file`, or `null`. */
async function saved(give, settle) {
  const page = await browser.newPage({ viewport: { width: 1400, height: 850 } });
  page.on("pageerror", (error) => console.log(`page error: ${error}`));
  page.on("filechooser", () => {});
  let download = null;
  page.on("download", (started) => (download ??= started));
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  await give(page);
  await page.waitForTimeout(settle);
  for (let x = 700; x > 100 && !download; x -= 20) {
    await page.mouse.click(x, 13, { delay: 100 });
    await page.waitForTimeout(500);
  }
  // A page still loading saves the empty document it started on.
  const took = download?.suggestedFilename() === basename(file);
  const bytes = took ? await readFile(await download.path()) : null;
  await page.close();
  return bytes;
}

const opened = await readFile(file);
for (const [way, give] of Object.entries(GIVEN)) {
  let bytes = null;
  for (const settle of [5_000, 20_000, 60_000]) bytes ??= await saved(give, settle);
  if (bytes === null) throw new Error(`${way}: the page saved no file called ${basename(file)}`);
  if (!bytes.equals(opened)) throw new Error(`${way}: the saved file is not the one opened`);
  console.log(`${basename(file)}, ${way}: opened and saved again, ${bytes.length} bytes, the same`);
}
await browser.close();
server.close();
