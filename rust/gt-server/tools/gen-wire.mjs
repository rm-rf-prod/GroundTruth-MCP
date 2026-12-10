// Wire transcripts of the original over stdio: chunks in, stdout lines and stderr out.
//   node rust/gt-server/tools/gen-wire.mjs [--check]     (from the repo root; no tsx needed)
// The original runs with GT_LOG_LEVEL=info so transport errors show up; nothing here reaches the network.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { check, root, testDataDir, dump, hermeticEnv } from "./gen-lib.mjs";

const INIT = '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}\n{"jsonrpc":"2.0","method":"notifications/initialized"}\n';
const line = (o) => (typeof o === "string" ? o : JSON.stringify(o)) + "\n";
const rq = (id, method, params) => ({ jsonrpc: "2.0", id, method, ...(params === undefined ? {} : { params }) });
const META = { "io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}, "io.modelcontextprotocol/clientInfo": { name: "t", version: "1" } };
const modern = (id, method, params = {}) => rq(id, method, { ...params, _meta: { ...META, ...(params._meta ?? {}) } });

const scenarios = [];
const add = (name, chunks) => scenarios.push({ name, chunks });
const after = (name, ...lines) => add(name, [INIT, ...lines.map(line)]);

// Shapes of lines that are not requests.
const odd = ['{"zebra":1}', "[]", '[{"jsonrpc":"2.0","id":9,"method":"ping"}]', '"str"', "5", "null", "true", '{"jsonrpc":"2.0"}',
  '{"jsonrpc":"1.0","id":1,"method":"ping"}', '{"id":1,"method":"ping"}', '{"jsonrpc":"2.0","id":"abc","method":"ping"}', '{"jsonrpc":"2.0","id":1.5,"method":"ping"}',
  '{"jsonrpc":"2.0","id":null,"method":"ping"}', '{"jsonrpc":"2.0","id":true,"method":"ping"}', '{"jsonrpc":"2.0","id":{},"method":"ping"}', '{"jsonrpc":"2.0","id":5,"method":5}',
  '{"jsonrpc":"2.0","id":5,"method":""}', '{"jsonrpc":"2.0","id":5,"method":"ping","params":[]}', '{"jsonrpc":"2.0","id":5,"method":"ping","params":null}', '{"jsonrpc":"2.0","id":5,"method":"ping","params":"s"}',
  '{"jsonrpc":"2.0","id":99,"result":{}}', '{"jsonrpc":"2.0","id":99,"error":{"code":1,"message":"x"}}', '{"jsonrpc":"2.0","id":0,"method":"ping"}', '{"jsonrpc":"2.0","id":-3,"method":"ping"}',
  '{"jsonrpc":"2.0","id":1e3,"method":"ping"}', '{"jsonrpc":"2.0","id":"","method":"ping"}', '{"jsonrpc":"2.0","method":"ping"}', '{"jsonrpc":"2.0","id":1,"method":"ping","extra":1}', "{}", "   ", "\r", '{"jsonrpc":"2.0","id":7,"method":"ping"}\r'];
odd.forEach((l, i) => add("odd-" + i, [INIT, l.endsWith("\r") && l.length > 1 ? l + "\n" : l + "\n"]));
add("odd-no-newline", [INIT, '{"jsonrpc":"2.0","id":7,"method":"ping"}']);
add("odd-split-line", [INIT, '{"jsonrpc":"2.0","id":7,', '"method":"ping"}\n']);
add("odd-two-lines", [INIT, '{"jsonrpc":"2.0","id":7,"method":"ping"}\n{"jsonrpc":"2.0","id":8,"method":"tools/list"}\n']);
add("odd-crlf", [INIT, '{"jsonrpc":"2.0","id":7,"method":"ping"}\r\n']);
add("odd-bom", [INIT, '\ufeff{"jsonrpc":"2.0","id":7,"method":"ping"}\n']);

// Request parameter shapes per method.
const P = {
  "tools/call": [undefined, {}, { name: 5 }, { name: "gt_dispatch" }, { name: "zzz" }, { name: "zzz", arguments: 5 }, { name: "gt_resolve_library", arguments: 5 }, { name: "gt_resolve_library", arguments: [] }, { name: "gt_resolve_library", arguments: null }, { name: "gt_resolve_library", arguments: "s" }, { name: "gt_resolve_library", arguments: {} }, { name: "gt_resolve_library", arguments: { libraryName: 5, query: [] } }, { name: "gt_resolve_library" }, { name: "toString" }, { name: "__proto__" }, { name: "constructor", arguments: {} }, { name: "hasOwnProperty" }, { name: "gt_resolve_library", arguments: {}, _meta: { progressToken: 1 } }, { name: "gt_resolve_library", arguments: {}, task: {} }, { name: "gt_search", arguments: { query: "" } }, { name: "gt_compare", arguments: { libraries: ["a"] } }, "s", [], 5, null],
  "tools/list": [undefined, {}, { cursor: "x" }, { cursor: 5 }, null, [], "s", { _meta: { progressToken: "p" } }],
  "prompts/list": [undefined, {}, { cursor: 5 }],
  "prompts/get": [undefined, {}, { name: 5 }, { name: "audit-my-project", arguments: { a: "1" } }, { name: "upgrade-check", arguments: { library: "react" } }, { name: "migration-guide", arguments: { library: "next", fromVersion: "15" } }, { name: "compare-libraries", arguments: { libraries: "a, b" } }, { name: "find-examples", arguments: { library: "x", pattern: "y" } }, { name: "security-check", arguments: { topic: "csrf" } }, { name: "upgrade-check", arguments: [] }, { name: "upgrade-check", arguments: { library: 5 } }, { name: "upgrade-check", arguments: { library: null } }],
  "resources/list": [undefined, {}], "resources/templates/list": [undefined, {}],
  "resources/read": [undefined, {}, { uri: 5 }, { uri: "gt://registry" }, { uri: "gt://docs/zzzq" }, { uri: "gt://docs/" }, { uri: "gt://docs" }, { uri: "gt://nothing" }, { uri: "not a uri" }, { uri: "" }, { uri: "gt://registry?x=1" }, { uri: "GT://REGISTRY" }, { uri: "gt://docs/a b" }],
  ping: [undefined, {}, { x: 1 }], "server/discover": [undefined, {}], "logging/setLevel": [{ level: "info" }], "completion/complete": [{}], "resources/subscribe": [{ uri: "gt://registry" }], "tasks/get": [{}], "subscriptions/listen": [{}], "notifications/initialized": [undefined],
  initialize: [undefined, {}, { protocolVersion: "2025-11-25" }, { protocolVersion: "1999-01-01", capabilities: {}, clientInfo: { name: "t", version: "1" } }, { protocolVersion: "2026-07-28", capabilities: {}, clientInfo: { name: "t", version: "1" } }, { protocolVersion: 5, capabilities: {}, clientInfo: { name: "t", version: "1" } }, { protocolVersion: "2025-06-18", capabilities: {} }, { protocolVersion: "2025-06-18", clientInfo: { name: "t", version: "1" } }, { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: 5, version: "1" } }],
};
for (const [m, list] of Object.entries(P)) list.forEach((p, i) => after("legacy-" + m + "-" + i, m.startsWith("notifications/") ? { jsonrpc: "2.0", method: m } : rq(7, m, p)));
for (const m of ["notifications/cancelled", "notifications/progress", "notifications/roots/list_changed", "notifications/nope"]) after("legacy-notif-" + m, { jsonrpc: "2.0", method: m, params: { requestId: 7 } }, rq(8, "ping"));
after("legacy-initialized-twice", { jsonrpc: "2.0", method: "notifications/initialized" }, rq(8, "ping"));
after("legacy-cancel-then-list", { jsonrpc: "2.0", method: "notifications/cancelled", params: { requestId: 9, reason: "x" } }, rq(9, "tools/list", {}));
for (const first of [rq(1, "tools/list", {}), rq(1, "ping"), rq(1, "tools/call", { name: "zzz" }), rq(1, "prompts/list"), rq(1, "initialize", { protocolVersion: "2024-11-05", capabilities: {}, clientInfo: { name: "t", version: "1" } }), rq(1, "initialize", { protocolVersion: "2025-03-26", capabilities: {}, clientInfo: { name: "t", version: "1" } }), rq(1, "initialize", { protocolVersion: "1999-01-01", capabilities: {}, clientInfo: { name: "t", version: "1" } }), rq(1, "initialize", {}), rq(1, "initialize"), { jsonrpc: "2.0", method: "notifications/initialized" }]) add("first-" + scenarios.length, [line(first), line(rq(2, "ping")), line(rq(3, "tools/list", {}))]);

// Modern era (2026-07-28): per-request envelope, no ping, discover.
const M = (name, ...msgs) => add("modern-" + name, msgs.map(line));
M("discover", modern(1, "server/discover"), modern(2, "tools/list"), modern(3, "ping"));
M("discover-only", modern(1, "server/discover"));
M("list-first", modern(1, "tools/list"), modern(2, "prompts/list"), modern(3, "resources/list"), modern(4, "resources/templates/list"));
M("call-bad", modern(1, "tools/call", { name: "gt_resolve_library", arguments: {} }), modern(2, "tools/call", { name: "zzz", arguments: {} }), modern(3, "tools/call", { name: "gt_resolve_library", arguments: { libraryName: 5 } }));
M("prompts-get", modern(1, "prompts/get", { name: "audit-my-project" }), modern(2, "prompts/get", { name: "upgrade-check", arguments: {} }), modern(3, "prompts/get", { name: "zzz" }));
M("resources-read", modern(1, "resources/read", { uri: "gt://docs/zzzq" }), modern(2, "resources/read", { uri: "gt://nothing" }));
M("unknown-method", modern(1, "nope/nope"), modern(2, "logging/setLevel", { level: "info" }), modern(3, "tasks/get", {}));
M("missing-capabilities", rq(1, "tools/list", { _meta: { "io.modelcontextprotocol/protocolVersion": "2026-07-28" } }));
M("missing-version-value", rq(1, "tools/list", { _meta: { "io.modelcontextprotocol/protocolVersion": 5, "io.modelcontextprotocol/clientCapabilities": {} } }));
M("bad-capabilities", rq(1, "tools/list", { _meta: { "io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": 5 } }));
M("unsupported-revision", rq(1, "tools/list", { _meta: { ...META, "io.modelcontextprotocol/protocolVersion": "2099-01-01" } }), modern(2, "tools/list"));
M("unsupported-revision-notification", { jsonrpc: "2.0", method: "notifications/initialized", params: { _meta: { ...META, "io.modelcontextprotocol/protocolVersion": "2099-01-01" } } }, modern(2, "tools/list"));
M("no-envelope-later", modern(1, "tools/list"), rq(2, "tools/list", {}), rq(3, "tools/list"), rq(4, "ping"));
M("later-other-revision", modern(1, "tools/list"), modern(2, "tools/list", { _meta: { "io.modelcontextprotocol/protocolVersion": "2099-01-01" } }));
M("later-bad-envelope", modern(1, "tools/list"), rq(2, "tools/list", { _meta: { "io.modelcontextprotocol/protocolVersion": "2026-07-28" } }));
M("initialize-after", modern(1, "tools/list"), rq(2, "initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "t", version: "1" } }));
M("initialize-with-envelope", modern(1, "initialize", { protocolVersion: "2026-07-28", capabilities: {}, clientInfo: { name: "t", version: "1" } }), modern(2, "tools/list"));
M("legacy-then-claim", rq(1, "initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "t", version: "1" } }), modern(2, "tools/list"));
M("notification-first", { jsonrpc: "2.0", method: "notifications/initialized", params: { _meta: META } }, modern(2, "tools/list"));
M("subscriptions-listen", modern(1, "subscriptions/listen", { notifications: {} }), modern(2, "tools/list"));
M("subscriptions-no-claim", modern(1, "tools/list"), rq(2, "subscriptions/listen", {}));
M("discover-then-legacy", modern(1, "server/discover"), rq(2, "initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "t", version: "1" } }), rq(3, "tools/list", {}));
M("log-level", modern(1, "tools/list", { _meta: { "io.modelcontextprotocol/logLevel": "debug" } }), modern(2, "tools/list", { _meta: { "io.modelcontextprotocol/clientInfo": 5 } }));

// Completion order: one chunk after the opening, then the opening chunk itself.
const kinds = { nope: (i) => rq(i, "nope"), ping: (i) => rq(i, "ping"), tlist: (i) => rq(i, "tools/list", {}), tcallBad: (i) => rq(i, "tools/call", { name: "gt_resolve_library", arguments: {} }), tcallUnk: (i) => rq(i, "tools/call", { name: "zzz", arguments: {} }), plist: (i) => rq(i, "prompts/list", {}), pgetOk: (i) => rq(i, "prompts/get", { name: "audit-my-project" }), pgetArgs: (i) => rq(i, "prompts/get", { name: "upgrade-check", arguments: { library: "react" } }), pgetBad: (i) => rq(i, "prompts/get", { name: "upgrade-check", arguments: {} }), pgetUnk: (i) => rq(i, "prompts/get", { name: "zzz" }), rlist: (i) => rq(i, "resources/list", {}), rtlist: (i) => rq(i, "resources/templates/list", {}), rreadReg: (i) => rq(i, "resources/read", { uri: "gt://registry" }), rreadUnk: (i) => rq(i, "resources/read", { uri: "gt://nothing" }), rreadDocsUnk: (i) => rq(i, "resources/read", { uri: "gt://docs/zzzq" }), init2: (i) => rq(i, "initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "t", version: "1" } }), logset: (i) => rq(i, "logging/setLevel", { level: "info" }), tcallRes: (i) => rq(i, "tools/call", { name: "gt_dispatch", arguments: { query: "use gt" } }) };
let seed = 20261209;
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff;
const shuffle = (a) => { const b = [...a]; for (let i = b.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [b[i], b[j]] = [b[j], b[i]]; } return b; };
const pure = Object.keys(kinds).filter((k) => k !== "tcallRes");
for (let i = 0; i < 40; i++) { const p = shuffle(pure); add("order-after-" + i, [INIT, p.map((k, j) => line(kinds[k](100 + j))).join("")]); }
for (let i = 0; i < 32; i++) { const p = shuffle(pure.filter((k) => k !== "init2")).slice(0, 3 + Math.floor(rnd() * 5)); add("order-first-" + i, [INIT + p.map((k, j) => line(kinds[k](100 + j))).join("")]); }

// Closing: end of input.
add("eof-after-init", [INIT]);
add("eof-empty", []);
add("eof-garbage", ["not json\n"]);
add("long-line", [INIT, "x".repeat(11 * 1024 * 1024)]);

const run = ({ chunks }) => new Promise((resolve) => {
  const child = spawn("/usr/bin/node", [root + "rust/original/index.js"], { cwd: root, env: hermeticEnv({ GT_LOG_LEVEL: "info" }), stdio: ["pipe", "pipe", "pipe"] });
  let out = "", err = "";
  child.stdout.on("data", (d) => (out += d));
  child.stderr.on("data", (d) => (err += d));
  child.stdin.on("error", () => {});
  child.on("close", (code) => { clearTimeout(kill); resolve({ stdout: out.split("\n").filter(Boolean), stderr: err.split("\n").filter(Boolean), code }); });
  const kill = setTimeout(() => child.kill("SIGKILL"), 20000);
  (async () => {
    for (const c of chunks) { child.stdin.write(c); await new Promise((r) => setTimeout(r, 350)); }
    child.stdin.end();
  })();
});
const results = [];
for (let i = 0; i < scenarios.length; i += 8) results.push(...(await Promise.all(scenarios.slice(i, i + 8).map(async (s) => ({ name: s.name, chunks: s.chunks, ...(await run(s)) })))));
// Long lines (the 795-entry registry resource) are stored as a digest; the Rust test shrinks its own output the same way.
const shrink = (l) => (l.length > 20000 ? "@sha256:" + createHash("sha256").update(l).digest("hex") + ":" + Buffer.byteLength(l) : l);
for (const r of results) r.stdout = r.stdout.map(shrink);
for (const r of results) r.chunks = r.chunks.map((c) => (c.length > 100000 ? "@x*" + c.length : c));
dump(testDataDir, "wire", results);
