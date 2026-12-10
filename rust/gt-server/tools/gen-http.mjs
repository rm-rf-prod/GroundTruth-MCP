// Records how the original answers raw HTTP requests in each of its HTTP configurations, as golden data for the
// Rust server tests: tests/data/http-battery.json. Run from the repo root: node rust/gt-server/tools/gen-http.mjs
import { spawn } from "node:child_process";
import net from "node:net";
import { dump, hermeticEnv, root, testDataDir } from "./gen-lib.mjs";
import { configs } from "./gen-http-cases.mjs";

function raw(req, host) {
  const headers = { host: "127.0.0.1", connection: "close", ...req.headers };
  if (host !== undefined) headers.host = headers.host === "127.0.0.1" ? host : headers.host;
  const body = req.body === undefined ? undefined : Buffer.from(req.body);
  if (body !== undefined && headers["content-length"] === undefined) headers["content-length"] = String(body.length);
  const head = [req.method + " " + req.path + " HTTP/1.1", ...Object.entries(headers).filter(([, v]) => v !== undefined && v !== null).map(([k, v]) => k + ": " + v)].join("\r\n") + "\r\n\r\n";
  return { head, body };
}

/** The response is whole: the declared length arrived, or the chunked body ended. */
function complete(data) {
  const text = data.toString("latin1");
  const split = text.indexOf("\r\n\r\n");
  if (split < 0) return false;
  const head = text.slice(0, split).toLowerCase();
  const length = head.match(/content-length: (\d+)/);
  if (length) return data.length - (split + 4) >= Number(length[1]);
  return head.includes("transfer-encoding: chunked") && text.endsWith("0\r\n\r\n");
}

function exchange(port, head, body, listenMs) {
  return new Promise((resolve) => {
    const socket = net.connect(port, "127.0.0.1");
    const chunks = [];
    let done = false;
    const finish = (timedOut) => { if (done) return; done = true; socket.destroy(); resolve({ data: Buffer.concat(chunks), timedOut }); };
    socket.on("data", (c) => { chunks.push(c); if (complete(Buffer.concat(chunks))) setTimeout(() => finish(false), 30); }); socket.on("end", () => finish(false)); socket.on("error", () => finish(false)); socket.on("close", () => finish(false));
    socket.write(head); if (body && body.length) socket.write(body);
    setTimeout(() => finish(true), listenMs);
  });
}

function parse(data) {
  const text = data.toString("latin1");
  const split = text.indexOf("\r\n\r\n");
  if (split < 0) return { status: 0, headers: [], body: "" };
  const lines = text.slice(0, split).split("\r\n");
  const status = Number(lines[0].split(" ")[1]);
  const headers = lines.slice(1).map((l) => [l.slice(0, l.indexOf(":")).toLowerCase(), l.slice(l.indexOf(":") + 1).trim()]);
  let bodyBytes = data.subarray(Buffer.byteLength(text.slice(0, split + 4), "latin1"));
  if (headers.some(([k, v]) => k === "transfer-encoding" && v.includes("chunked"))) {
    const parts = []; let rest = bodyBytes;
    for (;;) {
      const eol = rest.indexOf("\r\n"); if (eol < 0) break;
      const size = parseInt(rest.subarray(0, eol).toString(), 16); if (!size) break;
      parts.push(rest.subarray(eol + 2, eol + 2 + size)); rest = rest.subarray(eol + 2 + size + 2);
    }
    bodyBytes = Buffer.concat(parts);
  }
  return { status, headers, body: bodyBytes.toString("utf8") };
}

const DROP = new Set(["date", "connection", "keep-alive", "content-length", "transfer-encoding"]);
const out = [];
for (const cfg of configs) {
  const port = 20000 + Math.floor(Math.random() * 20000);
  const child = spawn("/usr/bin/node", [root + "rust/original/index.js"], { env: hermeticEnv({ GT_HTTP_PORT: String(port), GT_HTTP_HOST: "127.0.0.1", ...cfg.env }), stdio: ["ignore", "ignore", "pipe"] });
  let stderr = ""; child.stderr.on("data", (c) => { stderr += c; });
  for (let i = 0; i < 100; i++) { const ok = await new Promise((r) => { const s = net.connect(port, "127.0.0.1"); s.on("connect", () => { s.destroy(); r(true); }); s.on("error", () => r(false)); }); if (ok) break; await new Promise((r) => setTimeout(r, 100)); }
  const sids = {};
  for (const [name, req, capture] of cfg.requests) {
    const filled = JSON.parse(JSON.stringify(req, (k, v) => v), (k, v) => (typeof v === "string" ? v.replace(/\{(sid2?)\}/g, (_, s) => sids[s] ?? "unset") : v));
    const { head, body } = raw({ ...filled, body: req.body }, undefined);
    const listen = name.includes("listen") ? 700 : 3000;
    const { data, timedOut } = await exchange(port, head, body, listen);
    const res = parse(data);
    const sid = res.headers.find(([k]) => k === "mcp-session-id")?.[1];
    if (capture && sid) sids[capture] = sid;
    const headers = res.headers.filter(([k]) => !DROP.has(k)).map(([k, v]) => [k, k === "mcp-session-id" ? "<sid>" : v]);
    out.push({ cfg: cfg.name, name, request: { method: filled.method, path: filled.path, headers: req.headers, body: req.body }, capture, response: { status: res.status, headers, body: res.body, partial: timedOut } });
  }
  child.kill("SIGKILL");
}
dump(testDataDir, "http-battery", out);
