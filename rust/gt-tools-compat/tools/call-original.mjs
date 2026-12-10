// Runs the original server (rust/original) over stdio, one fresh process per input, with the hermetic env of rust/ra.sh
// and a fresh copy of rust/fixtures, and prints one JSON line per input: {"tool", "args", "result", "structured"} or
// {"tool", "args", "error"}. "result" is what the server sends: the handler's answer without structuredContent (none of
// gt_compat, gt_migration, gt_changelog is in STRUCTURED_TOOLS of src/server/register-tools.ts). "structured" is the
// structuredContent the handler returns, null when it has none (call-handler.mjs).
// Run it without network:
//   bwrap --dev-bind / / --unshare-net /usr/bin/node call-original.mjs inputs.jsonl > out.jsonl
// inputs.jsonl: one {"tool": "gt_compat", "args": {...}, "seed": [{"file": "<sha256>.json", "body": "<json>"}]} per line;
// the seed files are written into the fresh copy of the frozen cache before the original runs.
import { spawn, spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const RUST = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const HERE = dirname(fileURLToPath(import.meta.url));
const inputs = readFileSync(process.argv[2], "utf8").split("\n").filter((l) => l.trim()).map((l) => JSON.parse(l));

function call(tool, args, seed) {
  const dir = mkdtempSync(join(tmpdir(), "gt-oracle-"));
  cpSync(join(RUST, "fixtures"), join(dir, "fixtures"), { recursive: true });
  for (const { file, body } of seed ?? []) writeFileSync(join(dir, "fixtures/gt-cache", file), body);
  const env = {
    PATH: process.env.PATH, HOME: join(dir, "fixtures/home"), GT_CACHE_DIR: join(dir, "fixtures/gt-cache"),
    GT_NO_UPDATE_CHECK: "1", GT_NO_WATERMARK: "1", GT_LOG_LEVEL: "error",
    GT_CACHE_TTL_MS: "999999999999", GT_SWR_STALE_TTL_MS: "999999999999",
  };
  const direct = spawnSync("/usr/bin/node", [join(HERE, "call-handler.mjs"), tool, JSON.stringify(args)], { cwd: dir, env, encoding: "utf8", maxBuffer: 1 << 28 });
  if (direct.status !== 0) throw new Error("handler run failed: " + direct.stderr);
  const handled = JSON.parse(direct.stdout);
  const { structuredContent, ...wire } = handled;
  const child = spawn("/usr/bin/node", [join(RUST, "original/index.js")], { cwd: dir, env, stdio: ["pipe", "pipe", "inherit"] });
  const msgs = [
    { jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "oracle", version: "1" } } },
    { jsonrpc: "2.0", method: "notifications/initialized" },
    { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: tool, arguments: args } },
  ];
  return new Promise((done) => {
    let buf = "";
    child.stdout.on("data", (d) => {
      buf += d;
      for (const line of buf.split("\n").slice(0, -1)) {
        const m = JSON.parse(line);
        if (m.id === 2) {
          child.stdin.end(); child.kill(); rmSync(dir, { recursive: true, force: true });
          if (!m.error && JSON.stringify(m.result) !== JSON.stringify(wire)) throw new Error("handler and server answers differ for " + tool + " " + JSON.stringify(args));
          done(m.error ? { tool, args, error: m.error } : { tool, args, result: m.result, structured: structuredContent ?? null });
        }
      }
      buf = buf.slice(buf.lastIndexOf("\n") + 1);
    });
    for (const m of msgs) child.stdin.write(JSON.stringify(m) + "\n");
  });
}

for (const { tool, args, seed } of inputs) process.stdout.write(JSON.stringify(await call(tool, args, seed)) + "\n");
