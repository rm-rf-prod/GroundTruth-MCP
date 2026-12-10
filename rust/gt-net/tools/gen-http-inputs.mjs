// Writes rust/http-rs/inputs-real.jsonl, the extra record cases of the http-rs unit: the address corpus of
// tests/data/ssrf-expected.json, the docsify URLs and hash inputs of tests/data/markdown-expected.json and the
// cached pages and URLs of tests/data/gt-cache-expected.json (real values, not generated ones).
// Run: /usr/bin/node rust/gt-net/tools/gen-http-inputs.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const data = join(dirname(fileURLToPath(import.meta.url)), "..", "tests", "data");
const load = (name) => JSON.parse(readFileSync(join(data, name), "utf8"));
const ssrf = load("ssrf-expected.json");
const markdown = load("markdown-expected.json");
const cache = load("gt-cache-expected.json").filter((e) => typeof e.data === "string");

const cases = [];
const add = (fn, ...args) => cases.push({ fn, args });
for (const row of ssrf) add("isBlockedIP", row.address);
const urls = new Set(markdown.docsify.map(([url]) => url));
for (const entry of cache) {
  const url = typeof entry.key === "string" ? entry.key.slice(entry.key.indexOf("http")) : "";
  if (url.startsWith("http")) {
    urls.add(url);
    const at = url.indexOf("/", 8);
    urls.add((at < 0 ? url : url.slice(0, at)) + "/#/" + url.slice(at + 1));
  }
}
for (const url of urls) add("docsifyToRaw", url);
const texts = new Set(markdown.hashes.map(([text]) => text));
for (const entry of cache) texts.add(entry.data);
for (const text of texts) add("hashContent", text);
add("fullDirect", null);
for (const entry of cache.slice(0, 12)) {
  add("fullDirect", { md: entry.data, thin: false });
  add("fullDirect", { md: entry.data, thin: true });
}
add("fullDirect", { md: "", thin: false });
add("fullDirect", { md: "x", thin: true });
writeFileSync(join(dirname(fileURLToPath(import.meta.url)), "..", "..", "http-rs", "inputs-real.jsonl"), cases.map((c) => JSON.stringify(c)).join("\n") + "\n");
console.log(JSON.stringify(Object.fromEntries([...new Set(cases.map((c) => c.fn))].map((fn) => [fn, cases.filter((c) => c.fn === fn).length]))));
