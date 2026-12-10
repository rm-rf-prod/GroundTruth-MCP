// Makes tests/data/gt-cache-expected.json: every entry of rust/fixtures/gt-cache read through the original DiskCache
// (src/services/disk-cache.ts), keyed where a replay of the app cases found the cache key (see cache-keys-preload.mjs
// and cache-keys-match.mjs). Work on a copy of the fixture: get() removes entries it finds expired or corrupt.
//   GT_CACHE_DIR=<copy> GT_CACHE_TTL_MS=999999999999 GT_SWR_STALE_TTL_MS=999999999999 GT_LOG_LEVEL=error \
//     node node_modules/tsx/dist/cli.mjs rust/gt-net/tools/gen-gt-cache-expected.mts <copy> <hash-to-key.json> <out.json>
import fs from "node:fs";
import path from "node:path";
import { DiskCache } from "../../../src/services/disk-cache.ts";
const dir = process.argv[2];
const found: Record<string,string> = JSON.parse(fs.readFileSync(process.argv[3], "utf8"));
const out: unknown[] = [];
const loneSurrogate = (s: string) => !s.isWellFormed();
for (const n of fs.readdirSync(dir).sort()) {
  const hash = n.replace(/\.json$/, "");
  const dc = new DiskCache(dir) as unknown as { keyToPath: (k: string) => string; get: (k: string, r?: unknown) => Promise<string | undefined> };
  dc.keyToPath = () => path.join(dir, hash + ".json");
  let exp: number | null = null;
  const data = await dc.get("x", { maxStaleMs: 1000, onHit: (e: number) => { exp = e; } });
  out.push({ hash, key: found[hash] ?? null, hit: data !== undefined, expiresAt: exp, loneSurrogate: data !== undefined && loneSurrogate(data), dataLen: data?.length ?? null, data: data === undefined ? null : (loneSurrogate(data) ? data.toWellFormed() : data) });
}
fs.writeFileSync(process.argv[4], JSON.stringify(out));
console.log(JSON.stringify({ n: out.length, hits: out.filter((o: any) => o.hit).length, keyed: out.filter((o: any) => o.key !== null).length, lone: out.filter((o: any) => o.loneSurrogate).length }));
