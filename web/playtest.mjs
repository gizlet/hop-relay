import { chromium } from "playwright";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";

const sdk = process.env.GIZLET_INPUT_SDK;
if (!sdk) throw Error("Set GIZLET_INPUT_SDK to gizlet/device-input's web/src, or run ./scripts/dev.sh test-web");

async function routeSdk(page) {
  await page.route("https://gizlet.io/sdk/input/**", async route => {
    const file = new URL(route.request().url()).pathname.replace(/^\/sdk\/input\/(?:\d+\.\d+\.\d+\/)?/, "");
    const body = await readFile(join(sdk, file === "1.js" ? "index.js" : file));
    await route.fulfill({ body, contentType: "text/javascript", headers: { "access-control-allow-origin": "*" } });
  });
}

const types = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://localhost").pathname;
  const sdkFile = /^\/sdk\/input\/(?:\d+\.\d+\.\d+\/)?([\w.-]+\.js)$/.exec(path)?.[1];
  if (sdkFile) {
    try {
      const body = await readFile(join(sdk, sdkFile === "1.js" ? "index.js" : sdkFile));
      response.writeHead(200, { "Content-Type": "text/javascript", "Access-Control-Allow-Origin": "*" });
      return response.end(body);
    } catch { return response.writeHead(404).end(); }
  }
  const name = path === "/hop-relay/" ? "index.html" : /^\/hop-relay\/([\w.-]+)$/.exec(path)?.[1];
  try {
    if (!name || !types[extname(name)]) throw Error();
    const bytes = await readFile(new URL(`../dist/web/${name}`, import.meta.url));
    response.writeHead(200, { "Content-Type": types[extname(name)], "Access-Control-Allow-Origin": "*" });
    response.end(bytes);
  } catch { response.writeHead(404).end(); }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage({ viewport: { width: 560, height: 700 }, hasTouch: true, deviceScaleFactor: 2 });
  await page.addInitScript(() => window.addEventListener("gizlet:resize", event => { window.lastScreenResize = event.detail; }));
  if (!process.argv[2]) await page.addInitScript(() => { globalThis.hrReplay = true; });
  await routeSdk(page);
  page.on("pageerror", error => console.error(error.message));
  const address = process.argv[2] ?? `http://127.0.0.1:${server.address().port}/hop-relay/`;
  await page.goto(address);
  const screen = name => page.locator(`canvas[data-screen="${name}"]`).waitFor({ timeout: name === "Clear" ? 180_000 : 60_000 });
  const press = async key => {
    await page.keyboard.down(key);
    await page.waitForTimeout(300);
    await page.keyboard.up(key);
    await page.waitForTimeout(300);
  };
  await screen("Title");
  await page.locator("canvas").click();
  await press("KeyO");
  const savedLanguage = () => page.evaluate(() => localStorage.getItem("io.gizlet.hop-relay.progress.v1")?.match(/^lang (\w+)/m)?.[1]);
  const firstLanguage = await savedLanguage();
  if (!firstLanguage) throw Error("Language change was not saved");
  await page.reload();
  await screen("Title");
  await page.locator("canvas").click();
  await press("KeyO");
  if (await savedLanguage() === firstLanguage) throw Error("Language was not restored after reload");
  const toggle = page.locator("#key-labels");
  await toggle.click();
  await page.locator('[data-button="a"] kbd').waitFor({ state: "visible" });
  await press("KeyK");
  await screen("Stages");
  await press("KeyJ");
  await screen("Title");
  await toggle.press("Enter");
  await page.locator('[data-button="a"] kbd').waitFor({ state: "hidden" });
  await page.getByRole("button", { name: "A", exact: true }).click({ delay: 300 });
  await screen("Stages");
  await page.getByRole("button", { name: "B", exact: true }).click({ delay: 300 });
  await screen("Title");
  for (const next of ["Stages", "Play"]) {
    await press("Enter");
    await screen(next);
    console.log(next);
  }
  await screen("Clear");
  console.log("Cleared Stage 1 in standalone web build");
} finally {
  await browser.close();
  server.close();
}
