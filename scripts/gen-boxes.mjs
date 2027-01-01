// conformance/boxes.json: where Chrome puts each box of conformance/boxes.bbx.
//   node scripts/gen-boxes.mjs [path to Chrome]
// Needs `npm run build`. `cargo test -p bbxlang --test boxes` compares them with
// the layout engine that a native renderer would use.
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { css, render } from "../packages/html/dist/index.js";

const root = new URL("../", import.meta.url);
const chrome = [process.argv[2], process.env.CHROME, "C:/Program Files/Google/Chrome/Application/chrome.exe", "/usr/bin/google-chrome", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"].find((path) => path && existsSync(path));
if (!chrome) throw new Error("Chrome not found: give its path");

const tokens = JSON.parse(readFileSync(new URL("crates/bbxlang/theme/tokens.json", root), "utf8"));
const theme = [...Object.entries(tokens.space).map(([name, value]) => `--bbx-space-${name}:${value}`), ...Object.keys(tokens.color).map((name) => `--bbx-${name}:#888`)].join(";");
const cases = [...readFileSync(new URL("conformance/boxes.bbx", root), "utf8").replace(/\r/g, "").matchAll(/^\[!-- (\S+) (\d+) --\]\n([^]*?\[\/style\])\n([^]*?)(?=\n\[!--|\s*$(?![^]))/gm)];

const profile = mkdtempSync(join(tmpdir(), "bbx-boxes-"));
const browser = spawn(chrome, ["--headless=new", "--remote-debugging-port=0", "--hide-scrollbars", "--no-first-run", `--user-data-dir=${profile}`, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
try {
  const port = await new Promise((resolve, reject) => {
    let said = "";
    browser.stderr.on("data", (data) => {
      const found = (said += data).match(/ws:\/\/127\.0\.0\.1:(\d+)/);
      if (found) resolve(found[1]);
    });
    browser.on("exit", () => reject(new Error(said)));
  });
  const page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find(({ type }) => type === "page");
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve) => (socket.onopen = resolve));
  const waiting = new Map();
  socket.onmessage = ({ data }) => {
    const { id, result, error } = JSON.parse(data);
    waiting.get(id)?.(result ?? Promise.reject(new Error(error.message)));
  };
  let last = 0;
  const send = (method, params) => new Promise((resolve) => (waiting.set(++last, resolve), socket.send(JSON.stringify({ id: last, method, params }))));

  const boxes = {};
  for (const [, name, width, styles, body] of cases) {
    // From a library: documents cannot use `position: absolute`.
    const components = { "case.bbx": `${styles}\n[component name=x-case]\n${body}\n[/component]` };
    const html = `<style>:root{${theme}}body{margin:0}main{display:flow-root}${css("[x-case]", { components })}</style><main>${render("[x-case]", null, { components })}</main>`;
    await send("Emulation.setDeviceMetricsOverride", { width: Number(width), height: 800, deviceScaleFactor: 1, mobile: false });
    const expression = `document.open();document.write(${JSON.stringify(`<!doctype html>${html}`)});document.close();
      [...document.querySelectorAll("main div")].map((div) => { const { x, y, width, height } = div.getBoundingClientRect(); return [x, y, width, height].map((n) => Math.round(n * 100) / 100); })`;
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, returnByValue: true });
    if (exceptionDetails || !result.value.length) throw new Error(`${name}: ${exceptionDetails?.text ?? "no boxes"}`);
    boxes[name] = result.value;
  }
  const json = `{\n${Object.entries(boxes).map(([name, list]) => `  "${name}": ${JSON.stringify(list)}`).join(",\n")}\n}\n`;
  writeFileSync(new URL("conformance/boxes.json", root), json);
  console.log(`${cases.length} layouts`);
  void send("Browser.close");
  await new Promise((resolve) => browser.on("exit", resolve));
} finally {
  browser.kill();
  try {
    rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  } catch (error) {
    // Windows may still hold the profile; a leftover temporary folder must not fail the run.
    console.warn(`Could not remove ${profile}: ${error.message}`);
  }
}
