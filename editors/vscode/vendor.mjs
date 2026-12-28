// Copies the built bbxlang package (../../packages/bbxlang/dist) into vendor/bbxlang, so the
// extension ships with its engine and needs no dependencies. Run by `npm run package`.
import { cpSync, existsSync, rmSync, writeFileSync } from "node:fs";

const dist = new URL("../../packages/bbxlang/dist/", import.meta.url);
if (!existsSync(new URL("index.js", dist))) {
  console.error("Build the packages first: cd ../.. && npm install && npm run build");
  process.exit(1);
}
const vendor = new URL("./vendor/bbxlang/", import.meta.url);
rmSync(vendor, { recursive: true, force: true });
const skip = /\.d\.ts$|cli\.js$|tokens\.json$/;
cpSync(dist, vendor, { recursive: true, filter: (src) => !skip.test(src) });
// The files are ES modules; the extension itself is CommonJS.
writeFileSync(new URL("package.json", vendor), JSON.stringify({ type: "module" }) + "\n");
console.log("vendored bbxlang");
