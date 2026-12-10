// Writes tests/fixtures/ for the oracle test: the tool inputs (inputs.jsonl) and what the original returns for each
// (expected.jsonl). Each input may carry seed files: disk-cache entries both sides see in their fresh copy of the frozen
// cache (see fixture-inputs.mjs). The original runs without network, as the app cases were recorded. Volatile bytes are
// replaced by placeholders (see normalize): {NOW} for an ISO timestamp with milliseconds, {DATE} after "Fetched live "
// and "fetched ".
// Run from the repo root:
//   /usr/bin/node node_modules/tsx/dist/cli.mjs rust/gt-tools-compat/tools/gen-fixtures.mjs [--check]
// --check regenerates everything in memory (running the original again) and fails on any difference with the files.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildInputs, skipped } from "./fixture-inputs.mjs";
import { normalize } from "./normalize.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const CRATE = resolve(HERE, "..");
const FIX = join(CRATE, "tests/fixtures");
const check = process.argv.includes("--check");
const failures = [];

const seedFiles = (seed) => (seed ?? []).map(({ key, data }) => ({ file: createHash("sha256").update(key).digest("hex") + ".json", body: JSON.stringify({ data, expiresAt: 4102444800000 }) }));
const { inputs, reached } = await buildInputs();

// The original answers, 6 processes at a time, each input in a fresh server process.
const scratch = mkdtempSync(join(tmpdir(), "gt-tools-compat-gen-"));
const lines = inputs.map((i) => JSON.stringify({ tool: i.tool, args: i.args, seed: seedFiles(i.seed) }));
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
  const { tool, args, ...rest } = JSON.parse(l);
  return normalize(JSON.stringify({ name: inputs[k].name, tool, ...rest }));
});
const inputLines = inputs.map((i) => JSON.stringify({ name: i.name, tool: i.tool, args: i.args, seed: seedFiles(i.seed) }));
const files = { "inputs.jsonl": inputLines.join("\n") + "\n", "expected.jsonl": expected.join("\n") + "\n" };
mkdirSync(FIX, { recursive: true });
for (const [name, text] of Object.entries(files)) {
  const path = join(FIX, name);
  if (check) { if (!existsSync(path) || readFileSync(path, "utf8") !== text) failures.push(name + " differs"); }
  else writeFileSync(path, text);
}
const failed = expected.filter((e) => JSON.parse(e).error).length;
const seeded = inputs.filter((i) => i.seed).length;
console.log((check ? "checked " : "wrote ") + inputs.length + " inputs (" + reached + " from app cases, " + seeded + " seeded), " + failed + " protocol errors");
console.log("app cases not reaching these tools: " + JSON.stringify(skipped));
if (failures.length) { console.error(failures.slice(0, 40).join("\n")); process.exit(1); }
