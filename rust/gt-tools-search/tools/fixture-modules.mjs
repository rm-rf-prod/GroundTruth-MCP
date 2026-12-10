// The module-level cases: pub functions of the crate that no tool of this crate reaches with all their branches
// (resolve-format, snippets-report, snippets-resolve, best-practices-report, docs-resolve, docs-report, the evidence
// block and note). The original answers run in one child process with the hermetic env of call-original.mjs.
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));

export async function buildModuleCases() {
  const env = {
    PATH: process.env.PATH, HOME: "/nonexistent", GT_NO_UPDATE_CHECK: "1", GT_NO_WATERMARK: "1", GT_LOG_LEVEL: "error",
  };
  const run = spawnSync("/usr/bin/node", [join(HERE, "call-module.mjs")], { env, encoding: "utf8", maxBuffer: 1 << 28 });
  if (run.status !== 0) throw new Error("module cases failed: " + run.stderr);
  return JSON.parse(run.stdout);
}
