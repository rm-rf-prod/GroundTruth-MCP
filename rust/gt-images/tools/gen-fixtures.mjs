// Regenerates tests/fixtures from the original scripts/images modules.
//   node rust/gt-images/tools/gen-fixtures.mjs [--check]
// --check writes nothing and fails when a fixture differs from what the originals produce now.
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { decode, encode } from "./codec.mjs";
import { BENCHES, DIGITS, NUMBERS, TREES, WORDS } from "./defs.mjs";
import { cases } from "./cases.mjs";

const crate = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repo = resolve(crate, "../..");
const fx = join(crate, "tests", "fixtures");
const check = process.argv.includes("--check");
const out = new Map();
const put = (name, value) => out.set(name, typeof value === "string" ? value : JSON.stringify(value, null, 1) + "\n");
const load = (file) => import(pathToFileURL(file).href);
const original = (name) => load(join(repo, "scripts/images", name));
const attempt = (f) => {
  try {
    return { ok: encode(f()) };
  } catch (e) {
    return { error: e.message, error_type: e.constructor.name };
  }
};

const data = await original("data.mjs");
const mods = await Promise.all(["svg", "parts", "coverage-parts", "hero", "architecture", "coverage", "cli", "performance"].map((n) => original(n + ".mjs")));
const fns = Object.assign({}, ...mods);
const benchFile = join(repo, "scripts/images/bench.json");

const stats = data.loadStats();
put("stats.json", encode(stats));
put("hero.svg", fns.heroSvg(stats));
put("architecture.svg", fns.architectureSvg(stats));
put("coverage.svg", fns.coverageSvg(stats));
put("cli.svg", fns.cliSvg());
put("performance.svg", fns.performanceSvg(data.loadBench(benchFile)));

// Source trees: the originals read their root from their own location, so run copies placed inside each tree.
const scratch = mkdtempSync(join(tmpdir(), "gt-images-fx-"));
const runTree = async (name, files) => {
  const dir = join(scratch, name);
  for (const [p, text] of Object.entries(files)) {
    mkdirSync(dirname(join(dir, p)), { recursive: true });
    writeFileSync(join(dir, p), text);
  }
  cpSync(join(repo, "scripts/lib"), join(dir, "scripts/lib"), { recursive: true });
  cpSync(join(repo, "scripts/images"), join(dir, "scripts/images"), { recursive: true });
  const mod = await load(join(dir, "scripts/images/data.mjs"));
  const r = attempt(() => mod.loadStats());
  return { dir, ...r };
};
const trees = [];
let treeStats;
for (const t of TREES) {
  const { dir, ...r } = await runTree(t.name, t.files);
  const text = (r.error ?? "").split(dir).join("{root}");
  trees.push({ name: t.name, partial: t.partial ?? false, files: t.files, ...(r.ok ? { ok: r.ok } : { error: text, error_type: r.error_type }) });
  if (t.name === "ok") treeStats = decode(r.ok);
}
put("trees.json", trees);

const benches = [];
for (const b of BENCHES) {
  const file = join(scratch, "bench-" + b.name + ".json");
  if (b.text !== null) writeFileSync(file, b.text);
  const r = attempt(() => data.loadBench(file));
  benches.push({ name: b.name, partial: b.partial ?? false, text: b.text, ...(r.error ? { error: r.error.split(file).join("{file}"), error_type: r.error_type } : r) });
}
put("benches.json", benches);

const refs = { real: stats, tree: treeStats, bench: data.loadBench(benchFile) };
put("cases.json", cases().map((c) => ({ ...c, ...attempt(() => fns[c.fn](...c.args.map((a) => decode(a, refs)))) })));

const oracle = { numbers: [], collate: [] };
for (const x of NUMBERS) {
  oracle.numbers.push({ x: encode(x), fixed1: x.toFixed(1), fixed2: x.toFixed(2), fmt: DIGITS.map((d) => new Intl.NumberFormat("en-US", { maximumFractionDigits: d }).format(x)) });
}
for (const a of WORDS) for (const b of WORDS) oracle.collate.push([a, b, Math.sign(a.localeCompare(b))]);
put("oracle.json", oracle);
rmSync(scratch, { recursive: true, force: true });

mkdirSync(fx, { recursive: true });
const stale = [];
for (const [name, text] of out) {
  const path = join(fx, name);
  if (check) {
    if (!existsSync(path) || readFileSync(path, "utf-8") !== text) stale.push(name);
  } else {
    writeFileSync(path, text);
  }
}
if (stale.length) {
  console.error("stale fixtures: " + stale.join(", ") + "; run node rust/gt-images/tools/gen-fixtures.mjs");
  process.exit(1);
}
console.log((check ? "fixtures match: " : "wrote ") + out.size + " files");
