// Every crate and npm package shares one version.
// Usage: node scripts/version.mjs 0.4.0   sets it everywhere
//        node scripts/version.mjs --check verifies it (CI)
import { readFileSync, writeFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const read = (path) => readFileSync(new URL(path, root), "utf8");

// file → patterns whose first group is what goes before the version
const semver = String.raw`\d+\.\d+\.\d+(?:-[\w.]+)?`;
const own = (names) => new RegExp(`("(?:${names})": ")${semver}(?=")`, "g");
const FILES = {
  "Cargo.toml": [
    new RegExp(`(\\[workspace\\.package\\]\\r?\\nversion = ")${semver}`, "g"),
    new RegExp(`(bbxlang(?:-html)? = \\{ path = "[^"]+", version = ")${semver}`, "g"),
  ],
  "packages/bbxlang/package.json": [own("version|@bbxlang/html")],
  "packages/html/package.json": [own("version|bbxlang")],
  "packages/react/package.json": [own("version|bbxlang"), new RegExp(`("@bbxlang/html": "~)${semver}(?=")`, "g")],
  "packages/astro/package.json": [own("version|bbxlang"), new RegExp(`("@bbxlang/html": "~)${semver}(?=")`, "g")],
  "web/package.json": [own("bbxlang|@bbxlang/html")],
  "examples/next/package.json": [own("bbxlang|@bbxlang/html|@bbxlang/react")],
  "examples/astro/package.json": [own("bbxlang|@bbxlang/html|@bbxlang/astro")],
};

const arg = process.argv[2];
const versions = new Map();
for (const [path, patterns] of Object.entries(FILES)) {
  let text = read(path);
  for (const pattern of patterns) {
    const found = [...text.matchAll(pattern)];
    if (!found.length) throw new Error(`${path}: no version found`);
    for (const [match, before] of found) versions.set(`${path}: ${before.trim()}`, match.slice(before.length));
    if (arg !== "--check") text = text.replace(pattern, (_, before) => before + arg);
  }
  if (arg !== "--check" && new RegExp(`^${semver}$`).test(arg ?? "")) writeFileSync(new URL(path, root), text);
}

if (arg === "--check") {
  if (new Set(versions.values()).size > 1) {
    console.error("versions differ:");
    for (const [where, version] of versions) console.error(`  ${version}  ${where}`);
    process.exit(1);
  }
  console.log(`every package is ${[...versions.values()][0]}`);
} else if (new RegExp(`^${semver}$`).test(arg ?? "")) {
  console.log(`set ${arg}: now run cargo check and npm install, so the lockfiles follow`);
} else {
  console.error("usage: node scripts/version.mjs <version> | --check");
  process.exit(1);
}
