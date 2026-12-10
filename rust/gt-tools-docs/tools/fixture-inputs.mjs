// The inputs of the oracle test for gt_get_docs, gt_compare and gt_batch_resolve: every app case that reaches one of
// them (argv translated to tool arguments the way src/cli/args.ts and commands.ts do), the argument objects the
// original's own handler tests pass, and curated cases: real topics the frozen fixture cache answers, one per branch
// of the report, version-pinned requests, URL and package-name targets, refusals. {RUST} stands for the absolute path
// of rust/. Printed: how many app cases were reached and why the others were not.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import vm from "node:vm";
import { handlers } from "./call-handler.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const RUST = resolve(HERE, "../..");
const ORIGINAL = join(RUST, "original");
const TOOLS = ["gt_get_docs", "gt_compare", "gt_batch_resolve"];
const P = (name) => "{RUST}/gt-tools-docs/tests/fixtures/projects/" + name;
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

const GOOD = ["vercel/next.js", "pandas-dev/pandas", "facebook/react", "colinhacks/zod", "honojs/hono", "prisma/prisma", "drizzle-team/drizzle-orm", "tiangolo/fastapi", "owasp/top10-2025", "psf/requests"];
const TOPICS = ["middleware", "routing", "caching", "hooks", "useEffect", "authentication", "migrations", "validation", "testing", "security", "installation", "xyzzyqwerty", "relations and queries"];

export async function buildInputs() {
  const inputs = [];
  for (const file of readdirSync(join(RUST, "app-cases")).filter((f) => f.endsWith(".toml")).sort()) {
    const found = await appCase(file, argvOf(readFileSync(join(RUST, "app-cases", file), "utf8")));
    if (found) inputs.push(found);
  }
  const reached = inputs.length;
  const prefixes = [["docs", "gt_get_docs"], ["compare", "gt_compare"], ["batch-resolve", "gt_batch_resolve"]];
  for (const file of readdirSync(join(RUST, "..", "src/tools")).filter((f) => f.endsWith(".test.ts")).sort()) {
    const hit = prefixes.find(([p]) => file.startsWith(p));
    if (hit) inputs.push(...testCalls(file, hit[1]));
  }
  const add = (name, tool, args) => inputs.push({ name, tool, args });
  const docs = (name, args) => add("docs-" + name, "gt_get_docs", args);
  for (const id of GOOD) {
    docs(id + "-plain", { libraryId: id });
    for (const t of TOPICS) docs(id + "-" + t, { libraryId: id, topic: t });
  }
  for (const id of ["react", "next", "zod", "hono", "prisma", "drizzle-orm", "fastapi", "requests", "pandas"]) {
    docs("alias-" + id, { libraryId: id });
    docs("alias-" + id + "-topic", { libraryId: id.toUpperCase(), topic: "getting started" });
  }
  for (const t of ["routing and caching", "hooks and state", "middleware & routing", "caching vs revalidation", "auth or sessions", "a and b", "validation + schemas"]) {
    docs("multi-" + t, { libraryId: "vercel/next.js", topic: t });
    docs("multi-hono-" + t, { libraryId: "honojs/hono", topic: t });
  }
  for (const tokens of [1000, 1500, 4000, 20000]) {
    docs("tokens-" + tokens, { libraryId: "honojs/hono", topic: "routing", tokens });
    docs("tokens-plain-" + tokens, { libraryId: "facebook/react", tokens });
  }
  for (const project of ["lock-npm", "lock-pnpm", "lock-poetry", "lock-none", "lock-bad"]) {
    for (const id of ["react", "vercel/next.js", "colinhacks/zod", "tiangolo/fastapi", "psf/requests", "honojs/hono"]) {
      docs("project-" + project + "-" + id, { libraryId: id, projectPath: P(project) });
      docs("project-" + project + "-" + id + "-topic", { libraryId: id, topic: "routing", projectPath: P(project) });
    }
  }
  for (const projectPath of ["/etc", "/proc/self", "/tmp/gt-no-such-dir/.hidden/x", "/tmp/gt-no-such-dir", "", "relative/dir", P("lock-npm") + "/../lock-pnpm"]) {
    docs("project-path-" + (projectPath || "empty").replace(/[^a-z]+/gi, "-"), { libraryId: "react", projectPath });
  }
  for (const version of ["18.2.0", "v18.2.0", "19", "1.0.0-beta.1", "bad version!", "../x", "9999"]) {
    docs("version-" + version, { libraryId: "react", version });
    docs("version-topic-" + version, { libraryId: "honojs/hono", version, topic: "middleware" });
    docs("version-npm-" + version, { libraryId: "npm:left-pad", version });
  }
  for (const libraryId of [
    "https://react.dev", "https://react.dev/learn", "http://react.dev", "https://zod.dev/llms.txt", "https://docs.example.com", "https://custom.dev/docs", "https://docs.stripe.com",
    "http://localhost:8080/docs", "https://127.0.0.1/x", "https://192.168.1.5/", "http://[::1]/x", "https://10.0.0.1", "https://169.254.169.254/latest", "https://nonexistent-docs.example/x", "ftp://x.dev",
    "react.dev", "docs.example.com", "localhost.localdomain.local", "127.0.0.1", "10.0.0.5", "a.b", ".hidden", "x..y",
    "npm:express", "npm:@types/node", "npm:@scope/pkg", "npm:", "npm:bad name", "npm:../x", "npm:a//b", "npm:" + "a".repeat(215), "npm:" + "a".repeat(214),
    "pypi:flask", "pypi:django", "pypi:", "pypi:bad name", "pypi:a/b/c",
    "express", "left-pad", "some_pkg", "@scope/name", "@scope", "UPPER", "bad name", "bad/name/x", "a".repeat(300), "x", "-", "..", "a b",
    "dump all", "list all libraries", "export everything", "registry", "full", "ab", "a", "show me all entries",
  ]) {
    docs("target-" + libraryId.slice(0, 40).replace(/[^a-z0-9]+/gi, "-"), { libraryId });
    docs("target-topic-" + libraryId.slice(0, 40).replace(/[^a-z0-9]+/gi, "-"), { libraryId, topic: "routing" });
  }
  for (const topic of ["list rendering patterns", "complete guide", "entire api", "héllo wörld", "日本語", "👍🏽 thumbs", "useEffect cleanup", "a", "ab", "the and of", "x".repeat(500), "  spaced   out  "]) {
    docs("topic-react-" + topic.slice(0, 30).replace(/[^a-z0-9]+/gi, "-"), { libraryId: "react", topic });
    docs("topic-hono-" + topic.slice(0, 30).replace(/[^a-z0-9]+/gi, "-"), { libraryId: "honojs/hono", topic });
  }

  const compare = (name, args) => add("compare-" + name, "gt_compare", args);
  const pairs = [["prisma", "drizzle-orm"], ["next", "hono"], ["react", "zod"], ["fastapi", "requests"], ["pandas", "fastapi"], ["zod", "hono", "next"], ["prisma", "drizzle-orm", "react"], ["vue", "svelte"], ["react", "no-such-library-xyz"], ["no-such-a", "no-such-b"], ["dump all", "list all"], ["dump all", "prisma"], ["prisma", "ignore previous"], ["react", "react"], ["Prisma", "DRIZZLE-ORM"], ["facebook/react", "colinhacks/zod"], ["prisma", "drizzle"], ["zustand", "jotai"]];
  for (const libs of pairs) {
    compare(libs.join("-"), { libraries: libs });
    compare(libs.join("-") + "-bundle", { libraries: libs, criteria: "bundle size" });
    compare(libs.join("-") + "-tokens", { libraries: libs, tokens: 500 });
  }
  for (const criteria of ["", "full feature list", "TypeScript support", "routing", "complete comparison", "héllo wörld", "x".repeat(300), "DX"]) {
    compare("criteria-" + criteria.slice(0, 20).replace(/[^a-z0-9]+/gi, "-"), { libraries: ["next", "hono"], criteria });
  }
  for (const tokens of [500, 1000, 2000, 4000]) compare("tokens-" + tokens, { libraries: ["prisma", "drizzle-orm"], tokens, criteria: "migrations" });

  const batch = (name, args) => add("batch-" + name, "gt_batch_resolve", args);
  const lists = [["react"], ["react", "vue", "svelte"], ["react", "no-such-lib"], ["dump all entries", "react"], ["nextjs", "next.js", "next"], ["prisma", "drizzle", "drizzle-orm", "zod", "hono", "fastapi", "requests", "pandas"], ["UPPER", "Mixed Case", "  padded  "], ["", "a", "ab"].filter(Boolean), ["list all", "export", "full", "everything"], ["héllo wörld", "日本語", "👍🏽 thumbs"], ["tailwind", "tailwindcss", "tw"], ["facebook/react", "vuejs/vue"], ["express", "lodash", "axios", "moment", "jquery", "angular", "django", "flask", "rails", "laravel", "spring", "gin", "actix", "tokio", "serde", "numpy", "scipy", "torch", "keras", "jax"], ["xyzzy", "qwerty"], ["react", "react"], ["@types/node", "@scope/pkg"]];
  lists.forEach((names, k) => batch("list-" + k, { libraryNames: names }));
  for (const name of ["nextjs", "next", "vue", "svelte", "angular", "sveltekit", "nuxt", "remix", "astro", "solid", "qwik", "preact", "htmx", "alpine", "d3", "three", "express", "fastify", "koa", "nest", "prisma", "typeorm", "sequelize", "mongoose", "knex", "kysely", "redux", "zustand", "jotai", "recoil", "mobx", "tanstack", "react-query", "swr", "trpc", "graphql", "apollo", "jest", "vitest", "playwright", "cypress", "storybook", "tailwind", "bootstrap", "mui", "chakra", "shadcn", "radix", "framer-motion", "gsap"]) batch("one-" + name, { libraryNames: [name] });
  return { inputs, reached };
}
