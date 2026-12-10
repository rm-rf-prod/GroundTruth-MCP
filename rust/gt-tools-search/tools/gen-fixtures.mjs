// Writes tests/fixtures/ for the oracle test: the fixture projects (projects/), the tool inputs (inputs.jsonl) and what
// the original returns for each (expected.jsonl); modules.jsonl holds the module-level cases (tools/fixture-modules.mjs).
// Every input runs twice, in separate fresh copies of rust/fixtures: the handler directly and the server; the generator
// fails when the two disagree (tools/call-original.mjs).
// Paths under rust/ appear as {RUST} in both files; the test puts the real path back. The original runs without
// network, as the app cases were recorded. Volatile bytes are replaced by placeholders (see normalize): {NOW} for an
// ISO timestamp with milliseconds, {DATE} after "Fetched live " and "fetched ".
// Run from the repo root:
//   /usr/bin/node rust/gt-tools-search/tools/gen-fixtures.mjs [--check]
// --check regenerates everything in memory (running the original again) and fails on any difference with the files.
import { spawn } from "node:child_process";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildTree } from "./fixture-projects.mjs";
import { buildInputs, skipped } from "./fixture-inputs.mjs";
import { buildModuleCases } from "./fixture-modules.mjs";
import { normalize } from "./normalize.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const CRATE = resolve(HERE, "..");
const RUST = resolve(CRATE, "..");
const FIX = join(CRATE, "tests/fixtures");
const check = process.argv.includes("--check");
const failures = [];

const abs = (text) => text.replaceAll("{RUST}", RUST);
const placeholder = (text) => text.replaceAll(RUST, "{RUST}");
// Only the answer is normalized: an input that carries a timestamp keeps it, and the test normalizes what it computes.
async function moduleCaseLines() {
  return (await buildModuleCases()).map((c) => JSON.stringify({ name: c.name, fn: c.fn, input: JSON.parse(placeholder(JSON.stringify(c.input))), output: JSON.parse(normalize(placeholder(JSON.stringify(c.output)))) }));
}
if (process.argv.includes("--modules-only")) {
  const only = await moduleCaseLines();
  writeFileSync(join(FIX, "modules.jsonl"), only.join("\n") + "\n");
  console.log("wrote " + only.length + " module cases only");
  process.exit(0);
}
const tree = buildTree();
const { inputs, reached, fromTests, counts } = await buildInputs();

function diskTree(dir, rel = "", out = new Map()) {
  for (const name of readdirSync(dir).sort()) {
    const full = join(dir, name);
    const here = rel ? rel + "/" + name : name;
    if (lstatSync(full).isDirectory()) diskTree(full, here, out); else out.set(here, readFileSync(full, "utf8"));
  }
  return out;
}

function sameTree() {
  const disk = existsSync(join(FIX, "projects")) ? diskTree(join(FIX, "projects")) : new Map();
  for (const [path, text] of tree) if (disk.get(path) !== text) failures.push("fixture project differs: " + path);
  for (const path of disk.keys()) if (!tree.has(path)) failures.push("fixture project has an extra file: " + path);
}

function writeTree() {
  rmSync(join(FIX, "projects"), { recursive: true, force: true });
  for (const [path, text] of tree) {
    const full = join(FIX, "projects", path);
    mkdirSync(dirname(full), { recursive: true });
    writeFileSync(full, text);
  }
}

if (check) sameTree(); else writeTree();

// The original answers, 6 processes at a time, each input in a fresh server process.
const scratch = mkdtempSync(join(tmpdir(), "gt-tools-search-gen-"));
const lines = inputs.map((i) => JSON.stringify({ tool: i.tool, args: JSON.parse(abs(JSON.stringify(i.args))), ...(i.cwd ? { cwd: abs(i.cwd) } : {}), ...(i.env ? { env: i.env } : {}) }));
const LANES = 6;
const chunks = Array.from({ length: LANES }, () => []);
lines.forEach((l, k) => chunks[k % LANES].push([k, l]));
const answers = new Array(lines.length);
await Promise.all(chunks.map(async (chunk, lane) => {
  const file = join(scratch, "lane" + lane + ".jsonl");
  writeFileSync(file, chunk.map(([, l]) => l).join("\n") + "\n");
  const out = await new Promise((done, fail) => {
    let text = "";
    const p = spawn("bwrap", ["--dev-bind", "/", "/", "--unshare-net", "/usr/bin/node", join(HERE, "call-original.mjs"), file], { stdio: ["ignore", "pipe", "inherit"] });
    p.stdout.on("data", (d) => (text += d));
    p.on("close", (code) => (code === 0 ? done(text) : fail(new Error("lane " + lane + " exited " + code))));
  });
  out.split("\n").filter(Boolean).forEach((l, n) => (answers[chunk[n][0]] = l));
}));
rmSync(scratch, { recursive: true, force: true });

const expected = answers.map((l, k) => {
  const { tool, args, differs, ...rest } = JSON.parse(l);
  if (differs) failures.push("the server answers differently from the handler: " + inputs[k].name + " " + JSON.stringify(differs).slice(0, 300));
  return normalize(placeholder(JSON.stringify({ name: inputs[k].name, tool, ...rest })));
});
const inputLines = inputs.map((i) => JSON.stringify({ name: i.name, tool: i.tool, args: i.args, ...(i.cwd ? { cwd: i.cwd } : {}), ...(i.env ? { env: i.env } : {}) }));
const moduleLines = await moduleCaseLines();
const files = { "inputs.jsonl": inputLines.join("\n") + "\n", "expected.jsonl": expected.join("\n") + "\n", "modules.jsonl": moduleLines.join("\n") + "\n" };
for (const [name, text] of Object.entries(files)) {
  const path = join(FIX, name);
  if (check) { if (!existsSync(path) || readFileSync(path, "utf8") !== text) failures.push(name + " differs"); }
  else writeFileSync(path, text);
}
const failed = expected.filter((e) => JSON.parse(e).error).length;
console.log("inputs per tool: " + JSON.stringify(counts) + "; from handler tests: " + fromTests);
console.log((check ? "checked " : "wrote ") + inputs.length + " inputs (" + reached + " from app cases), " + failed + " protocol errors, " + moduleLines.length + " module cases, " + tree.size + " fixture files");
console.log("app cases not reaching these tools: " + JSON.stringify(skipped));
if (failures.length) { console.error(failures.slice(0, 40).join("\n")); process.exit(1); }
