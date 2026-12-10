// Writes tests/fixtures/audit-corpus.json and audit-expected.json: a corpus of real lines (the original's
// sources and tests, README) plus authored hit/near-miss blocks, and what the original's AUDIT_PATTERNS
// answer for every line. The Rust test (tests/audit_differential.rs) runs gt-sources' patterns over the
// same files and must agree on every line for every pattern.
// Run from the repo root: /usr/bin/node node_modules/tsx/dist/cli.mjs rust/gt-sources/tools/gen-audit-fixtures.mjs
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { AUDIT_PATTERNS } from "../../../src/sources/audit-patterns.ts";
import { snippetsA } from "./audit-snippets-a.mjs";
import { snippetsB } from "./audit-snippets-b.mjs";
import { boundaryFiles } from "./audit-boundaries.mjs";
import { foldFiles } from "./audit-fold.mjs";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const root = here("../../../");
const patterns = AUDIT_PATTERNS;
const authored = { ...snippetsA, ...snippetsB };
const failures = [];

// What runPatterns hands each test: the line, the whole file, the line's offset, all lines, its index, the path.
function run(file) {
  const lines = file.content.split("\n");
  const found = [];
  let off = 0;
  lines.forEach((line, i) => {
    const hits = [];
    patterns.forEach((p, k) => {
      const r = p.test(line, file.content, off, lines, i, file.path ?? undefined);
      if (r !== null) {
        if (r !== line || r === "") failures.push("pattern " + k + " returned something other than a non-empty line");
        hits.push(k);
      }
    });
    if (hits.length) found.push([i, hits]);
    off += line.length + 1;
  });
  return found;
}

const files = [];
const expect = [];
const blocksOf = patterns.map(() => []);
const UNI = "// \u00fcn\u00efc\u00f6d\u00e9 \ud83d\ude00 \u4e2d\u6587 \u212a";
function addBlocks(k, kind, blocks, defaultPath) {
  for (const b of blocks) {
    const [lines, at, path] = Array.isArray(b[0]) ? [b[0], b[1] ?? b[0].length - 1, b[2]] : [b, b.length - 1, undefined];
    const p = path ?? defaultPath;
    blocksOf[k].push({ lines, at, path: p });
    expect.push({ file: files.length, line: at, k, kind });
    files.push({ path: p, content: lines.join("\n") });
    files.push({ path: p, content: [UNI, ...lines].join("\n") });
    files.push({ path: p, content: lines.join("\r\n") });
    files.push({ path: null, content: lines.join("\n") });
  }
}
for (let k = 0; k < patterns.length; k++) {
  const a = authored[k];
  if (!a || !a.hit?.length || !a.miss?.length) { failures.push("pattern " + k + " (" + patterns[k].title + "): no authored hit and near miss"); continue; }
  addBlocks(k, "hit", a.hit, a.paths?.hit ?? "src/app/t.tsx");
  addBlocks(k, "miss", a.miss, a.paths?.miss ?? "src/app/t.tsx");
}
const authoredCount = files.length;
const flipsOf = patterns.map((p, k) => {
  const r = boundaryFiles(p, blocksOf[k]);
  files.push(...r.files);
  if (r.windowed && !r.found.length) failures.push("pattern " + k + " (" + p.title + "): looks around the line but no authored block has a boundary to probe");
  return r.windowed ? r.found.length : -1;
});
const boundaryCount = files.length - authoredCount;

const skip = new Set(["node_modules", ".git", "rust", "dist", "docs", "coverage"]);
function walk(dir, out) {
  for (const name of readdirSync(dir).sort()) {
    const full = join(dir, name);
    if (skip.has(name) || full.endsWith("src/sources/registry.ts")) continue;
    if (statSync(full).isDirectory()) walk(full, out);
    else if (/\.(ts|tsx|mjs|js|css|md)$/.test(name)) out.push(full);
  }
}
const real = [];
for (const d of ["src", "scripts"]) walk(join(root, d), real);
real.push(join(root, "README.md"), join(root, "postinstall.mjs"));
for (const f of real) files.push({ path: f.slice(root.length), content: readFileSync(f, "utf8") });

const expected = files.map(run);
// Authored blocks must do what they say, in the plain variant (every fourth file starting at 0).
const tally = patterns.map(() => ({ hit: 0, miss: 0 }));
for (const e of expect) {
  const idx = e.file;
  const hits = expected[idx].find(([l]) => l === e.line)?.[1] ?? [];
  const got = hits.includes(e.k);
  if (got !== (e.kind === "hit")) failures.push("pattern " + e.k + " (" + patterns[e.k].title + "): authored " + e.kind + " block behaves as " + (got ? "hit" : "miss") + ": " + JSON.stringify(files[idx].content));
  else tally[e.k][e.kind]++;
}
// Nothing fires on nothing: the Rust API is a bool because "" never matches.
for (const [k, p] of patterns.entries()) {
  for (const [line, content] of [["", ""], ["", "x\n"], ["\r", "\r"]]) {
    if (p.test(line, content, 0, content.split("\n"), 0, undefined) !== null) failures.push("pattern " + k + " fires on an empty line");
  }
}
const total = patterns.map(() => 0);
for (const exp of expected) for (const [, hits] of exp) for (const k of hits) total[k]++;
total.forEach((n, k) => { if (n === 0) failures.push("pattern " + k + ": no line in the corpus hits it"); });

if (failures.length) { console.error(failures.join("\n")); process.exit(1); }
writeFileSync(here("../tests/fixtures/audit-corpus.json"), JSON.stringify({ files }) + "\n");
writeFileSync(here("../tests/fixtures/audit-expected.json"), JSON.stringify(expected) + "\n");
const fold = foldFiles(blocksOf.flat());
writeFileSync(here("../tests/fixtures/audit-fold-corpus.json"), JSON.stringify({ files: fold }) + "\n");
writeFileSync(here("../tests/fixtures/audit-fold-expected.json"), JSON.stringify(fold.map(run)) + "\n");
const lineCount = files.reduce((n, f) => n + f.content.split("\n").length, 0);
console.log(files.length + " files (" + authoredCount + " authored, " + boundaryCount + " boundary probes for " + flipsOf.filter((n) => n >= 0).length + " window patterns), " + lineCount + " lines, " + total.reduce((a, b) => a + b, 0) + " hits, " + tally.filter((t) => t.hit && t.miss).length + "/" + patterns.length + " patterns with a proven hit and miss");
