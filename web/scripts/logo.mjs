// Builds the bbxlang logo from geometry (circles, rectangles and two strokes),
// so it stays crisp at any size. Measured from scripts/logo-source.png (1024²).
// Run: `npm run logo`. Writes src/components/logo-path.json, public/logo.svg, public/favicon.svg
// and the README logos in ../assets/.
import { writeFile } from "node:fs/promises";
import paper from "paper";

paper.setup(new paper.Size(1024, 1024));
const { Path } = paper;
const circle = (x, y, r) => new Path.Circle({ center: [x, y], radius: r, insert: false });
const rect = (x, y, w, h) => new Path.Rectangle({ point: [x, y], size: [w, h], insert: false });
const poly = (...pts) => new Path({ segments: pts, closed: true, insert: false });

// ── First b: stem + ring ─────────────────────────────────────────────
const B1 = { x: 296, y: 540, R: 164, r: 82 };
const stem1 = rect(B1.x - B1.R, 318, 82, B1.y - 318);
const b1 = stem1.unite(circle(B1.x, B1.y, B1.R)).subtract(circle(B1.x, B1.y, B1.r));

// ── Second b fused with the x ───────────────────────────────────────
// The x arms run at a slope of 0.825 (dx/dy). Their outer edges are tangent
// to the second bowl, so the bowl flows into the arms.
const B2 = { x: 549, y: 542, R: 164, r: 82 };
const k = 0.825;
const bottom = 698, arm = 105; // arms end at y = 698 and its mirror (386), 105 wide horizontally
const len = Math.hypot(1, k);
// One arm, from its tangent point on the bowl to the edge at `yEnd`. ny = -1: "\", ny = 1: "/".
const armFrom = (ny, yEnd) => {
  const n = [1 / len, (ny * k) / len]; // outward normal at the tangent point
  const P = [B2.x + B2.R * n[0], B2.y + B2.R * n[1]];
  const inner = [P[0] - (arm / len) * n[0], P[1] - (arm / len) * n[1]];
  const xAt = (y) => P[0] - ny * k * (y - P[1]);
  return poly(P, [xAt(yEnd), yEnd], [xAt(yEnd) - arm, yEnd], inner);
};
const strokeDown = armFrom(-1, bottom);
const strokeUp = armFrom(1, 2 * B2.y - bottom);
const stem2 = rect(389, 325, 82, B2.y - 325);

// The eye: the inner circle stretched into a point where the arms cross.
const tip = [655, B2.y];
const d = tip[0] - B2.x;
const a = Math.acos(B2.r / d);
const eye = poly(
  [B2.x + B2.r * Math.cos(a), B2.y - B2.r * Math.sin(a)],
  tip,
  [B2.x + B2.r * Math.cos(a), B2.y + B2.r * Math.sin(a)],
  [B2.x, B2.y],
).unite(circle(B2.x, B2.y, B2.r));
const dot = circle(B2.x, B2.y, 38);

// A thin channel separates the two b's and tapers to a point above the eye.
const tipA = [460.5, 486.5], tipB = [459.4, 525.7];
const dir = [tipB[0] - tipA[0], tipB[1] - tipA[1]];
const leftOfTip = poly([tipA[0] - 20 * dir[0], tipA[1] - 20 * dir[1]], [tipB[0] + 20 * dir[0], tipB[1] + 20 * dir[1]], [-1000, 1400], [-1000, -400]);
const channel = circle(B1.x, B1.y, 173).intersect(leftOfTip).intersect(rect(0, 0, 1024, tipB[1]));

const b2 = stem2
  .unite(circle(B2.x, B2.y, B2.R))
  .unite(strokeDown)
  .unite(strokeUp)
  .subtract(eye)
  .unite(dot)
  .subtract(channel);

let logo = b1.unite(b2);
const bounds = logo.bounds;
logo.translate([-bounds.x, -bounds.y]);
const round = (n) => Math.round(n * 10) / 10;
const w = round(bounds.width), h = round(bounds.height);
const dStr = logo.pathData.replace(/(\d+\.\d{2,})/g, (n) => String(round(Number(n))));

await writeFile(new URL("../src/components/logo-path.json", import.meta.url), JSON.stringify({ w, h, d: dStr }) + "\n");
await writeFile(
  new URL("../public/logo.svg", import.meta.url),
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}"><path fill="#000" fill-rule="evenodd" d="${dStr}"/></svg>\n`,
);
const pad = Math.round(w * 0.14), size = Math.round(w + pad * 2), oy = round((size - h) / 2);
await writeFile(
  new URL("../public/favicon.svg", import.meta.url),
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}"><rect width="${size}" height="${size}" rx="${round(size * 0.22)}" fill="#000"/><path transform="translate(${pad} ${oy})" fill="#fff" fill-rule="evenodd" d="${dStr}"/></svg>\n`,
);
// README logo (repository root `assets/`): black ink on a white background, on every theme.
const m = Math.round(w * 0.06);
const box = `x="${-m}" y="${-m}" width="${round(w + 2 * m)}" height="${round(h + 2 * m)}"`;
await writeFile(
  new URL("../../assets/logo.svg", import.meta.url),
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${-m} ${-m} ${round(w + 2 * m)} ${round(h + 2 * m)}"><rect ${box} rx="${m}" fill="#fff"/><path fill="#000" fill-rule="evenodd" d="${dStr}"/></svg>\n`,
);
console.log(`logo ${w}×${h}, ${dStr.length} chars`);
