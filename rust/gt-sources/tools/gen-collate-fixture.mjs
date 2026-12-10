// Writes tests/fixtures/collate.json: the order node's localeCompare gives printable ASCII, every registry id
// and 2000 synthetic strings over the id alphabet (case-only pairs and each punctuation mark included).
// Run from the repo root: /usr/bin/node rust/gt-sources/tools/gen-collate-fixture.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const ids = JSON.parse(readFileSync(here("../../gt-registry/data/registry.json"), "utf8")).ids;
const cmp = (a, b) => a.localeCompare(b);
const ascii = [];
for (let i = 32; i < 127; i++) ascii.push(String.fromCharCode(i));
const alphabet = "-./_0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
let seed = 12345;
const rnd = (n) => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed % n; };
const synthetic = new Set(["a", "A", "a-", "a-b", "A-b", "a-B", "ab", "aB", "Ab", "AB", "a.b", "a/b", "a_b", "a1", "A1", "10", "9", "a9", "_", "-", ".", "/", ""]);
for (const p of ascii) for (const q of ["a", "A", "1"]) { synthetic.add(q + p); synthetic.add(p + q); synthetic.add("x" + p + "y"); synthetic.add("x" + p + "Y"); }
while (synthetic.size < 2000) {
  let s = "";
  const len = 1 + rnd(6);
  for (let i = 0; i < len; i++) s += alphabet[rnd(alphabet.length)];
  synthetic.add(s);
}
const out = { ascii: ascii.sort(cmp), ids: [...ids].sort(cmp), synthetic: [...synthetic].sort(cmp) };
writeFileSync(here("../tests/fixtures/collate.json"), JSON.stringify(out) + "\n");
console.log(out.ids.length + " ids, " + out.synthetic.length + " synthetic");
