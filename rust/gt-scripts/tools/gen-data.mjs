// Writes data/doc-maps.json from the original's scripts/lib/registry-doc-maps.mjs.
// node rust/gt-scripts/tools/gen-data.mjs           write
// node rust/gt-scripts/tools/gen-data.mjs --check   fail unless the file equals the original's exports
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "..", "..", "..");
const target = join(here, "..", "data", "doc-maps.json");
const { URL_PATTERN_MAP, BP_PATH_MAP } = await import(join(repo, "scripts", "lib", "registry-doc-maps.mjs"));
const tables = { url_pattern_map: URL_PATTERN_MAP, bp_path_map: BP_PATH_MAP };
const text = JSON.stringify(tables, null, 1) + "\n";

if (process.argv.includes("--check")) {
  const onDisk = JSON.parse(readFileSync(target, "utf-8"));
  const sameOrder = (a, b) => isDeepStrictEqual(Object.keys(a), Object.keys(b));
  const ok =
    isDeepStrictEqual(onDisk, tables) &&
    sameOrder(onDisk.url_pattern_map, URL_PATTERN_MAP) &&
    sameOrder(onDisk.bp_path_map, BP_PATH_MAP) &&
    readFileSync(target, "utf-8") === text;
  console.log(ok ? "doc-maps.json equals the original tables" : "doc-maps.json differs from the original tables");
  process.exit(ok ? 0 : 1);
}
writeFileSync(target, text);
console.log("wrote " + target);
