// Dumps the source tables of the original that gt-sources embeds (ADR-005, ADR-011) into gt-sources/data/.
// Run from the repo root: /usr/bin/node node_modules/tsx/dist/cli.mjs rust/gt-sources/tools/gen-sources.mjs
// --check fails (exit 1) on any difference from the original's exports. --dir <dir> reads the data from
// another folder (used to prove that a tampered table is caught).
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { AUDIT_PATTERNS, S, DYNAMIC_CODE_RE, DSIN_RE, CMD_INJECT_RE } from "../../../src/sources/audit-patterns.ts";
import { FIX_TARGET_GROUPS, PYTHON_FIX_URLS, KEYWORD_TO_LIB } from "../../../src/sources/audit-fix-urls.ts";
import { BEST_PRACTICES_URLS, GENERIC_BP_SUFFIXES } from "../../../src/sources/best-practice-urls.ts";
import { DEFAULT_URL_PATTERNS } from "../../../src/sources/doc-url-patterns.ts";
import { VERB_HINTS, URL_RE, GENERIC_WORDS, LIBRARY_ANCHORS, INTENT_WORDS, ECOSYSTEM_WORDS } from "../../../src/sources/intent-hints.ts";
import { MIGRATION_PATHS, MIGRATION_URL_SUFFIXES } from "../../../src/sources/migration-paths.ts";
import { ROUTING_RATIONALE, ROUTING_FALLBACK } from "../../../src/sources/routing-rationale.ts";
import { SKIP_DEPS } from "../../../src/sources/skip-deps.ts";
import { STOP_WORDS, VERSION_TOKEN } from "../../../src/sources/topic-synonyms.ts";
import { TOPIC_URL_MAP } from "../../../src/sources/topic-urls.ts";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const args = process.argv.slice(2);
const check = args.includes("--check");
const dirArg = args.indexOf("--dir");
const dir = dirArg >= 0 ? args[dirArg + 1].replace(/\/?$/, "/") : here("../data/");
if (!check) mkdirSync(dir, { recursive: true });
let stale = 0;
const dump = (name, value) => {
  const text = JSON.stringify(value) + "\n";
  if (!check) return writeFileSync(dir + name + ".json", text);
  let have = null;
  try { have = readFileSync(dir + name + ".json", "utf8"); } catch { /* missing counts as stale */ }
  if (have !== text) { console.error("stale: " + name + ".json"); stale++; }
};
const fail = (msg) => { console.error("stale: " + msg); stale++; };
process.on("exit", () => { if (check) { console.error(stale ? stale + " stale tables" : "data tables equal the original"); process.exitCode = stale ? 1 : 0; } });

const re = (r) => [r.source, r.flags.replace("g", "")];
const auditText = readFileSync(here("../../../src/sources/audit-patterns.ts"), "utf8");

// The helper constants above AUDIT_PATTERNS, evaluated as JavaScript so the non-exported FS_USER_INPUT_RE
// is covered too; the three exported ones must agree with the module's own.
const pre = auditText.slice(auditText.indexOf("export const S = {"), auditText.indexOf("export const AUDIT_PATTERNS"));
const helpers = new Function(pre.replace(/export /g, "").replace(/ as const/g, "") + "; return { S, DYNAMIC_CODE_RE, DSIN_RE, CMD_INJECT_RE, FS_USER_INPUT_RE };")();
for (const [k, v] of Object.entries({ DYNAMIC_CODE_RE, DSIN_RE, CMD_INJECT_RE })) {
  if (helpers[k].source !== v.source || helpers[k].flags !== v.flags) fail("helper " + k + " differs from the module export");
}
if (JSON.stringify(helpers.S) !== JSON.stringify(S)) fail("helper S differs from the module export");

// Every regex literal inside AUDIT_PATTERNS, in source order: the Rust port writes each through re!() in that order.
const sf = ts.createSourceFile("audit-patterns.ts", auditText, ts.ScriptTarget.Latest, true);
let init;
const find = (n) => { if (ts.isVariableDeclaration(n) && n.name.getText() === "AUDIT_PATTERNS") init = n.initializer; else ts.forEachChild(n, find); };
find(sf);
const sites = [];
const walk = (n) => {
  if (n.kind === ts.SyntaxKind.RegularExpressionLiteral) {
    const t = n.getText();
    const i = t.lastIndexOf("/");
    sites.push([t.slice(1, i), t.slice(i + 1)]);
  }
  ts.forEachChild(n, walk);
};
walk(init);

dump("audit_patterns", {
  patterns: AUDIT_PATTERNS.map(({ test, ...fields }) => fields),
  s: S,
  regexes: { dynamicCode: re(DYNAMIC_CODE_RE), dsin: re(DSIN_RE), cmdInject: re(CMD_INJECT_RE), fsUserInput: re(helpers.FS_USER_INPUT_RE) },
});
dump("audit_regex_sites", sites);
dump("audit_fix_urls", {
  groups: FIX_TARGET_GROUPS.map((g) => ({ match: re(g.match), targets: g.targets.map(([r, u]) => [re(r), u]), fallback: g.fallback })),
  python: { match: re(PYTHON_FIX_URLS.match), securityMatch: re(PYTHON_FIX_URLS.securityMatch), security: PYTHON_FIX_URLS.security, style: PYTHON_FIX_URLS.style },
  keywordToLib: KEYWORD_TO_LIB.map(([r, lib]) => [re(r), lib]),
});
dump("best_practice_urls", { urls: BEST_PRACTICES_URLS, genericSuffixes: GENERIC_BP_SUFFIXES });
dump("doc_url_patterns", DEFAULT_URL_PATTERNS);
dump("intent_hints", { verbHints: VERB_HINTS, urlRe: re(URL_RE), genericWords: [...GENERIC_WORDS], libraryAnchors: [...LIBRARY_ANCHORS], intentWords: [...INTENT_WORDS] });
dump("migration_paths", { paths: MIGRATION_PATHS, urlSuffixes: MIGRATION_URL_SUFFIXES });
dump("routing_rationale", { rationale: ROUTING_RATIONALE, fallback: ROUTING_FALLBACK });
dump("skip_deps", [...SKIP_DEPS]);
dump("topic_synonyms", { versionToken: re(VERSION_TOKEN) });
dump("topic_urls", TOPIC_URL_MAP);

// Tables gt-sources reads from gt-core's data (one copy only): they must equal the original too.
const core = (f) => JSON.parse(readFileSync(here("../../gt-core/data/" + f), "utf8"));
if (JSON.stringify(core("vocab.json").stop) !== JSON.stringify([...STOP_WORDS])) fail("gt-core vocab.json stop");
if (JSON.stringify(core("intent.json").ecosystem) !== JSON.stringify(Object.fromEntries(ECOSYSTEM_WORDS))) fail("gt-core intent.json ecosystem");
