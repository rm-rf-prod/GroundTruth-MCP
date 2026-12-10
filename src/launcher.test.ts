import { afterAll, describe, expect, it } from "vitest";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const launcher = fileURLToPath(new URL("../bin/gt-mcp.js", import.meta.url));
const platformDir = `${process.platform}-${process.arch}`;
const roots: string[] = [];

/** Package layout in a temp dir: the launcher, a Node entry that prints "js" and an optional native stub. */
function makeRoot(native?: { script: string; mode: number }): string {
  const root = mkdtempSync(join(tmpdir(), "gt-launcher-"));
  roots.push(root);
  mkdirSync(join(root, "bin"));
  mkdirSync(join(root, "dist"));
  writeFileSync(join(root, "package.json"), '{"type":"module"}\n');
  copyFileSync(launcher, join(root, "bin", "gt-mcp.js"));
  writeFileSync(
    join(root, "dist", "index.js"),
    'console.log("js");\nfor (const a of process.argv.slice(2)) console.log(a);\n',
  );
  if (native) {
    const dir = join(root, "native", platformDir);
    mkdirSync(dir, { recursive: true });
    const file = join(dir, "gt-mcp");
    writeFileSync(file, native.script);
    chmodSync(file, native.mode);
  }
  return root;
}

function run(root: string, env: Record<string, string> = {}) {
  const r = spawnSync(process.execPath, [join(root, "bin", "gt-mcp.js"), "docs", "a b"], {
    env: { ...process.env, GT_RUNTIME: "", ...env },
    encoding: "utf8",
    timeout: 20_000,
  });
  return { status: r.status, lines: r.stdout.split("\n").filter(Boolean) };
}

const stub = { script: '#!/bin/sh\necho native\nprintf "%s\\n" "$@"\nexit 3\n', mode: 0o755 };
const nativeIt = process.platform === "win32" ? it.skip : it;

afterAll(() => {
  for (const root of roots) rmSync(root, { recursive: true, force: true });
});

describe("bin/gt-mcp.js launcher", () => {
  nativeIt("runs the native binary with the arguments and passes its exit code on", () => {
    const r = run(makeRoot(stub));
    expect(r.lines).toEqual(["native", "docs", "a b"]);
    expect(r.status).toBe(3);
  });

  nativeIt("restores a missing executable bit before spawning", () => {
    const r = run(makeRoot({ ...stub, mode: 0o644 }));
    expect(r.lines[0]).toBe("native");
    expect(r.status).toBe(3);
  });

  nativeIt("falls back to the Node server when the binary cannot start", () => {
    const r = run(makeRoot({ script: "#!/nonexistent/interpreter\n", mode: 0o755 }));
    expect(r.lines).toEqual(["js", "docs", "a b"]);
    expect(r.status).toBe(0);
  });

  nativeIt("GT_RUNTIME=node runs the Node server even when a binary exists", () => {
    const r = run(makeRoot(stub), { GT_RUNTIME: "node" });
    expect(r.lines).toEqual(["js", "docs", "a b"]);
    expect(r.status).toBe(0);
  });

  it("runs the Node server when no binary ships for the platform", () => {
    const r = run(makeRoot());
    expect(r.lines).toEqual(["js", "docs", "a b"]);
    expect(r.status).toBe(0);
  });
});
