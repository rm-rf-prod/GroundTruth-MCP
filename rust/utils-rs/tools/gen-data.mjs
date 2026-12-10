// Dumps the data tables of the original that the Rust port embeds (ADR-005), into gt-core/data/.
// Run from the repo root: node node_modules/tsx/dist/cli.mjs rust/utils-rs/tools/gen-data.mjs
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { LIBRARY_REGISTRY, lookupByAlias } from "../../../src/sources/registry.ts";
import { NOISE_PHRASES, FUNCTION_WORDS, ECOSYSTEM_WORDS } from "../../../src/sources/intent-hints.ts";
import { NAV_FOOTER_PATTERNS } from "../../../src/sources/nav-patterns.ts";
import { META_TOKENS, TOPIC_SYNONYMS, STOP_WORDS } from "../../../src/sources/topic-synonyms.ts";
import { INJECTION_PATTERNS } from "../../../src/constants.ts";

const out = fileURLToPath(new URL("../../gt-core/data/", import.meta.url));
mkdirSync(out, { recursive: true });
// --check: fail when a committed table differs from the original's export (ADR-011).
const check = process.argv.includes("--check");
let stale = 0;
const outFor = (name) => (name === "registry" || name === "entries" || name === "owners" ? fileURLToPath(new URL("../../gt-registry/data/", import.meta.url)) : out);
const dump = (name, value) => {
  const text = JSON.stringify(value) + "\n";
  if (!check) return writeFileSync(outFor(name) + name + ".json", text);
  if (readFileSync(outFor(name) + name + ".json", "utf8") !== text) { console.error("stale: " + name + ".json"); stale++; }
};
process.on("exit", () => { if (check) { console.error(stale ? stale + " stale tables" : "data tables equal the original"); process.exitCode = stale ? 1 : 0; } });
// SERVER_VERSION needs no check here: gt-core's build.rs reads it from package.json.
// The object literal of a const in the original's source, evaluated as JavaScript so string escapes and
// comments mean what they mean there. Fails when the declaration, the closing "\n};" or the count is off.
const literal = (file, name, count) => {
  const text = readFileSync(fileURLToPath(new URL("../../../src/utils/" + file, import.meta.url)), "utf8");
  const decl = text.indexOf("const " + name);
  const eq = text.indexOf("=", decl);
  const start = text.indexOf("{", eq);
  const end = text.indexOf("\n};", start);
  if (decl < 0 || eq < 0 || start < 0 || end < 0) throw new Error(name + ": declaration or closing \\n}; not found in " + file);
  const table = new Function("return " + text.slice(start, end + 2))();
  const got = Object.keys(table).length;
  if (got !== count) throw new Error(name + ": expected " + count + " entries, found " + got);
  if (Object.values(table).some((v) => typeof v !== "string")) throw new Error(name + ": a value is not a string");
  return table;
};
const res = (list) => list.map((r) => [r.source, r.flags.replace("g", "")]);
dump("nav", res(NAV_FOOTER_PATTERNS));
dump("injection", res(INJECTION_PATTERNS));
dump("vocab", { stop: [...STOP_WORDS], meta: [...META_TOKENS], synonyms: TOPIC_SYNONYMS });
const aliases = new Set();
for (const l of LIBRARY_REGISTRY) {
  for (const k of [l.name, ...l.aliases, l.npmPackage, l.pypiPackage]) if (k) aliases.add(k.toLowerCase());
}
dump("registry", { ids: [...new Set(LIBRARY_REGISTRY.map((l) => l.id))], aliases: [...aliases] });
// entries: the whole registry; owners[i]: index of the entry lookupByAlias returns for aliases[i].
dump("entries", { entries: LIBRARY_REGISTRY });
// test-only oracle, never embedded at runtime
dump("owners", [...aliases].map((a) => LIBRARY_REGISTRY.indexOf(lookupByAlias(a))));
dump("intent", { noise: res(NOISE_PHRASES), function: [...FUNCTION_WORDS], ecosystem: Object.fromEntries(ECOSYSTEM_WORDS) });
dump("entities", { named: literal("decode-entities.ts", "NAMED_ENTITIES", 103), homoglyphs: literal("injection-scan.ts", "HOMOGLYPHS", 41) });
