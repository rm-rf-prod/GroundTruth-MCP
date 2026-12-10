#!/usr/bin/env node
import { spawn } from "node:child_process";
import { accessSync, chmodSync, constants } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const exe = join(
  root,
  "native",
  `${process.platform}-${process.arch}`,
  process.platform === "win32" ? "gt-mcp.exe" : "gt-mcp",
);

// dist/index.js has no main check: importing it runs the app on process.argv.slice(2),
// which is the same argument list as when it is started directly.
const runNode = () => import("../dist/index.js");

// A tarball extract can drop the mode bit, so try to restore it before giving up.
function executable(path) {
  try {
    accessSync(path, constants.X_OK);
    return true;
  } catch {
    try {
      chmodSync(path, 0o755);
      accessSync(path, constants.X_OK);
      return true;
    } catch {
      return false;
    }
  }
}

function runNative() {
  const child = spawn(exe, process.argv.slice(2), { stdio: "inherit", windowsHide: true });
  const signals = ["SIGINT", "SIGTERM", "SIGHUP"];
  const forward = (signal) => child.kill(signal);
  const detach = () => signals.forEach((s) => process.off(s, forward));
  signals.forEach((s) => process.on(s, forward));

  let started = false;
  child.on("spawn", () => {
    started = true;
  });
  child.on("error", () => {
    // ENOENT, EACCES or a wrong CPU type: the binary never ran, so the Node server takes over.
    if (started) return;
    detach();
    void runNode();
  });
  child.on("exit", (code, signal) => {
    detach();
    if (signal) {
      process.exitCode = 1; // only reached if the re-raised signal does not end this process
      process.kill(process.pid, signal);
    } else {
      process.exit(code ?? 1);
    }
  });
}

if (process.env.GT_RUNTIME === "node" || !executable(exe)) await runNode();
else runNative();
