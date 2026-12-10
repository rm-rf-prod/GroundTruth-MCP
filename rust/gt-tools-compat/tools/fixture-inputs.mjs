// The inputs of the oracle test for gt_compat, gt_migration and gt_changelog: every app case that reaches one of them
// (argv translated to tool arguments the way src/cli/args.ts and commands.ts do), the argument objects the original's own
// handler tests pass, and curated cases: real libraries the frozen fixture cache answers, and seeded cases. A seed is one
// more disk-cache entry written into the fresh copy of the frozen cache both sides run against (md:<url> pages,
// gh-releases:<repo>, gh:<repo>:<path>); it stands for a page the network would have served, so the branches the frozen
// cache cannot reach offline (rendered MDN, caniuse, the MDN search page, release and changelog files, version guides,
// conventional upgrade pages) are compared byte for byte too. Printed: how many app cases were reached and why the others
// were not.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { ORIGINAL, RUST, appCase, argvOf, testCalls } from "./fixture-collect.mjs";

export { skipped } from "./fixture-collect.mjs";

const { findTopicUrls } = await import(join(ORIGINAL, "services/search/topic-match.js"));
const { isHostOrSubdomain } = await import(join(ORIGINAL, "utils/url-host.js"));
const { lookupById, lookupByAlias } = await import(join(ORIGINAL, "sources/registry.js"));
const { MIGRATION_URL_SUFFIXES, versionDocSuffixes } = await import(join(ORIGINAL, "sources/migration-paths.js"));

const enc = encodeURIComponent;
const para = (feature, i) => "Paragraph " + i + ": " + feature + " support is described in detail here, with the first version of each browser engine that shipped it and the notes that apply.\n";
/** A page of about `n` paragraphs that talks about `feature`. */
const page = (title, feature, n = 8) => "# " + title + "\n\n" + Array.from({ length: n }, (_, i) => para(feature, i)).join("\n");
const offTopic = "# Gardening notes\n\n" + Array.from({ length: 8 }, (_, i) => "Paragraph " + i + ": tomatoes need sun, water and a little patience before they ripen in late summer.\n").join("\n");
const log = (name, versions) => "# " + name + " changelog\n\n" + versions.map((v) => "## " + v + "\n\n" + Array.from({ length: 6 }, (_, i) => "- change " + i + " in " + v + ": fixed a bug in the parser and added an option to the config.\n").join("")).join("\n");
const releases = (versions) => "## Recent Releases\n\n" + versions.map((v) => "### v" + v + "\n_Published: 2026-11-0" + (v.length % 9 + 1) + "_\n- breaking: removed the legacy API in v" + v + "\n- upgrade note: rename the option in v" + v + "\n").join("\n");

const FEATURES = ["CSS container queries", "container queries", "Array.groupBy", "full :has() selector list support", "fetch API", "obscure-feature-xyz", "CSS grid layout", "Array.at()", ":has()", "dvh", "view transitions", "Promise.withResolvers", "structuredClone", "Intl.Segmenter", "css nesting", "html dialog element", "WebGPU", "Navigation API", "popover attribute", "scroll-driven animations", "flexbox gap", "Array.prototype.at", "optional chaining", "service workers", "web components", "IntersectionObserver", "CSS subgrid", "CSS :is() selector", "Temporal API", "import maps"];
const WEIRD = ["héllo wörld", "日本語", "👍🏽 thumbs", "a", "x".repeat(300), "CSS", "browser support", "dump all libraries", "  spaced   out  ", "C++ / C#", "a&b<c>"];

/** The candidate pages the offline run tries first: topic-map URLs on mozilla.org, reference pages before guides. */
function candidatesOf(feature) {
  const urls = findTopicUrls(feature).flatMap((t) => t.urls).filter((u) => isHostOrSubdomain(u, "mozilla.org"));
  const guide = (u) => /\/(Guides?|Learn)\//i.test(u);
  return urls.sort((a, b) => Number(guide(a)) - Number(guide(b)));
}

const GOOD = ["vercel/next.js", "facebook/react", "colinhacks/zod", "honojs/hono", "prisma/prisma", "drizzle-team/drizzle-orm", "tiangolo/fastapi", "psf/requests", "pandas-dev/pandas", "vitejs/vite"];
const ALIASES = ["next", "react", "zod", "hono", "prisma", "drizzle-orm", "fastapi", "requests", "pandas", "vite", "nuxt", "svelte", "vue", "angular", "express", "tailwindcss"];
const ODD = ["unknown-lib", "dump all libraries", "list everything", "export all", "npm:left-pad", "npm:express", "pypi:flask", "crates:serde", "go:github.com/gin-gonic/gin", "https://react.dev", "https://docs.example.com", "docs.example.com", "http://localhost:8080/docs", "https://127.0.0.1/x", "", "x", "a b", "héllo wörld", "UPPER", "../x", "a".repeat(200)].filter((s) => s !== "");

export async function buildInputs() {
  const inputs = [];
  for (const file of readdirSync(join(RUST, "app-cases")).filter((f) => f.endsWith(".toml")).sort()) {
    const found = await appCase(file, argvOf(readFileSync(join(RUST, "app-cases", file), "utf8")));
    if (found) inputs.push(found);
  }
  const reached = inputs.length;
  for (const file of readdirSync(join(RUST, "..", "src/tools")).filter((f) => f.endsWith(".test.ts")).sort()) {
    const hit = [["compat", "gt_compat"], ["migration", "gt_migration"], ["changelog", "gt_changelog"]].find(([p]) => file.startsWith(p));
    if (hit) inputs.push(...testCalls(file, hit[1]));
  }
  const add = (name, tool, args, seed) => inputs.push({ name, tool, args, ...(seed ? { seed } : {}) });
  const slug = (s) => String(s).slice(0, 36).replace(/[^a-z0-9]+/gi, "-");

  // gt_compat
  const compat = (name, args, seed) => add("compat-" + name, "gt_compat", args, seed);
  for (const f of [...FEATURES, ...WEIRD]) {
    compat(slug(f) + "-plain", { feature: f });
    compat(slug(f) + "-env", { feature: f, environments: ["chrome", "firefox"] });
  }
  for (const f of FEATURES.slice(0, 8)) {
    compat(slug(f) + "-env-mixed", { feature: f, environments: ["Chrome", "SAFARI", "node", "Deno"] });
    compat(slug(f) + "-env-empty", { feature: f, environments: [] });
    compat(slug(f) + "-tokens-1000", { feature: f, tokens: 1000 });
    compat(slug(f) + "-tokens-20000", { feature: f, tokens: 20000 });
  }
  const pageOn = (f) => page("MDN: " + f, f);
  for (const f of FEATURES.filter((_, k) => k % 3 === 0 || k < 3)) {
    const [first, second] = candidatesOf(f);
    const search = ["md:https://developer.mozilla.org/en-US/search?q=" + enc(f) + "+browser+compatibility", page("Search results for " + f, f, 4)];
    const caniuse = ["md:https://caniuse.com/?search=" + enc(f), page("Can I use " + f, f)];
    const seeded = (tag, seed, extra = {}) => compat(slug(f) + "-seed-" + tag, { feature: f, ...extra }, seed.map(([key, data]) => ({ key, data })));
    seeded("caniuse", [caniuse]);
    seeded("search", [search]);
    seeded("caniuse-and-search", [caniuse, search]);
    seeded("caniuse-off-topic", [["md:https://caniuse.com/?search=" + enc(f), offTopic]]);
    seeded("caniuse-short", [["md:https://caniuse.com/?search=" + enc(f), "# short page about " + f + "\n\nbrowser support"]]);
    if (first) {
      seeded("rendered", [["md:" + first, pageOn(f)]]);
      seeded("rendered-env", [["md:" + first, pageOn(f)]], { environments: ["chrome", "safari"] });
      seeded("rendered-tokens", [["md:" + first, pageOn(f)]], { tokens: 1000 });
      seeded("rendered-and-caniuse", [["md:" + first, pageOn(f)], caniuse]);
      seeded("rendered-off-topic", [["md:" + first, offTopic], caniuse]);
      seeded("rendered-short", [["md:" + first, "# MDN\n\n" + f]], {});
      if (second) seeded("rendered-second", [["md:" + first, offTopic], ["md:" + second, pageOn(f)]]);
    }
  }

  // gt_migration
  const migration = (name, args, seed) => add("migration-" + name, "gt_migration", args, seed);
  const pairs = [[], ["15", "16"], ["v15", "v16"], [undefined, "16"], ["3", "4"], ["", ""]];
  const pairArgs = ([from, to]) => ({ ...(from !== undefined ? { fromVersion: from } : {}), ...(to !== undefined ? { toVersion: to } : {}) });
  for (const id of [...GOOD, ...ALIASES.slice(0, 6)]) for (const p of pairs) migration(slug(id) + "-" + slug(JSON.stringify(p)), { libraryId: id, ...pairArgs(p) });
  for (const id of ODD) {
    migration("odd-" + slug(id), { libraryId: id });
    migration("odd-" + slug(id) + "-versions", { libraryId: id, fromVersion: "1", toVersion: "2" });
  }
  for (const tokens of [1000, 4000, 20000]) for (const p of [[], ["15", "16"]]) migration("tokens-" + tokens + "-" + p.length, { libraryId: "vercel/next.js", tokens, ...pairArgs(p) });
  const entry = (id) => lookupById(id) ?? lookupByAlias(id);
  const repoOf = (url) => url?.match(/github\.com\/([^/]+\/[^/]+)/)?.[1]?.replace(/\.git$/, "");
  for (const id of ["colinhacks/zod", "honojs/hono", "prisma/prisma", "tiangolo/fastapi", "drizzle-team/drizzle-orm"]) {
    const e = entry(id);
    if (!e) continue;
    const origin = new URL(e.docsUrl).origin;
    const repo = repoOf(e.githubUrl);
    const base = { libraryId: id };
    const seedDoc = (key, data) => ({ key, data });
    const guide = (to) => seedDoc("md:" + origin + versionDocSuffixes(to)[2], "---\ntitle: Upgrade to version " + to + "\n---\n\n" + page("Upgrading to " + to, "upgrade migration breaking changes", 12));
    migration(slug(id) + "-seed-version-guide", { ...base, fromVersion: "3", toVersion: "4" }, [guide("4")]);
    migration(slug(id) + "-seed-version-guide-first", { ...base, toVersion: "v4" }, [seedDoc("md:" + origin + versionDocSuffixes("v4")[0], page("Version 4", "upgrade migration breaking changes", 12))]);
    migration(slug(id) + "-seed-version-guide-short", { ...base, toVersion: "4" }, [seedDoc("md:" + origin + versionDocSuffixes("4")[2], "short page")]);
    migration(slug(id) + "-seed-conventional", base, [seedDoc("md:" + origin + MIGRATION_URL_SUFFIXES[2], page("Migration", "upgrade migration breaking changes", 12))]);
    migration(slug(id) + "-seed-conventional-last", { ...base, fromVersion: "1", toVersion: "2" }, [seedDoc("md:" + origin + MIGRATION_URL_SUFFIXES[MIGRATION_URL_SUFFIXES.length - 1], page("Upgrade", "upgrade migration breaking changes", 12))]);
    if (repo) {
      const doc = (path) => seedDoc("gh:" + repo + ":" + path, page("Migrating", "upgrade migration breaking changes", 10));
      const rel = seedDoc("gh-releases:" + repo, releases(["4.1.0", "4.0.0", "3.9.1"]));
      migration(slug(id) + "-seed-github-doc", base, [doc("MIGRATION.md")]);
      migration(slug(id) + "-seed-github-two-docs", base, [doc("MIGRATION.md"), doc("UPGRADING.md")]);
      migration(slug(id) + "-seed-github-three-docs", base, [doc("MIGRATION.md"), doc("UPGRADING.md"), doc("docs/migration.md")]);
      migration(slug(id) + "-seed-github-doc-versions", { ...base, fromVersion: "3", toVersion: "4" }, [doc("MIGRATION.md"), rel]);
      migration(slug(id) + "-seed-releases", base, [rel]);
      migration(slug(id) + "-seed-releases-versions", { ...base, fromVersion: "3", toVersion: "4" }, [rel]);
      migration(slug(id) + "-seed-releases-no-match", { ...base, fromVersion: "7", toVersion: "8" }, [rel]);
      migration(slug(id) + "-seed-all", { ...base, fromVersion: "3", toVersion: "4", tokens: 1000 }, [guide("4"), doc("MIGRATION.md"), rel]);
      migration(slug(id) + "-seed-short-doc", base, [seedDoc("gh:" + repo + ":MIGRATION.md", "too short")]);
    }
  }

  // gt_changelog
  const changelog = (name, args, seed) => add("changelog-" + name, "gt_changelog", args, seed);
  const versions = [undefined, "15", "v19", "99.99.99", "", "list everything"];
  for (const id of [...GOOD, ...ALIASES.slice(0, 6)]) for (const v of versions) changelog(slug(id) + "-" + slug(v ?? "none"), { libraryId: id, ...(v !== undefined ? { version: v } : {}) });
  for (const id of ODD) {
    changelog("odd-" + slug(id), { libraryId: id });
    changelog("odd-" + slug(id) + "-version", { libraryId: id, version: "2" });
  }
  for (const tokens of [1000, 1500, 4000, 20000]) for (const v of [undefined, "15"]) changelog("tokens-" + tokens + "-" + (v ?? "none"), { libraryId: "vitejs/vite", tokens, ...(v ? { version: v } : {}) });
  for (const id of ["colinhacks/zod", "honojs/hono", "prisma/prisma", "tiangolo/fastapi", "psf/requests"]) {
    const e = entry(id);
    if (!e) continue;
    const repo = repoOf(e.githubUrl);
    const seedDoc = (key, data) => ({ key, data });
    const body = log(e.name, ["4.2.0", "4.1.0", "4.0.0", "3.25.0", "3.24.0", "2.9.0"]);
    const docsChangelog = seedDoc("md:" + e.docsUrl + "/changelog", body);
    for (const v of [undefined, "4", "v3", "9"]) changelog(slug(id) + "-seed-docs-" + slug(v ?? "none"), { libraryId: id, ...(v ? { version: v } : {}) }, [docsChangelog]);
    changelog(slug(id) + "-seed-docs-tokens", { libraryId: id, tokens: 1000 }, [seedDoc("md:" + e.docsUrl + "/changelog", log(e.name, Array.from({ length: 40 }, (_, i) => "5." + i + ".0")))]);
    changelog(slug(id) + "-seed-docs-short", { libraryId: id }, [seedDoc("md:" + e.docsUrl + "/changelog", "too short to count")]);
    changelog(slug(id) + "-seed-docs-trimmed-short", { libraryId: id }, [seedDoc("md:" + e.docsUrl + "/changelog", "   " + "x".repeat(30) + "   \n\n   ")]);
    if (repo) {
      for (const v of [undefined, "4", "v4.1"]) {
        changelog(slug(id) + "-seed-releases-" + slug(v ?? "none"), { libraryId: id, ...(v ? { version: v } : {}) }, [seedDoc("gh-releases:" + repo, releases(["4.1.0", "4.0.0", "3.9.1"]))]);
        changelog(slug(id) + "-seed-file-" + slug(v ?? "none"), { libraryId: id, ...(v ? { version: v } : {}) }, [seedDoc("gh:" + repo + ":CHANGELOG.md", body)]);
      }
      changelog(slug(id) + "-seed-file-and-docs", { libraryId: id }, [seedDoc("gh:" + repo + ":CHANGELOG.md", body), docsChangelog]);
      changelog(slug(id) + "-seed-releases-and-file", { libraryId: id }, [seedDoc("gh-releases:" + repo, releases(["4.1.0"])), seedDoc("gh:" + repo + ":CHANGELOG.md", body)]);
    }
  }
  return { inputs, reached };
}
