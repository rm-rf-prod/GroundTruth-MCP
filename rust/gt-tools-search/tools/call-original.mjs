// Runs the original for each input and prints one JSON line per input:
//   {"tool", "args", "result", "structured"} or {"tool", "args", "error"}.
// "result" is what the server sends for the call (the handler's answer without structuredContent, except for the tools
// the server keeps it for: STRUCTURED_TOOLS in src/server/register-tools.ts), "structured" the structuredContent the
// handler returns, null when it has none. The handler runs directly (call-handler.mjs) in a fresh copy of rust/fixtures,
// and the server (rust/original/index.js) answers the same call in another fresh copy: a run that stores something
// (the snippet index, a search answer) must not change the answer of the other. The two answers must agree once the
// volatile bytes are normalized; "differs" is set when they do not.
// Run it without network:
//   bwrap --dev-bind / / --unshare-net /usr/bin/node call-original.mjs inputs.jsonl > out.jsonl
// inputs.jsonl: one {"tool", "args", "cwd": "/abs/dir", "env": {"NAME": "value"}} per line (cwd and env optional).
import { spawn, spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { normalize } from "./normalize.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const RUST = resolve(HERE, "../..");
const KEEPS_STRUCTURED = new Set(["gt_resolve_library", "gt_batch_resolve", "gt_dispatch"]);
const inputs = readFileSync(process.argv[2], "utf8").split("\n").filter((l) => l.trim()).map((l) => JSON.parse(l));

function freshCopy() {
  const dir = mkdtempSync(join(tmpdir(), "gt-oracle-"));
  cpSync(join(RUST, "fixtures"), join(dir, "fixtures"), { recursive: true });
  return dir;
}

function hermetic(dir, extra) {
  return {
    PATH: process.env.PATH, HOME: join(dir, "fixtures/home"), GT_CACHE_DIR: join(dir, "fixtures/gt-cache"),
    GT_NO_UPDATE_CHECK: "1", GT_NO_WATERMARK: "1", GT_LOG_LEVEL: "error",
    GT_CACHE_TTL_MS: "999999999999", GT_SWR_STALE_TTL_MS: "999999999999", ...extra,
  };
}

function handle(tool, args, cwd, extra) {
  const dir = freshCopy();
  try {
    const run = spawnSync("/usr/bin/node", [join(HERE, "call-handler.mjs"), tool, JSON.stringify(args)], { cwd: cwd ?? dir, env: hermetic(dir, extra), encoding: "utf8", maxBuffer: 1 << 28, timeout: 150_000 });
    if (run.status !== 0) throw new Error("handler run failed: " + run.stderr);
    return JSON.parse(run.stdout);
  } finally { rmSync(dir, { recursive: true, force: true }); }
}

function serve(tool, args, cwd, extra) {
  const dir = freshCopy();
  const msgs = [
    { jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "oracle", version: "1" } } },
    { jsonrpc: "2.0", method: "notifications/initialized" },
    { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: tool, arguments: args } },
  ];
  return new Promise((done) => {
    const child = spawn("/usr/bin/node", [join(RUST, "original/index.js")], { cwd: cwd ?? dir, env: hermetic(dir, extra), stdio: ["pipe", "pipe", "inherit"] });
    let settled = false;
    const finish = (out) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      const cleanup = () => { rmSync(dir, { recursive: true, force: true }); done(out); };
      if (child.exitCode !== null || child.signalCode !== null) return cleanup();
      child.once("close", cleanup);
      child.kill();
    };
    const timer = setTimeout(() => finish({ error: { message: "oracle: no answer within 150 s" } }), 150_000);
    child.on("error", (err) => finish({ error: { message: String(err) } }));
    child.on("exit", (code, signal) => finish({ error: { message: "original exited (" + (code ?? signal) + ") before answering" } }));
    child.stdin.on("error", () => {});
    let buf = "";
    child.stdout.on("data", (d) => {
      buf += d;
      const lines = buf.split("\n");
      buf = lines.pop();
      for (const line of lines) {
        let m;
        try { m = JSON.parse(line); } catch { continue; }
        if (m.id === 2) finish(m.error ? { error: m.error } : { result: m.result });
      }
    });
    for (const m of msgs) child.stdin.write(JSON.stringify(m) + "\n");
  });
}

for (const { tool, args, cwd, env } of inputs) {
  const handled = handle(tool, args, cwd, env);
  const { structuredContent, ...text } = handled;
  const wire = KEEPS_STRUCTURED.has(tool) ? handled : text;
  const served = await serve(tool, args, cwd, env);
  const differs = served.error ? true : normalize(JSON.stringify(served.result)) !== normalize(JSON.stringify(wire));
  process.stdout.write(JSON.stringify({ tool, args, result: wire, structured: structuredContent ?? null, ...(differs ? { differs: served } : {}) }) + "\n");
}
