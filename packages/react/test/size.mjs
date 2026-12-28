// `node packages/react/test/size.mjs` (after `npm run build`): the JavaScript that the
// package adds to a page, without React. Fails over its limits.
import { gzipSync } from "node:zlib";
import { build } from "esbuild";

const dist = JSON.stringify(new URL("../dist/", import.meta.url).pathname.replace(/^\/(?=[A-Za-z]:)/, "")).slice(1, -1);
const all = (names) => names.map((name) => `export * from "${dist}${name}.js";`).join("\n");
const CASES = {
  "view made on the server": [all(["actions", "html", "tabs", "time"]), 5],
  "everything in the browser": [all(["index", "html", "tabs", "time"]), 7],
};
for (const [name, [contents, limit]] of Object.entries(CASES)) {
  const { outputFiles } = await build({
    stdin: { contents, resolveDir: dist },
    bundle: true, minify: true, format: "esm", target: "es2022", write: false, external: ["react"], define: { "process.env.NODE_ENV": '"production"' }, logLevel: "error",
  });
  const size = gzipSync(outputFiles[0].contents).length / 1024;
  console.log(`${name}: ${size.toFixed(2)} KB gzipped (limit ${limit})`);
  if (size > limit) process.exitCode = 1;
}
