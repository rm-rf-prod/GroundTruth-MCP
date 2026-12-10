// Writes rust/search-rs/inputs-real.jsonl and rust/resolve-rs/inputs-real.jsonl: real-world record inputs for the
// pure exports of src/services/search/ and src/services/resolve/ (the generated cases cannot reach the interesting
// paths: engine HTML, doc URLs, topic phrases, repository fields).
// Run from the repo root: /usr/bin/node node_modules/tsx/dist/cli.mjs rust/gt-svc/tools/gen-search-inputs.mts
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { TOPIC_URL_MAP } from "../../../src/sources/topic-urls.ts";
import { LIBRARY_REGISTRY } from "../../../src/sources/registry.ts";

const rust = fileURLToPath(new URL("../../", import.meta.url));
const cache = JSON.parse(readFileSync(rust + "gt-net/tests/data/gt-cache-expected.json", "utf8")).filter(
  (e: { data: unknown; key: unknown }) => typeof e.data === "string" && typeof e.key === "string",
);
const cacheUrls: string[] = cache
  .map((e: { key: string }) => e.key.slice(e.key.indexOf("http")))
  .filter((u: string) => u.startsWith("http"));

const search: Array<{ fn: string; args: unknown[] }> = [];
const resolve: Array<{ fn: string; args: unknown[] }> = [];
const add = (out: typeof search, fn: string, ...args: unknown[]): void => void out.push({ fn, args });

// queries: topic phrases, registry names with topics, user-style sentences, edge shapes
const queries = new Set<string>();
const alone = new Set<string>();
let n = 0;
for (const t of TOPIC_URL_MAP) {
  for (const p of t.patterns) {
    alone.add(p);
    if (n++ % 4 === 0) {
      queries.add(p.toUpperCase());
      queries.add("how to use " + p + " in production");
      queries.add("(" + p + ")");
      queries.add("best practices " + p);
    }
  }
  if (t.patterns.length > 1 && n % 3 === 0) queries.add(t.patterns.slice(0, 2).join(" and "));
}
for (const e of LIBRARY_REGISTRY.slice(0, 60)) {
  queries.add(e.name);
  queries.add(e.name + " routing guide");
  queries.add(e.aliases[0] ?? e.id);
}
for (const q of [
  "", " ", "a", "ab", "css", "css grid layout", "CSS Grid Layout tutorial", "flexbox", "has selector", "container queries",
  "service worker push notification", "content-security-policy header", "Strict-Transport-Security hsts", "json-ld breadcrumb",
  "structured data faq", "lcp inp cls core web vitals", "view transition api", "intersection observer", "indexeddb crypto",
  "the latest guide to CORS", "how to docs reference api", "SQL injection prevention", "oauth2 pkce flow", "websocket api",
  "résumé accessibility aria role", "日本語 css", "emoji 😀 css", "C++ grid", "css/grid", "css_grid", "a  b   c css", "  css  ",
  "tabindex focus landmark", "robots noindex canonical hreflang sitemap", "http cache redirect status", "x".repeat(300) + " css",
  "css\nhtml", "css\thtml", "css?q=1&b=2", "\u0130stanbul css", "css \u00df", "ts", "events", "robots", "has", "dialog",
]) queries.add(q);
const qs = [...queries];
for (const q of qs) {
  add(search, "buildDirectDocsUrls", q);
  add(search, "buildJinaFallbackUrls", q);
  add(search, "findTopicUrls", q);
}
let k = 0;
for (const q of alone) {
  add(search, "findTopicUrls", q);
  if (k++ % 3 === 0) add(search, "buildDirectDocsUrls", q);
}

// URLs: authoritative, doc-looking, farms, engines, files, odd shapes
const hosts = [
  "developer.mozilla.org", "web.dev", "owasp.org", "cheatsheetseries.owasp.org", "react.dev", "nextjs.org", "docs.python.org",
  "www.postgresql.org", "github.io", "foo.github.io", "readthedocs.io", "x.readthedocs.org", "stackoverflow.com", "reddit.com",
  "www.reddit.com", "medium.com", "youtube.com", "dev.to", "hashnode.dev", "dzone.com", "geeksforgeeks.org", "blog.logrocket.com",
  "tutorialspoint.com", "javatpoint.com", "docs.rs", "crates.io", "pkg.go.dev", "example.com", "evil-react.dev", "react.dev.evil.com",
  "sub.react.dev", "w3.org", "www.w3.org", "developers.google.com", "google.com", "www.google.com", "duckduckgo.com", "bing.com",
  "localhost", "127.0.0.1", "[::1]", "xn--nxasmq6b.com", "EXAMPLE.COM", "docs.github.com", "cloud.google.com", "mui.com",
];
const paths = [
  "", "/", "/docs/getting-started", "/docs/", "/api/reference", "/guide/intro", "/learn/hooks", "/tutorial/basics", "/getting_started",
  "/getting-started", "/reference/api", "/en-US/docs/Web/CSS/grid", "/articles/lcp", "/post/css-grid-layout-grid-layout-grid", "/a.pdf",
  "/image.PNG", "/x.zip", "?q=css+grid", "/#/hash", "/%E3%81%82", "/path with space",
];
const urls = new Set<string>(cacheUrls);
for (const h of hosts) for (const p of paths) urls.add("https://" + h + p);
for (const u of ["", "not a url", "http://", "https://", "ftp://x.dev/docs", "https://user:pw@react.dev/docs/", "//react.dev/docs", "https://react.dev:8080/docs", "HTTPS://REACT.DEV/DOCS/"]) urls.add(u);
const urlList = [...urls];
const scoreQueries = ["react hooks", "css grid layout", "postgres row level security", "sql", "a b", "", "REACT   HOOKS", "docs guide api", "grid x"];
for (const u of urlList) {
  add(search, "isAuthoritativeUrl", u);
  add(search, "scoreDocUrl", u, scoreQueries[Math.abs(u.length) % scoreQueries.length]);
}
for (const u of urlList.slice(0, 80)) for (const q of scoreQueries.slice(0, 3)) add(search, "scoreDocUrl", u, q);

// engine HTML: DuckDuckGo wrappers, plain hrefs, authoritative text mentions, noise
const wrap = (u: string): string => '<a class="result__a" href="//duckduckgo.com/l/?uddg=' + encodeURIComponent(u) + '&rut=abc">title</a>';
const plain = (u: string): string => '<a href="' + u.replace(/&/g, "&amp;") + '">t</a>';
const pick = (arr: string[], n: number, seed: number): string[] => arr.map((_, i) => arr[(i * 7 + seed) % arr.length] as string).slice(0, n);
const docUrls = urlList.filter((u) => u.startsWith("https://") && !/[ ]/.test(u));
const htmls: string[] = ["", "<html></html>", "no links at all", "uddg=", "uddg=https", "uddg=https%3A%2F%2F", 'href="https://"'];
for (let seed = 0; seed < 40; seed++) {
  const n = 1 + (seed % 12);
  const sel = pick(docUrls, n, seed);
  htmls.push("<html><body>" + sel.map(wrap).join("\n") + "</body></html>");
  htmls.push("<html><body>" + sel.map(plain).join("\n") + "</body></html>");
  htmls.push(sel.map((u) => "see " + u + " and more").join(" "));
  htmls.push("<ul>" + sel.map((u, i) => (i % 2 ? wrap(u) : plain(u))).join("") + "</ul>");
}
htmls.push(wrap("https://example.com/a%zz"), '<a href="https://example.com/a?x=1&amp;y=2">q</a>', "uddg=https%3A%2F%2Fexample.com%2Fa.pdf&", "uddg=https%3A%2F%2Fexample.com%2F%E0%A4%A&");
htmls.push("https://react.dev/learn'><b>", 'https://react.dev/learn" next', "https://react.dev/a\nhttps://web.dev/b https://nextjs.org/c");
for (let i = 0; i < 9; i++) htmls.push(Array.from({ length: 12 }, (_, j) => wrap("https://site" + i + "-" + j + ".example.com/docs/a")).join(""));
for (const h of htmls) {
  add(search, "extractHrefUrls", h);
  add(search, "extractUrlsFromHtml", h);
  add(search, "extractDDGUrls", h);
}
// real pages (markdown) as engine input: links inside them
for (const e of cache.slice(0, 20)) {
  add(search, "extractHrefUrls", e.data);
  add(search, "extractUrlsFromHtml", e.data);
  add(search, "extractDDGUrls", e.data);
}

// absorb(fetched, results, limit)
const src = (n: number, tag: string) => ({ source: "s" + tag + n, url: "https://example.com/" + tag + n, content: "c".repeat(n) });
for (const limit of [0, 1, 2, 3, 5]) {
  for (const [f, r] of [
    [[src(1, "a"), src(2, "a"), src(3, "a")], []],
    [[src(1, "a"), src(2, "b")], [src(9, "a")]],
    [[src(1, "a"), src(1, "a"), src(2, "a")], [src(1, "z")]],
    [[], [src(1, "a")]],
    [[src(5, "q")], [src(1, "a"), src(2, "a"), src(3, "a")]],
  ] as Array<[unknown[], unknown[]]>) add(search, "absorb", f, r, limit);
}
for (const limit of [-1, 1.5, 2.9]) add(search, "absorb", [src(1, "a"), src(2, "a")], [], limit);

// resolve: repository fields
for (const f of [
  "git+https://github.com/facebook/react.git", "https://github.com/a/b", "git://github.com/a/b.git", "github:a/b", "a/b", "", ".git",
  "git+.git", "git+git+https://x/y.git.git", "https://gitlab.com/a/b.git", "git+ssh://git@github.com/a/b.git", "http://x/y.GIT", " git+x ",
  null, undefined, 5, true, [], ["git+x"], {}, { url: "git+https://github.com/a/b.git" }, { url: "https://x/y" }, { url: 5 }, { url: null },
  { type: "git", url: "git+https://github.com/vuejs/core.git" }, { type: "git", directory: "packages/x" }, { url: "" },
]) add(resolve, "extractGithubUrl", f);
for (const e of LIBRARY_REGISTRY.slice(0, 80)) if (e.githubUrl) add(resolve, "extractGithubUrl", { type: "git", url: "git+" + e.githubUrl + ".git" });

const dump = (name: string, rows: typeof search): void => {
  writeFileSync(rust + name + "/inputs-real.jsonl", rows.map((r) => JSON.stringify(r)).join("\n") + "\n");
  const counts: Record<string, number> = {};
  for (const r of rows) counts[r.fn] = (counts[r.fn] ?? 0) + 1;
  console.log(name, JSON.stringify(counts));
};
dump("search-rs", search);
dump("resolve-rs", resolve);
