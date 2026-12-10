// Tables of the original's MCP surface and zod behavior, for gt-server's embedded data and tests.
//   node node_modules/tsx/dist/cli.mjs rust/gt-server/tools/gen-golden.mjs [--check]
// Run from the repo root. data/surface.json is embedded; tests/data/*.json feed the Rust tests.
import { InMemoryTransport, LATEST_PROTOCOL_VERSION, validateHostHeader, validateOriginHeader, localhostAllowedHostnames, localhostAllowedOrigins } from "@modelcontextprotocol/server";
import { check, dataDir, testDataDir, dump, hermeticEnv } from "./gen-lib.mjs";

Object.assign(process.env, hermeticEnv());
const { createServer } = await import("../../../src/server/factory.ts");

// The original server on an in-memory pair, driven with raw JSON-RPC like src/cli/session.ts does.
const server = createServer();
const [client, serverEnd] = InMemoryTransport.createLinkedPair();
const waiting = new Map();
client.onmessage = (msg) => {
  const w = waiting.get(msg.id);
  if (w) { waiting.delete(msg.id); w(msg); }
};
let nextId = 0;
const rpc = (method, params) => new Promise((resolve) => {
  const id = ++nextId;
  waiting.set(id, resolve);
  client.send({ jsonrpc: "2.0", id, method, params });
});
await server.connect(serverEnd);
await client.start();
const init = await rpc("initialize", { protocolVersion: LATEST_PROTOCOL_VERSION, capabilities: {}, clientInfo: { name: "gen", version: "1" } });
await client.send({ jsonrpc: "2.0", method: "notifications/initialized" });
const surface = { initialize: init.result };
for (const m of ["tools/list", "prompts/list", "resources/list", "resources/templates/list"]) surface[m] = (await rpc(m, {})).result;
dump(dataDir, "surface", surface);

// zod validation: the tool's own schema, formatted the way the SDK formats issues.
const fmt = (i) => (i.path?.length ? i.path.map((p) => String(typeof p === "object" ? p.key : p)).join(".") + ": " + i.message : i.message);
const registered = server._registeredTools;
const validate = async (tool, args) => {
  const r = await registered[tool].inputSchema["~standard"].validate(args ?? {});
  return r.issues?.length ? { ok: false, error: r.issues.map(fmt).join(", ") } : { ok: true, value: r.value };
};
const wrong = [null, true, 5, 1.5, -1, 0, "", "x", [], ["a"], {}, { a: 1 }, 9007199254740993, 1e21];
const text = (n, unit = "a") => unit.repeat(n);
const valid = (s) => {
  if (s.enum) return s.enum[0];
  if (s.type === "string") return text(Math.max(1, s.minLength ?? 1));
  if (s.type === "integer" || s.type === "number") return s.minimum ?? 1;
  if (s.type === "boolean") return true;
  if (s.type === "array") return Array.from({ length: Math.max(1, s.minItems ?? 1) }, () => valid(s.items ?? {}));
  return "x";
};
const perturb = (s) => {
  const out = [...wrong];
  if (s.type === "string") {
    if (s.maxLength) out.push(text(s.maxLength), text(s.maxLength + 1), text(Math.floor(s.maxLength / 2) + 1, "\u{1F600}"), text(Math.floor(s.maxLength / 2), "\u{1F600}"));
    out.push(text(5, "\u00e9"), " ", "a b");
  }
  if (s.type === "integer") out.push(s.minimum - 1, s.maximum + 1, s.minimum, s.maximum, (s.minimum + s.maximum) / 2 + 0.5);
  if (s.type === "array") {
    out.push([], [valid(s.items ?? {})], Array.from({ length: (s.maxItems ?? 3) + 1 }, () => valid(s.items ?? {})), [5], [null], ["zz-not-an-option"], [valid(s.items ?? {}), valid(s.items ?? {})]);
    if (s.items?.enum) out.push(s.items.enum.slice(0, 3), [s.items.enum[0].toUpperCase()]);
  }
  if (s.enum) out.push(...s.enum.slice(0, 2), s.enum[0].toUpperCase());
  return out;
};
const battery = [];
for (const t of surface["tools/list"].tools) {
  const props = t.inputSchema.properties, req = t.inputSchema.required ?? [];
  const base = Object.fromEntries(req.map((k) => [k, valid(props[k])]));
  const cases = [{}, base, { ...base, __extra: 1 }, { zzz: 1, ...base }, Object.fromEntries(Object.keys(props).reverse().map((k) => [k, valid(props[k])])), Object.fromEntries(Object.keys(props).map((k) => [k, valid(props[k])]))];
  const keys = Object.keys(props);
  for (const k of keys) for (const v of perturb(props[k])) cases.push({ ...base, [k]: v });
  for (let i = 0; i + 1 < keys.length; i++) cases.push({ ...base, [keys[i]]: null, [keys[i + 1]]: [] });
  for (const k of req) { const { [k]: _gone, ...rest } = base; cases.push(rest, { ...rest, [k]: null }); }
  for (const a of [null, 5, "s", [], true, [1]]) cases.push(a);
  for (const a of cases) {
    const raw = a === undefined ? "null" : JSON.stringify(a);
    battery.push({ tool: t.name, args: raw, ...(await validate(t.name, JSON.parse(raw))) });
  }
}
dump(testDataDir, "validation", battery);

// Prompts: get with every argument shape, through the real server.
const prompts = [];
for (const p of surface["prompts/list"].prompts) {
  const names = (p.arguments ?? []).map((a) => a.name);
  const argSets = [undefined, {}, ...names.map((n) => ({ [n]: "v" })), Object.fromEntries(names.map((n) => [n, "val " + n])), Object.fromEntries(names.map((n) => [n, 5])), { ...Object.fromEntries(names.map((n) => [n, ""])), zz: "1" }, Object.fromEntries(names.map((n) => [n, ["a"]])), null, 5, "s", []];
  for (const a of argSets) {
    const res = await rpc("prompts/get", { name: p.name, ...(a === undefined ? {} : { arguments: a }) });
    prompts.push({ name: p.name, arguments: a === undefined ? "absent" : JSON.stringify(a), response: res.error ? { error: res.error } : { result: res.result } });
  }
}
for (const n of ["nope", "", "toString", "__proto__", "constructor"]) {
  const res = await rpc("prompts/get", { name: n });
  prompts.push({ name: n, arguments: "absent", response: res.error ? { error: res.error } : { result: res.result } });
}
dump(testDataDir, "prompts", prompts);

// Host and Origin guard of the HTTP mode.
const hosts = ["127.0.0.1", "127.0.0.1:8080", "localhost", "LOCALHOST:3000", "[::1]", "[::1]:80", "::1", "evil.example", "evil.example:80", "", "a b", "user@evil.example", "127.0.0.1:99999", "[::1", "/x", "127.0.0.1#x", "0x7f.1", "127.1", "ex\u00e4mple.de", "xn--exmple-cua.de", "EXAMPLE.org.", "a.b:0", "\u2603.net"];
const extras = [[], ["example.org"], ["example.org", "foo.bar"], ["EXAMPLE.org"], ["\u00e4.de"]];
const origins = [undefined, "", "null", "http://localhost", "http://localhost:3000", "https://127.0.0.1", "https://evil.example", "evil.example", "moz-extension://abc", "chrome-extension://x", "file://", "http://[::1]:5", "ftp://example.org", "http://EXAMPLE.org", "http://*", "app://localhost", "http://user@localhost", "http:///x", "   ", "http://localhost.evil.example", "https://\u00e4.de"];
const guard = [];
for (const extra of extras) {
  for (const h of [...hosts, undefined]) guard.push({ kind: "host", value: h ?? null, extra, result: validateHostHeader(h, [...localhostAllowedHostnames(), ...extra]) });
  for (const o of origins) guard.push({ kind: "origin", value: o ?? null, extra, result: validateOriginHeader(o, [...localhostAllowedOrigins(), ...extra]) });
}
dump(testDataDir, "http-guards", guard);
await client.close();
process.exit(process.exitCode ?? 0);
