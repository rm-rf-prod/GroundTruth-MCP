// Makes tests/data/negatives-expected.json: a trace of the original's negative caches under a pinned clock.
// Run from the repository root:
//   node node_modules/tsx/dist/cli.mjs rust/gt-net/tools/gen-negatives-expected.mts
import fs from "node:fs";
import {
  breaksNegotiation, clearNegativeCache, isKnownMissing, isOversize, rememberBrokenNegotiation, rememberMissing,
  rememberOversize,
} from "../../../src/services/http/negative-cache.ts";

let clock = 1_000_000;
Date.now = () => clock;
type Op = { op: string; url: string; at: number };
const ops: Op[] = [];
const u = (i: number) => "https://h" + i + ".dev/p";
for (let i = 0; i < 2100; i++) ops.push({ op: "missing+", url: u(i), at: 1000 + i });
for (const i of [0, 1, 99, 100, 101, 2098, 2099]) ops.push({ op: "missing?", url: u(i), at: 5000 });
// TTL edges: remembered at 5000 + 120000 expiry; checks around it.
ops.push({ op: "missing+", url: "https://ttl.dev/a", at: 6000 });
for (const at of [6000, 125999, 126000, 126001, 200000]) ops.push({ op: "missing?", url: "https://ttl.dev/a", at });
// Re-remembering an existing key at capacity evicts the oldest but keeps the key's slot.
ops.push({ op: "missing+", url: u(2099), at: 300000 });
ops.push({ op: "missing?", url: u(2099), at: 300001 });
ops.push({ op: "missing?", url: u(2098), at: 300001 });
ops.push({ op: "missing+", url: "https://ttl.dev/a", at: 300002 });
for (const i of [0, 1, 2]) ops.push({ op: "oversize+", url: u(i), at: 400000 + i });
for (const at of [400010, 400000 + 86_400_000 + 0, 400000 + 86_400_000 + 1, 400002 + 86_400_000]) ops.push({ op: "oversize?", url: u(0), at });
ops.push({ op: "oversize?", url: u(2), at: 400002 + 86_399_999 });
ops.push({ op: "oversize?", url: u(2), at: 400002 + 86_400_000 });
for (const url of ["https://react.dev/x", "https://nuxt.com:8443/a", "http://[::1]:3000/a", "http://[::1]/a", "https://EXAMPLE.com:443/x", "mailto:a@b.c", "not a url", "file:///etc/hosts", "https://u:p@h.dev/x"]) {
  ops.push({ op: "broken?", url, at: 0 });
  ops.push({ op: "broken+", url, at: 0 });
  ops.push({ op: "broken?", url, at: 0 });
}
for (const url of ["https://react.dev/other", "https://react.dev:443/x", "http://react.dev/x", "https://nuxt.com/a", "https://nuxt.com:8443/b", "http://[::1]:80/z", "https://example.com/y", ""]) ops.push({ op: "broken?", url, at: 0 });
for (let i = 0; i < 2002; i++) { ops.push({ op: "broken+", url: "https://b" + i + ".dev/", at: 0 }); }
for (const i of [0, 1, 1999, 2000, 2001]) ops.push({ op: "broken?", url: "https://b" + i + ".dev/", at: 0 });
ops.push({ op: "clear", url: "", at: 500000 });
for (const url of [u(2099), "https://react.dev/x", u(0)]) for (const op of ["missing?", "oversize?", "broken?"]) ops.push({ op, url, at: 500001 });

const out: Array<boolean | null> = [];
for (const o of ops) {
  clock = o.at;
  switch (o.op) {
    case "missing+": rememberMissing(o.url); out.push(null); break;
    case "missing?": out.push(isKnownMissing(o.url)); break;
    case "oversize+": rememberOversize(o.url); out.push(null); break;
    case "oversize?": out.push(isOversize(o.url)); break;
    case "broken+": rememberBrokenNegotiation(o.url); out.push(null); break;
    case "broken?": out.push(breaksNegotiation(o.url)); break;
    case "clear": clearNegativeCache(); out.push(null); break;
  }
}
fs.writeFileSync("rust/gt-net/tests/data/negatives-expected.json", JSON.stringify({ ops, out }));
console.log(JSON.stringify({ ops: ops.length, trues: out.filter((x) => x === true).length }));
