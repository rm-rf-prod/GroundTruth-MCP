// Calls the original server (rust/original, a plain tsc build of src/) over stdio, one fresh process per
// input, with the hermetic env of rust/ra.sh and a fresh copy of rust/fixtures, and prints one JSON line
// per input: {"tool", "args", "result"} (the tools/call result) or {"tool", "args", "error"}.
// Run it without network, as the app cases were recorded:
//   bwrap --dev-bind / / --unshare-net /usr/bin/node rust/tools-oracle/call-original.mjs inputs.jsonl > expected.jsonl
// inputs.jsonl: one {"tool": "gt_audit", "args": {...}} per line.
import { spawn } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const RUST = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const inputs = readFileSync(process.argv[2], "utf8").split("\n").filter((l) => l.trim()).map((l) => JSON.parse(l));

function call(tool, args) {
  const dir = mkdtempSync(join(tmpdir(), "gt-oracle-"));
  const env = {
    PATH: process.env.PATH, HOME: join(dir, "fixtures/home"), GT_CACHE_DIR: join(dir, "fixtures/gt-cache"),
    GT_NO_UPDATE_CHECK: "1", GT_NO_WATERMARK: "1", GT_LOG_LEVEL: "error",
    GT_CACHE_TTL_MS: "999999999999", GT_SWR_STALE_TTL_MS: "999999999999",
  };
  const msgs = [
    { jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "oracle", version: "1" } } },
    { jsonrpc: "2.0", method: "notifications/initialized" },
    { jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: tool, arguments: args } },
  ];
  return new Promise((done) => {
    let child;
    let timer;
    let settled = false;
    // every exit path removes the fixture copy: leaked copies fill the tmpfs inode table
    const finish = (out) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      let grace;
      let cleaned = false;
      // the copy goes only once the child is gone, so its last writes cannot race the removal
      const cleanup = () => {
        if (cleaned) return;
        cleaned = true;
        clearTimeout(grace);
        try {
          rmSync(dir, { recursive: true, force: true });
        } catch (err) {
          process.stderr.write(`oracle: could not remove ${dir}: ${err}\n`);
        }
        done({ tool, args, ...out });
      };
      if (!child || child.exitCode !== null || child.signalCode !== null) return cleanup();
      child.once("close", cleanup);
      grace = setTimeout(cleanup, 10_000);
      child.kill();
    };
    try {
      cpSync(join(RUST, "fixtures"), join(dir, "fixtures"), { recursive: true });
      child = spawn("/usr/bin/node", [join(RUST, "original/index.js")], { cwd: dir, env, stdio: ["pipe", "pipe", "inherit"] });
    } catch (err) {
      return finish({ error: { message: String(err) } });
    }
    timer = setTimeout(() => finish({ error: { message: "oracle: no answer within 120 s" } }), 120_000);
    child.on("error", (err) => finish({ error: { message: String(err) } }));
    child.on("exit", (code, signal) => finish({ error: { message: `original exited (${code ?? signal}) before answering` } }));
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

for (const { tool, args } of inputs) process.stdout.write(JSON.stringify(await call(tool, args)) + "\n");
