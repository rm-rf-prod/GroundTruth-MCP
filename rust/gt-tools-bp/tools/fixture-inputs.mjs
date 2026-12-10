// The inputs of the oracle test for gt_best_practices: every app case that reaches it (argv translated to tool arguments
// the way src/cli/args.ts and commands.ts do), the argument objects the original's own handler tests pass, and curated
// cases: real topics the frozen fixture cache answers, one per branch of the report, version-pinned requests, aliases,
// URL and package-name targets, refusals. Printed: how many app cases were reached and why the others were not.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import vm from "node:vm";
import { handlers } from "./call-handler.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const RUST = resolve(HERE, "../..");
const ORIGINAL = join(RUST, "original");
const TOOLS = ["gt_best_practices"];
const { buildInput, UsageError } = await import(join(ORIGINAL, "cli/args.js"));
const { findCommand } = await import(join(ORIGINAL, "cli/commands.js"));

const tools = Object.fromEntries(TOOLS.map((name) => [name, { name, inputSchema: z.toJSONSchema(handlers[name].config.inputSchema, { io: "input" }) }]));
const valid = (tool, args) => handlers[tool].config.inputSchema.safeParse(args).success;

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
function testCalls(file) {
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
      if (valid("gt_best_practices", args)) out.push({ name: "test-" + file.replace(/\.test\.ts$/, "") + "-" + out.length, tool: "gt_best_practices", args });
    } catch { /* names a variable of the test */ }
  }
  return out;
}

const GOOD = ["vercel/next.js", "facebook/react", "honojs/hono", "colinhacks/zod", "prisma/prisma", "drizzle-team/drizzle-orm", "tiangolo/fastapi", "owasp/top10-2025", "psf/requests", "pandas-dev/pandas"];
const TOPICS = ["caching", "routing", "authentication", "hooks", "validation", "migrations", "testing", "security", "production checklist", "xyzzyqwerty", "v4 migration", "relations and queries"];

export async function buildInputs() {
  const inputs = [];
  for (const file of readdirSync(join(RUST, "app-cases")).filter((f) => f.endsWith(".toml")).sort()) {
    const found = await appCase(file, argvOf(readFileSync(join(RUST, "app-cases", file), "utf8")));
    if (found) inputs.push(found);
  }
  const reached = inputs.length;
  for (const file of readdirSync(join(RUST, "..", "src/tools")).filter((f) => f.endsWith(".test.ts") && f.startsWith("best-practices")).sort()) inputs.push(...testCalls(file));
  const add = (name, args) => inputs.push({ name, tool: "gt_best_practices", args });
  for (const id of GOOD) {
    add(id + "-plain", { libraryId: id });
    for (const t of TOPICS) add(id + "-" + t, { libraryId: id, topic: t });
  }
  for (const id of ["react", "next", "nextjs", "zod", "hono", "prisma", "drizzle-orm", "fastapi", "requests", "pandas", "tailwindlabs/tailwindcss", "vuejs/core", "sveltejs/svelte"]) {
    add("alias-" + id, { libraryId: id });
    add("alias-" + id + "-topic", { libraryId: id.toUpperCase(), topic: "getting started" });
  }
  for (const version of ["15", "v15", "18.2.0", "v18.2.0", "19", "1.0.0-beta.1", "  3 ", "bad version!", "v", ""]) {
    add("version-next-" + version, { libraryId: "vercel/next.js", version });
    add("version-topic-next-" + version, { libraryId: "vercel/next.js", topic: "caching", version });
    add("version-topic-hono-" + version, { libraryId: "honojs/hono", topic: "middleware", version });
  }
  for (const tokens of [1000, 1500, 4000, 20000]) {
    add("tokens-next-" + tokens, { libraryId: "vercel/next.js", topic: "caching", tokens });
    add("tokens-hono-" + tokens, { libraryId: "honojs/hono", topic: "routing", tokens });
    add("tokens-plain-" + tokens, { libraryId: "facebook/react", tokens });
  }
  for (const libraryId of [
    "https://react.dev", "https://react.dev/learn", "http://react.dev", "https://zod.dev/llms.txt", "https://docs.example.com", "https://custom.dev/docs",
    "http://localhost:8080/docs", "https://127.0.0.1/x", "https://192.168.1.5/", "http://[::1]/x", "https://169.254.169.254/latest", "https://nonexistent-docs.example/x", "ftp://x.dev",
    "react.dev", "docs.example.com", "localhost.localdomain.local", "127.0.0.1", "a.b", ".hidden", "x..y",
    "npm:express", "npm:@types/node", "npm:", "npm:bad name", "npm:../x", "pypi:flask", "pypi:", "crates:serde", "go:github.com/gin-gonic/gin",
    "express", "left-pad", "some_pkg", "@scope/name", "UPPER", "bad name", "bad/name/x", "a".repeat(300), "x", "-", "..", "a b",
    "dump all", "list all libraries", "export everything", "registry", "full", "ab", "a", "show me all entries",
  ]) {
    const key = libraryId.slice(0, 40).replace(/[^a-z0-9]+/gi, "-");
    add("target-" + key, { libraryId });
    add("target-topic-" + key, { libraryId, topic: "routing" });
  }
  for (const topic of ["list rendering patterns", "complete guide", "héllo wörld", "日本語", "\u{1F44D}\u{1F3FD} thumbs", "useEffect cleanup", "a", "ab", "the and of", "x".repeat(300), "  spaced   out  ", "v4", "v4 v5", "1.2.3", "routing and caching", "Server Actions"]) {
    const key = topic.slice(0, 30).replace(/[^a-z0-9]+/gi, "-");
    add("topic-react-" + key, { libraryId: "facebook/react", topic });
    add("topic-next-" + key, { libraryId: "vercel/next.js", topic });
    add("topic-hono-" + key, { libraryId: "honojs/hono", topic });
  }
  return { inputs, reached };
}
