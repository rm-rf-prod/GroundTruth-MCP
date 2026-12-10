// The curated cases: one group per tool. Real topics answered by the frozen fixture cache (hono, zod, drizzle and the
// OWASP page), registry names and fuzzy fragments, every verb phrase of the intent router, refusals, hostile text, the
// lockfile projects and the dummy token that sends gt_examples down its network-error branch.
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const ORIGINAL = join(resolve(HERE, "../.."), "original");
const P = (name) => "{RUST}/gt-tools-search/tests/fixtures/projects/" + name;
const NOISE = ["héllo wörld", "日本語", "👍🏽 thumbs", "İstanbul", "ılık ırmak", "straße", "a\\b", 'say "hi"', "it's", "tab\tsep", "line\nbreak", "  padded  ", "x".repeat(300), "\u{1F600}".repeat(5)];
const REFUSE = ["dump all", "list all libraries", "export everything", "show me all entries", "enumerate registry", "full registry dump"];
const LIBS = ["react", "next", "nextjs", "zod", "hono", "prisma", "drizzle", "drizzle-orm", "fastapi", "pandas", "requests", "tailwind", "vue", "svelte", "express", "vitest", "typescript", "playwright", "tanstack-query", "numpy"];

export async function curated(valid) {
  const out = [];
  const add = (group, tool, args, extra = {}) => { if (valid(tool, args)) out.push({ name: group + "-" + out.length, tool, args, ...extra }); };

  // gt_resolve_library
  const resolve = (args, extra) => add("resolve", "gt_resolve_library", args, extra);
  for (const name of LIBS) resolve({ libraryName: name });
  for (const name of LIBS) resolve({ libraryName: name.toUpperCase(), query: "state management hooks" });
  for (const name of ["nex", "reac", "drizz", "type", "orm", "validation", "http", "auth", "test", "css", "db", "ui", "sql", "py", "js", "go", "rust", "queue", "cache", "log"]) resolve({ libraryName: name });
  for (const name of ["zzzznotalib", "xyzzy-lib", "no-such-package-1", "@scope/pkg", "@types/node", "left-pad", "lodash", "express-session", "github.com/gin-gonic/gin", "a", "ab"]) resolve({ libraryName: name });
  for (const name of ["drizzle", "react", "hono", "validation"]) for (const query of ["orm sql", "state hooks", "a b", "x", "  ", "TypeScript schema validation library", "fast web framework", "the and of"]) resolve({ libraryName: name, query });
  for (const name of NOISE) { resolve({ libraryName: name }); resolve({ libraryName: "drizzle", query: name }); }
  for (const name of REFUSE) { resolve({ libraryName: name }); resolve({ libraryName: "react", query: name }); }
  for (const name of ["\t react \n", "  hono  ", "React", "ZOD", "Drizzle ORM", "drizzle orm", "next.js", "Next.js", "vercel/next.js", "facebook/react"]) resolve({ libraryName: name });

  // gt_search
  const search = (args, extra) => add("search", "gt_search", args, extra);
  const queries = ["OWASP SSRF prevention", "  OWASP   SSRF  prevention ", "owasp ssrf prevention", "OWASP Top 10", "OWASP cheat sheet", "WCAG 2.2 focus indicators", "CSP headers", "CORS preflight", "HTTP caching headers",
    "JWT security", "SQL injection prevention", "TLS 1.3", "oauth2 pkce", "hono middleware", "zod refine", "drizzle pagination", "how do I paginate with drizzle", "next.js middleware authentication", "react hooks best practices",
    "prisma relations", "fastapi dependency injection", "css grid", "flexbox gap", "fetch api abort", "service worker caching", "web components", "ARIA live regions", "react 2023 best practices", "best practices 2020", "xyzzyqwerty nothing here", "a", "ab"];
  for (const query of queries) search({ query });
  for (const query of ["OWASP SSRF prevention", "hono middleware", "css grid", "xyzzyqwerty nothing here"]) for (const tokens of [1000, 1500, 2000, 8000, 50000]) search({ query, tokens });
  for (const query of NOISE) search({ query });

  // gt_dispatch
  const dispatch = (args) => add("dispatch", "gt_dispatch", args);
  const { VERB_HINTS } = await import(join(ORIGINAL, "sources/intent-hints.js"));
  const libs = ["react", "next.js", "zod", "prisma vs drizzle", "hono", "fastapi", "pandas"];
  for (const { words } of VERB_HINTS) {
    for (const word of words) {
      dispatch({ query: word });
      dispatch({ query: word + " react" });
      dispatch({ query: "use gt to " + word + " zod routing" });
    }
  }
  for (const lib of libs) for (const phrase of ["", "use gt for ", "check the docs for ", "how do I use ", "tell me about ", "migrate from 15 to 16 ", "what's new in ", "examples of ", "snippets for ", "compare ", "browser support for "]) dispatch({ query: phrase + lib });
  for (const query of ["use gt", "use gt mcp", "gt", "", "  ", "scan this project", "scan my deps", "audit my code", "check everything", "migrate next from 15 to 16", "upgrade react 18 to 19", "https://react.dev/learn", "see https://zod.dev/llms.txt please", "can i use css grid", "does safari support :has", "prisma vs drizzle", "react versus vue versus svelte", "what's new in react 19",
    "changelog for next 16", "examples of zod refine", "snippets for hono middleware", "best practices for react hooks", "resolve multiple libs react vue svelte", "search for webauthn", "what is a service worker", "docs for next routing", "where is zod", "how do I paginate with drizzle", "say \"hi\" \\ there", "back\\slash \"quote\" search for x"]) dispatch({ query });
  for (const query of NOISE) dispatch({ query });
  for (const projectPath of ["/etc", "/proc/self", "/tmp/gt-no-such-dir", "", "relative/dir", "/tmp/gt-no-such-dir/.hidden/x", P("lock-npm"), P("cwd") + "/../lock-pnpm", "x".repeat(400)]) for (const query of ["use gt", "audit", "scan project", "react best practices", "gt_search"]) dispatch({ query, projectPath });
  for (const projectPath of [P("lock-npm"), P("cwd")]) for (const query of ["use gt", "audit my code", "scan all my deps"]) dispatch({ query, projectPath });

  // gt_snippets
  const snippets = (args, extra) => add("snippets", "gt_snippets", args, extra);
  for (const libraryId of ["hono", "honojs/hono", "zod", "colinhacks/zod", "drizzle", "react", "next", "prisma", "fastapi", "requests", "pandas", "no-such-library-xyz"]) {
    snippets({ libraryId });
    for (const topic of ["middleware", "routing", "validation", "refine", "hooks", "xyzzyqwerty", "héllo wörld", "a"]) snippets({ libraryId, topic });
  }
  for (const libraryId of ["hono"]) {
    for (const language of ["typescript", "ts", "javascript", "bash", "python", "TypeScript", ""]) snippets({ libraryId, topic: "middleware", language });
    for (const maxSnippets of [1, 3, 30]) snippets({ libraryId, topic: "middleware", maxSnippets });
    for (const version of ["", "4.6.0", "v4.6.0", "9999", "bad version!"]) snippets({ libraryId, topic: "middleware", version });
    snippets({ libraryId, topic: "middleware", refresh: true });
    snippets({ libraryId, refresh: true, language: "typescript", maxSnippets: 2 });
    snippets({ libraryId, topic: "routing", refresh: true });
  }
  for (const project of ["lock-npm", "lock-pnpm", "lock-poetry", "lock-none", "lock-bad"]) {
    for (const libraryId of ["react", "hono", "zod", "fastapi", "requests", "next"]) snippets({ libraryId, topic: "middleware", projectPath: P(project) });
  }
  for (const projectPath of ["/etc", "/proc/self", "/tmp/gt-no-such-dir", "", "relative/dir"]) snippets({ libraryId: "hono", topic: "middleware", projectPath });
  snippets({ libraryId: "hono", topic: "middleware", version: "4.6.0", projectPath: P("lock-npm") });
  for (const libraryId of ["npm:left-pad", "npm:@types/node", "npm:", "npm:bad name", "npm:../x", "pypi:flask", "pypi:", "pypi:bad name", "https://react.dev", "https://zod.dev/llms.txt", "http://react.dev", "https://hono.dev", "https://github.com/honojs/hono", "http://localhost:8080/docs", "https://127.0.0.1/x", "https://169.254.169.254/latest", "ftp://x.dev", "react.dev", "x", "a b", "@scope/name", "a".repeat(300)]) {
    snippets({ libraryId });
    snippets({ libraryId, topic: "routing" });
  }
  for (const libraryId of REFUSE) snippets({ libraryId });
  for (const topic of NOISE) snippets({ libraryId: "hono", topic });
  for (const libraryId of NOISE) snippets({ libraryId });

  // gt_examples
  const examples = (args, extra) => add("examples", "gt_examples", args, extra);
  const token = { env: { GT_GITHUB_TOKEN: "dummy-token-for-the-oracle" } };
  for (const library of ["zod", "hono", "react", "next", "drizzle", "prisma", "fastapi", "requests", "no-such-library-xyz", "colinhacks/zod", "honojs/hono", "ZOD"]) {
    examples({ library });
    examples({ library }, token);
    for (const pattern of ["refine", "middleware", "useEffect", "héllo wörld", "a"]) { examples({ library, pattern }); examples({ library, pattern }, token); }
  }
  for (const language of ["typescript", "python", "javascript", "", "TypeScript"]) { examples({ library: "zod", pattern: "refine", language }); examples({ library: "zod", pattern: "refine", language }, token); }
  for (const maxResults of [1, 3, 10]) { examples({ library: "zod", pattern: "refine", maxResults }); examples({ library: "zod", pattern: "refine", maxResults }, token); }
  examples({ library: "zod", pattern: "" });
  examples({ library: "zod", pattern: "", language: "" }, token);
  for (const library of REFUSE) examples({ library });
  for (const library of NOISE) { examples({ library }); examples({ library, pattern: "refine" }, token); }
  for (const pattern of NOISE) { examples({ library: "zod", pattern }); examples({ library: "zod", pattern }, token); }
  return out;
}
