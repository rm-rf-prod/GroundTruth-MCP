// The app cases and the handler-test calls that reach gt_compat, gt_migration or gt_changelog (see fixture-inputs.mjs):
// argv translated to tool arguments the way src/cli/args.ts and commands.ts do, and the argument objects the original's own
// handler tests pass. Printed by gen-fixtures.mjs: how many app cases were reached and why the others were not.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import vm from "node:vm";
import { handlers } from "./call-handler.mjs";

export const HERE = dirname(fileURLToPath(import.meta.url));
export const RUST = resolve(HERE, "../..");
export const ORIGINAL = join(RUST, "original");
export const TOOLS = ["gt_compat", "gt_migration", "gt_changelog"];
const { buildInput, UsageError } = await import(join(ORIGINAL, "cli/args.js"));
const { findCommand } = await import(join(ORIGINAL, "cli/commands.js"));

const tools = Object.fromEntries(TOOLS.map((name) => [name, { name, inputSchema: z.toJSONSchema(handlers[name].config.inputSchema, { io: "input" }) }]));
export const valid = (tool, args) => handlers[tool].config.inputSchema.safeParse(args).success;

/** TOML basic strings parse as JSON, 'literal' ones are taken as written. */
export function argvOf(text) {
  const line = text.match(/^args = (.*)$/m)?.[1] ?? "[]";
  return [...line.matchAll(/"((?:[^"\\]|\\.)*)"|'([^']*)'/g)].map((m) => (m[2] !== undefined ? m[2] : JSON.parse('"' + m[1] + '"')));
}

export const skipped = {};
const skip = (why) => { skipped[why] = (skipped[why] ?? 0) + 1; };

export async function appCase(file, argv) {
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
export function testCalls(file, tool) {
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
