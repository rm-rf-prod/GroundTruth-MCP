// Writes tests/fixtures/ for the oracle test: the fixture projects (projects/), the tool inputs (inputs.jsonl) and what
// the original returns for each (expected.jsonl). Paths under rust/ appear as {RUST} in both files; the test puts the
// real path back. The original runs without network, as the app cases were recorded.
// Run from the repo root:
//   /usr/bin/node node_modules/tsx/dist/cli.mjs rust/gt-tools-audit/tools/gen-fixtures.mjs [--check]
// --check regenerates everything in memory (running the original again) and fails on any difference with the files.
import { execFileSync, spawn } from "node:child_process";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, readlinkSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildTree } from "./fixture-projects.mjs";
import { buildInputs } from "./fixture-inputs.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const CRATE = resolve(HERE, "..");
const RUST = resolve(CRATE, "..");
const FIX = join(CRATE, "tests/fixtures");
const check = process.argv.includes("--check");
const failures = [];

const isLink = (v) => v !== null && typeof v === "object" && !Buffer.isBuffer(v) && typeof v.link === "string";
const abs = (text) => text.replaceAll("{RUST}", RUST);
const tree = buildTree(resolve(RUST, ".."));
const inputs = buildInputs(tree);

function diskTree(dir, rel = "", out = new Map()) {
  for (const name of readdirSync(dir).sort()) {
    const full = join(dir, name);
    const here = rel ? rel + "/" + name : name;
    const st = lstatSync(full);
    if (st.isSymbolicLink()) out.set(here, { link: readlinkSync(full) });
    else if (st.isDirectory()) { out.set(here + "/", null); diskTree(full, here, out); }
    else out.set(here, readFileSync(full));
  }
  return out;
}

function sameTree() {
  const disk = existsSync(join(FIX, "projects")) ? diskTree(join(FIX, "projects")) : new Map();
  const want = new Map();
  for (const [path, v] of tree) {
    const parts = path.split("/");
    for (let i = 1; i < parts.length; i++) want.set(parts.slice(0, i).join("/") + "/", null);
    want.set(path, v);
  }
  for (const [path, v] of want) {
    const got = disk.get(path);
    const equal = v === null ? disk.has(path) : isLink(v) ? got?.link === v.link : Buffer.isBuffer(got) && Buffer.compare(got, Buffer.from(v)) === 0;
    if (!equal) failures.push("fixture project differs: " + path);
  }
  for (const path of disk.keys()) if (!want.has(path)) failures.push("fixture project has an extra entry: " + path);
}

function writeTree() {
  rmSync(join(FIX, "projects"), { recursive: true, force: true });
  for (const [path, v] of tree) {
    const full = join(FIX, "projects", path);
    mkdirSync(dirname(full), { recursive: true });
    if (isLink(v)) symlinkSync(v.link, full);
    else writeFileSync(full, v);
  }
}

if (check) sameTree(); else writeTree();

// The original answers, 6 processes at a time, each input in a fresh server process.
const scratch = mkdtempSync(join(tmpdir(), "gt-tools-audit-gen-"));
const lines = inputs.map((i) => JSON.stringify({ tool: i.tool, args: JSON.parse(abs(JSON.stringify(i.args))), cwd: i.cwd ? abs(i.cwd) : undefined }));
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

const placeholder = (text) => text.replaceAll(RUST, "{RUST}");
const expected = answers.map((l, k) => {
  const { tool, args, ...rest } = JSON.parse(l);
  return placeholder(JSON.stringify({ name: inputs[k].name, tool, ...rest }));
});
const inputLines = inputs.map((i) => JSON.stringify({ name: i.name, tool: i.tool, args: i.args, cwd: i.cwd }));
const files = { "inputs.jsonl": inputLines.join("\n") + "\n", "expected.jsonl": expected.join("\n") + "\n" };
for (const [name, text] of Object.entries(files)) {
  const path = join(FIX, name);
  if (check) { if (!existsSync(path) || readFileSync(path, "utf8") !== text) failures.push(name + " differs"); }
  else writeFileSync(path, text);
}
const failed = expected.filter((e) => JSON.parse(e).error).length;
console.log((check ? "checked " : "wrote ") + inputs.length + " inputs, " + failed + " protocol errors, " + tree.size + " fixture files");
if (failures.length) { console.error(failures.slice(0, 40).join("\n")); process.exit(1); }
