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
const HOST = `<!doctype html><meta charset="utf-8"><title>player</title>
<style>html,body{margin:0;height:100%;background:#000}iframe{width:100%;height:100%;border:0;display:block}</style>
<script type="importmap">{ "imports": { "gizlet-input": "/sdk/input/1.js" } }</script>
<iframe id="game" sandbox="allow-scripts" tabindex="-1"></iframe>
<script type="module">
  import { connectFrame } from "gizlet-input";
  const iframe = document.getElementById("game");
  window.saved = {};
  window.host = connectFrame(iframe, { storage: { load: () => window.saved, save: (k, v) => { if (v === null) delete window.saved[k]; else window.saved[k] = v; } } });
  iframe.src = new URL("/hop-relay/", location.href.replace("127.0.0.1", "localhost")).href;
</script>`;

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
  if (path === "/host.html") {
    response.writeHead(200, { "Content-Type": "text/html" });
    return response.end(HOST);
  }
  const name = path === "/hop-relay/" ? "index.html" : /^\/hop-relay\/([\w.-]+)$/.exec(path)?.[1];
  try {
    if (!name || !types[extname(name)]) throw Error();
    let bytes = await readFile(new URL(`../dist/web/${name}`, import.meta.url));
    if (name === "index.html") bytes = Buffer.from(bytes.toString().replace(/"gizlet-input": "[^"]*"/, '"gizlet-input": "/sdk/input/1.js"'));
    const headers = { "Content-Type": types[extname(name)], "Access-Control-Allow-Origin": "*" };
    const self = `http://${request.headers.host}`;
    if (name.endsWith(".html")) headers["Content-Security-Policy"] = `sandbox allow-scripts allow-pointer-lock; default-src ${self} data: blob:; script-src ${self} blob: 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'; style-src ${self} 'unsafe-inline'; base-uri 'none'; form-action 'none'`;
    response.writeHead(200, headers);
    response.end(bytes);
  } catch { response.writeHead(404).end(); }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const port = server.address().port;
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage({ viewport: { width: 1024, height: 576 } });
  await routeSdk(page);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.addInitScript(() => { globalThis.hrReplay = true; });
  await page.goto(`http://127.0.0.1:${port}/host.html`);
  const game = page.frameLocator("#game");
  const screen = name => game.locator(`canvas[data-screen="${name}"]`).waitFor({ timeout: name === "Clear" ? 180_000 : 60_000 });
  const press = async key => {
    await page.keyboard.down(key);
    await page.waitForTimeout(300);
    await page.keyboard.up(key);
    await page.waitForTimeout(300);
  };
  await screen("Title");
  await page.evaluate(() => { document.activeElement?.blur(); window.focus(); });
  if (await game.locator("html.hosted").count() !== 1) throw Error("The page did not see the player");
  if (await game.locator(".grip").first().isVisible()) throw Error("The case's buttons show inside the player");
  const savedLanguage = () => page.evaluate(() => window.saved["io.gizlet.hop-relay.progress.v1"]?.match(/^lang (\w+)/m)?.[1]);
  await press("KeyO");
  const first = await savedLanguage();
  if (!first) throw Error("The language change was not saved by the host");
  const reloaded = page.waitForEvent("framenavigated", f => f !== page.mainFrame());
  await page.evaluate(() => { const f = document.getElementById("game"); f.src = f.src; });
  await reloaded;
  await screen("Title");
  await page.waitForTimeout(400);
  await press("KeyO");
  if (await savedLanguage() === first) throw Error("The language was not restored from the host's save");
  await press("KeyK");
  await screen("Stages");
  await press("Escape");
  await press("Tab");
  await page.waitForTimeout(400);
  if (await game.locator('canvas[data-screen="Stages"]').count() !== 1) throw Error("Escape or Tab acted in the game");
  await press("Enter");
  await screen("Play");
  await screen("Clear");
  if (errors.length) throw Error(`Page errors: ${errors.join("; ")}`);
  console.log("Cleared Stage 1 inside sandboxed player frame");

  // Live check: does not pause while player page is in front, pauses when hidden.
  await page.close();
  const live = await browser.newPage({ viewport: { width: 1024, height: 576 } });
  await routeSdk(live);
  live.on("pageerror", error => errors.push(error.message));
  await live.goto(`http://127.0.0.1:${port}/host.html`);
  const liveGame = live.frameLocator("#game");
  const liveScreen = name => liveGame.locator(`canvas[data-screen="${name}"]`).waitFor({ timeout: 120_000 });
  const livePress = async key => { await live.keyboard.down(key); await live.waitForTimeout(300); await live.keyboard.up(key); await live.waitForTimeout(300); };
  await liveScreen("Title");
  for (const next of ["Stages", "Play"]) {
    await livePress("Enter");
    await liveScreen(next);
  }
  await live.waitForTimeout(1200);
  if (await liveGame.locator('canvas[data-paused="true"]').count()) throw Error("Stage paused while player was in front");
  await live.evaluate(() => { Object.defineProperty(document, "hidden", { value: true, configurable: true }); });
  await liveGame.locator('canvas[data-paused="true"]').waitFor({ timeout: 5_000 });
  if (errors.length) throw Error(`Page errors: ${errors.join("; ")}`);
  console.log("Live stage ran in front and paused in background");
} finally {
  await browser.close();
  server.close();
}
