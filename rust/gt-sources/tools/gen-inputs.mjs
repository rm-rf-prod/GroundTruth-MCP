// Writes rust/sources-rs/inputs.jsonl: the real-world calls the unit record adds to the generated ones
// (registry lookups for every id, name and alias, fuzzySearch limits, minScores and tie-heavy queries).
// Run from the repo root: /usr/bin/node rust/gt-sources/tools/gen-inputs.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const reg = JSON.parse(readFileSync(here("../../gt-registry/data/registry.json"), "utf8"));
const entries = JSON.parse(readFileSync(here("../../gt-registry/data/entries.json"), "utf8")).entries;

const NaNv = { $num: "NaN" };
const Inf = { $num: "Infinity" };
const NegInf = { $num: "-Infinity" };
const undef = { $undefined: true };
const out = [];
const add = (fn, ...args) => out.push({ fn, args });

for (const id of reg.ids) add("lookupById", id);
for (const id of ["", "VERCEL/NEXT.JS", "vercel/next.js ", " vercel/next.js", "vercel", "next.js", "__proto__", "constructor", "toString", "hasOwnProperty", "facebook/react/", "FACEBOOK/react"]) add("lookupById", id);
for (const a of reg.aliases) add("lookupByAlias", a);
for (const e of entries) add("lookupByAlias", e.name);
for (const a of reg.aliases.filter((_, i) => i % 7 === 0)) add("lookupByAlias", a.toUpperCase());
for (const a of ["", " react", "react ", "__proto__", "constructor", "toString", "valueOf", "hasOwnProperty", "\u212a", "K8s", "\u0130", "Next.JS", "NEXT", "Node.js", "node.js", "@types/react", "REACT-DOM", "React Native", "sveltejs/svelte", "\u00e9", "a\u0301", "\ud83d\ude00"]) add("lookupByAlias", a);

for (const v of ["15", "v15", "vv15", "v", "", "1.2.3", "v1.2.3-beta.1", "16.0.0", "  v2", "V3", "latest", "x/../y", "\u00e9", "v\n4", "15 ", "v\u212a"]) add("versionDocSuffixes", v);

for (const e of entries) add("fuzzySearch", e.name, 2);
for (const a of reg.aliases.filter((_, i) => i % 5 === 0)) add("fuzzySearch", a, 3);
for (const id of reg.ids.filter((_, i) => i % 3 === 0)) add("fuzzySearch", id, 2);
const tags = [...new Set(entries.flatMap((e) => e.tags))];
for (const t of tags.filter((_, i) => i % 2 === 0)) add("fuzzySearch", t, 2);
for (const t of tags.filter((_, i) => i % 9 === 0)) add("fuzzySearch", t, 4, 20);
for (const c of "abcdefghijklmnopqrstuvwxyz0123456789-./_@ ") add("fuzzySearch", c, 6);
for (const q of ["js", "py", "ai", "db", "ui", "sql", "css", "api", "react", "next", "vue", "node", "go", "rust", "test", "http", "io", "dev", "lib", "kit"]) add("fuzzySearch", q, 30);
for (const q of ["js", "ai", "react", "orm", "auth", "e", "a"]) add("fuzzySearch", q, 60, 20);
for (const q of ["", " ", "REACT", "ReAcT", "Next.JS", "\u0130", "\u212a", "\u00df", "\u03a3", "\ud83d\ude00", "x".repeat(300), "react ".repeat(20), "zzzzzzzzzzzzzzzzz", ".*", "(", "[a-z]", "\\", "null", "undefined", "__proto__", "constructor"]) add("fuzzySearch", q);
for (const q of ["", "e", "react"]) add("fuzzySearch", q, 3);

const limits = [undef, 0, 1, 2, 2.5, 2.999, -1, -2, -0.5, 0.5, NaNv, Inf, NegInf, 1e21, 3, 7, 300, null, "3", true, {}, []];
for (const l of limits) add("fuzzySearch", "react", l);
for (const l of [undef, 0, 1, 2.5, -1, -3, NaNv, Inf, 3]) add("fuzzySearch", "vue", l, 1);
const mins = [undef, 0, -1, 1, 1.5, 10, 15, 20, 30, 50, 60, 90, 100, 150, 190, 1000, NaNv, Inf, NegInf, 20.5, null, "20", true];
for (const m of mins) for (const q of ["vite", "bundler", "react", "js"]) add("fuzzySearch", q, 4, m);
for (const m of [10, 15, 20, 60]) for (const q of ["e", "s"]) add("fuzzySearch", q, 12, m);
add("fuzzySearch");
add("fuzzySearch", null);
add("fuzzySearch", 5);
add("fuzzySearch", { toString: undef });
add("lookupById");
add("lookupById", null);
add("lookupByAlias");
add("lookupByAlias", 7);
add("versionDocSuffixes");
add("versionDocSuffixes", 15);

writeFileSync(here("../../sources-rs/inputs.jsonl"), out.map((r) => JSON.stringify(r)).join("\n") + "\n");
console.log(out.length + " inputs");
