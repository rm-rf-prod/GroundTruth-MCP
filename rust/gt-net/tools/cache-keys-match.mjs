// node cache-keys-match.mjs <keylog> <gt-cache dir> <out.json>: maps each fixture file hash to the logged key that hashes to it.
import fs from "node:fs"; import crypto from "node:crypto";
const keys = [...new Set(fs.readFileSync(process.argv[2],"utf8").split("\n").filter(Boolean).map(l=>JSON.parse(l)))];
const names = new Set(fs.readdirSync(process.argv[3]).map(n=>n.replace(/\.json$/,"")));
const found = {};
for (const k of keys) { const h = crypto.createHash("sha256").update(k).digest("hex"); if (names.has(h)) found[h]=k; }
fs.writeFileSync(process.argv[4], JSON.stringify(found));
console.log(JSON.stringify({keys: keys.length, files: names.size, matched: Object.keys(found).length, missing: [...names].filter(n=>!found[n]).length}));
