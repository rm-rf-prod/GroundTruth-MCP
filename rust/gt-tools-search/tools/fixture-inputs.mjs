// The inputs of the oracle test for gt_resolve_library, gt_search, gt_dispatch, gt_snippets and gt_examples: every app
// case that reaches one of them (argv translated to tool arguments the way src/cli/args.ts and commands.ts do), the
// argument objects the original's own handler tests pass, and curated cases: one per branch of each handler, real topics
// the frozen fixture cache answers, version-pinned and lockfile requests, refusals, hostile text. {RUST} stands for the
// absolute path of rust/. A case may carry "cwd" (the working directory of the call) and "env" (extra variables).
// Printed: how many cases each tool has and why the app cases left out were not reached.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import vm from "node:vm";
import { handlers } from "./call-handler.mjs";
import { curated } from "./fixture-curated.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const RUST = resolve(HERE, "../..");
const ORIGINAL = join(RUST, "original");
const TOOLS = ["gt_resolve_library", "gt_search", "gt_dispatch", "gt_snippets", "gt_examples"];
const { buildInput, UsageError } = await import(join(ORIGINAL, "cli/args.js"));
const { findCommand } = await import(join(ORIGINAL, "cli/commands.js"));
export const CWD = "{RUST}/gt-tools-search/tests/fixtures/projects/cwd";

const tools = Object.fromEntries(TOOLS.map((name) => [name, { name, inputSchema: z.toJSONSchema(handlers[name].config.inputSchema, { io: "input" }) }]));
const valid = (tool, args) => handlers[tool].config.inputSchema.safeParse(args).success;
/** gt_dispatch runs in a fixed directory: a route to a project tool prints the resolved working directory. */
const withCwd = (tool, input) => (tool === "gt_dispatch" ? { ...input, cwd: CWD } : input);

/** TOML basic strings parse as JSON, 'literal' ones are taken as written. */
function argvOf(text) {
  const line = text.match(/^args = (.*)$/m)?.[1] ?? "[]";
  return [...line.matchAll(/"((?:[^"\\]|\\.)*)"|'([^']*)'/g)].map((m) => (m[2] !== undefined ? m[2] : JSON.parse('"' + m[1] + '"')));
}

export const skipped = {};
const skip = (why) => { skipped[why] = (skipped[why] ?? 0) + 1; };

async function appCase(file, argv) {
  const [word = "help", ...rest] = argv;
  let tool, args;
  if (word === "call") {
    const [name, payload = "{}", extra] = rest;
    tool = findCommand(name ?? "")?.tool ?? name;
    if (!TOOLS.includes(tool)) return skip("call of another tool");
    if (extra !== undefined || payload === "-") return skip("call with stdin or extra words");
    try { args = JSON.parse(payload); } catch { return skip("call with invalid JSON"); }
    if (typeof args !== "object" || args === null || Array.isArray(args)) return skip("call with non-object arguments");
  } else {
    const cmd = findCommand(word);
    if (!cmd || !TOOLS.includes(cmd.tool)) return skip("command of another tool");
    try {
      const parsed = await buildInput(cmd, tools[cmd.tool], rest, async () => "");
      if (parsed.help) return skip("--help");
      tool = cmd.tool; args = parsed.args;
    } catch (e) {
      if (e instanceof UsageError) return skip("usage error before the handler");
      throw e;
    }
  }
  if (!valid(tool, args)) return skip("rejected by the tool's schema before the handler");
  return { name: "app-" + file.replace(/\.toml$/, ""), tool, args };
}

/** Argument objects of `handler({...})` calls in the original's handler tests; the ones that name a variable are left out. */
function testCalls(file, tool) {
  const text = readFileSync(join(RUST, "..", "src/tools", file), "utf8");
  const out = [];
  for (const m of text.matchAll(/\bhandler\(\s*\{/g)) {
    let depth = 0, quote = null, i = m.index + m[0].length - 1;
    for (; i < text.length; i++) {
      const c = text[i];
      if (quote) { if (c === "\\") i++; else if (c === quote) quote = null; continue; }
      if (c === '"' || c === "'" || c === "`") quote = c;
      else if (c === "{") depth++;
      else if (c === "}" && --depth === 0) break;
    }
    try {
      const args = vm.runInNewContext("(" + text.slice(m.index + m[0].length - 1, i + 1) + ")", Object.create(null), { timeout: 100 });
      if (valid(tool, args)) out.push({ name: "test-" + file.replace(/\.test\.ts$/, "") + "-" + out.length, tool, args });
    } catch { /* names a variable of the test */ }
  }
  return out;
}

export async function buildInputs() {
  const inputs = [];
  const seen = new Set();
  const push = (input) => {
    const key = JSON.stringify([input.tool, input.args, input.cwd, input.env]);
    if (!seen.has(key)) { seen.add(key); inputs.push(withCwd(input.tool, input)); }
  };
  for (const file of readdirSync(join(RUST, "app-cases")).filter((f) => f.endsWith(".toml")).sort()) {
    const found = await appCase(file, argvOf(readFileSync(join(RUST, "app-cases", file), "utf8")));
    if (found) push(found);
  }
  const reached = inputs.length;
  const prefixes = [["resolve", "gt_resolve_library"], ["search", "gt_search"], ["dispatch", "gt_dispatch"], ["snippets", "gt_snippets"], ["examples", "gt_examples"]];
  for (const file of readdirSync(join(RUST, "..", "src/tools")).filter((f) => f.endsWith(".test.ts")).sort()) {
    const hit = prefixes.find(([p]) => file.startsWith(p));
    if (hit) for (const input of testCalls(file, hit[1])) push(input);
  }
  const fromTests = inputs.length - reached;
  for (const input of await curated(valid)) push(input);
  const counts = {};
  for (const i of inputs) counts[i.tool] = (counts[i.tool] ?? 0) + 1;
  return { inputs, reached, fromTests, counts };
}
