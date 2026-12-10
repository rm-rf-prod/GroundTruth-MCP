// Shared helpers of the golden-data generators: write each table to data/, or with --check fail when a
// committed table differs from what the original produces now.
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const root = fileURLToPath(new URL("../../../", import.meta.url));
export const dataDir = fileURLToPath(new URL("../data/", import.meta.url));
export const testDataDir = fileURLToPath(new URL("../tests/data/", import.meta.url));
export const check = process.argv.includes("--check");
let stale = 0;

/** Writes (or with --check compares) one JSON table. */
export function dump(dir, name, value) {
  mkdirSync(dir, { recursive: true });
  const text = JSON.stringify(value) + "\n";
  const path = dir + name + ".json";
  if (!check) return writeFileSync(path, text);
  let have = "";
  try { have = readFileSync(path, "utf8"); } catch { /* missing counts as stale */ }
  if (have !== text) { console.error("stale: " + name + ".json"); stale++; }
}

/** The hermetic environment every generator runs the original in (same values as rust/ra.sh). */
export function hermeticEnv(extra = {}) {
  const fixtures = root + "rust/fixtures/";
  return {
    PATH: "/usr/bin:/bin", HOME: fixtures + "home", GT_CACHE_DIR: fixtures + "gt-cache",
    XDG_DATA_HOME: process.env.TMPDIR ?? "/tmp", GT_NO_UPDATE_CHECK: "1", GT_NO_WATERMARK: "1", GT_LOG_LEVEL: "error",
    GT_CACHE_TTL_MS: "999999999999", GT_SWR_STALE_TTL_MS: "999999999999", ...extra,
  };
}

process.on("exit", () => {
  if (check) { console.error(stale ? stale + " stale tables" : "tables equal the original"); process.exitCode = stale ? 1 : 0; }
});
