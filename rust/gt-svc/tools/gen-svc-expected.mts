// Makes tests/data/svc-expected.json: what the original returns for detectIntent, detectLibrary, registryMatches and
// findTopicUrls on a corpus of queries (all pure: no network). The Rust port is compared with it in tests/svc_expected.rs.
// Run from the repo root: /usr/bin/node node_modules/tsx/dist/cli.mjs rust/gt-svc/tools/gen-svc-expected.mts [--check]
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { detectIntent } from "../../../src/services/intent-router.ts";
import { detectLibrary } from "../../../src/services/intent/library-detect.ts";
import { stripNoise } from "../../../src/services/intent/detect.ts";
import { registryMatches } from "../../../src/services/search/registry-match.ts";
import { findTopicUrls } from "../../../src/services/search/topic-match.ts";
import { VERB_HINTS } from "../../../src/sources/intent-hints.ts";
import { LIBRARY_REGISTRY } from "../../../src/sources/registry.ts";
import { TOPIC_URL_MAP } from "../../../src/sources/topic-urls.ts";

const file = fileURLToPath(new URL("../tests/data/svc-expected.json", import.meta.url));
const libs = ["react", "next.js", "Next", "prisma", "zod", "drizzle-kit", "Click", "rich", "tokio", "vue", "express", "supabase", "uv", "marked", "effect-ts", "react19", "next@15", "spring", "fetch api", "ray serve", "hono"];
const topics = ["hooks", "routing", "row level security", "authentication", "useEffect cleanup", "caching", ""];
const queries = new Set<string>();
for (const { words } of VERB_HINTS) {
  words.forEach((w, i) => {
    for (const lib of libs.filter((_, j) => (i + j) % 5 === 0)) {
      const topic = topics[(i + lib.length) % topics.length];
      queries.add(w + " " + lib);
      queries.add(lib + " " + w);
      queries.add("use gt to " + w + " " + lib + (topic ? " about " + topic : ""));
      queries.add(w + " " + lib + (topic ? " for " + topic : ""));
    }
    queries.add(w);
    queries.add(w.toUpperCase() + " the project");
  });
}
for (const q of [
  "", " ", "use gt", "use gt mcp", "please use gt", "scan this project", "audit my code", "check my deps", "https://react.dev/learn", "see https://nextjs.org/docs now",
  "check the docs for next.js routing", "docs for spring", "what's new in next", "what's new in next 15", "changelog v15 react", "release notes for react 19",
  "migrate react from 18 to 19", "upgrade next 14->15", "upgrade zod v3 to v4", "migration of drizzle-kit migrations", "migrations", "react or vue", "react vs vue",
  "compare react vs zzzqqq", "compare react with vue and svelte", "does chrome support css grid", "browser support for container queries", "can i use has selector",
  "lookup react vue zod", "batch resolve react, vue, zzzqqq", "resolve library zod", "find lib hono", "examples of zod refine", "show me examples of react hooks with context",
  "best practices for prisma", "snippets for hono", "code snippets", "snippets", "Rich text editor", "use `rich` for terminal tables", "Click handler in the DOM", "handle project opensearch",
  "how do i clean up subscription useEffect in react", "react", "React 19", "next", "the next big thing", "tokio spawn a task", "rust tokio spawn a task", "supabase row level security",
  "owasp sql injection prevention", "what is csrf", "css grid layout", "zzz qqq flurble", "x".repeat(250) + " react", "react " + "word ".repeat(80), "réact", "日本語 react", "react\nhooks", "react\thooks",
  "about react hooks", "use gt for react", "use gt for React hooks", "for", "on", "regarding", "re: react", "'react hooks'", '"quoted topic here" react',
]) queries.add(q);
for (const e of LIBRARY_REGISTRY.slice(0, 120)) {
  queries.add(e.name);
  queries.add("docs for " + e.name + " about " + (e.tags[0] ?? "usage"));
  queries.add("compare " + e.name + " vs " + (e.aliases[0] ?? e.id));
  queries.add(e.aliases[0] ?? e.id);
}
for (const t of TOPIC_URL_MAP) for (const p of t.patterns.slice(0, 2)) queries.add(p);
const qs = [...queries];

const intent = qs.flatMap((q, i) => (i % 4 === 0 ? [[q, "/proj"], [q, null]] : [[q, null]])).map(([q, p]) => ({ q, p, r: detectIntent(p === null ? { query: q as string } : { query: q as string, projectPath: p as string }) }));
const library = qs.map((q) => ({ q, a: detectLibrary(q), b: detectLibrary(stripNoise(q), q) }));
const registry = qs.map((q) => ({ q, r: registryMatches(q) }));
const topic = qs.map((q) => ({ q, r: findTopicUrls(q).map((t) => ({ name: t.name, score: (t as { score: number }).score, urls: t.urls })) }));
const text = JSON.stringify({ intent, library, registry, topic });
if (process.argv.includes("--check")) {
  if (readFileSync(file, "utf8") !== text) throw new Error("svc-expected.json is out of date: rerun without --check");
  console.log("up to date", qs.length);
} else {
  writeFileSync(file, text);
  console.log("wrote", file, qs.length, "queries", text.length, "bytes");
}
