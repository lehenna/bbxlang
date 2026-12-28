// `node examples/serve.mjs` then open http://localhost:4173/examples/demo.html
// (build the packages first: `npm install && npm run build`).
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".bbx": "text/plain" };
const port = Number(process.env.PORT ?? 4173);

createServer((request, response) => {
  const path = normalize(join(root, decodeURIComponent(new URL(request.url, "http://x").pathname)));
  if (!path.startsWith(root) || !existsSync(path) || statSync(path).isDirectory()) {
    response.writeHead(404).end("not found");
    return;
  }
  response.writeHead(200, { "content-type": `${types[extname(path)] ?? "application/octet-stream"}; charset=utf-8` });
  createReadStream(path).pipe(response);
}).listen(port, () => console.log(`http://localhost:${port}/examples/demo.html`));
