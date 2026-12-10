// What the fixtures are made of: source trees for loadStats, files for loadBench, number and string oracles.

const registryEntry = (id, langs, extra = "") => "  {\n    id: \"" + id + "\",\n    language: [" + langs.map((l) => JSON.stringify(l)).join(", ") + "],\n" + extra + "  },\n";
const registry = (entries) => "export const REGISTRY = [\n" + entries.map(([id, langs, extra]) => registryEntry(id, langs, extra)).join("") + "];\n";
const llms = "    llmsTxtUrl: \"https://example.com/llms.txt\",\n";
const practices = "    bestPracticesPaths: [\"/docs/best-practices\"],\n";
const rules = (rows) => "export const P = [\n" + rows.map(([c, s]) => "  {\n    category: \"" + c + "\",\n" + (s ? "    severity: \"" + s + "\",\n" : "") + "  },\n").join("") + "];\n";
const topicMap = (rows) => "export const TOPIC_URL_MAP = [\n" + rows.map(([n, urls]) => "  {\n    name: \"" + n + "\",\n    urls: [" + urls.map((u) => JSON.stringify(u)).join(", ") + "],\n  },\n").join("") + "];\n";
const types = (source) => "export interface LibraryMatch {\n  id: string;\n  source: " + source + ";\n}\n";
const pkg = JSON.stringify({ name: "mini", version: "1.2.3" });

const base = {
  "src/sources/registry.ts": registry([
    ["react", ["TypeScript", "javascript"], llms + practices],
    ["numpy", ["python"], practices],
    ["serde", ["rust", "c", "cpp"], llms],
    ["nginx", ["agnostic"]],
    ["odd", ["zig", "Elixir", "c++"]],
    ["empty", []],
    ["tied", ["go"]],
  ]),
  "src/sources/audit-patterns.ts": rules([["security", "critical"], ["security", "low"], ["perf", "high"], ["a11y", "medium"], ["Zeta", "high"], ["alpha", "medium"]]),
  "src/tools/audit-scan.ts": "const SOURCE_EXT = new Set([\".ts\", \".py\", \".js\"]);\n",
  "src/types.ts": types("\"registry\" | \"npm\" | \"pypi\" | \"crates\" | \"go\" | \"github\""),
  "src/sources/topic-urls.ts": "const OTHER = [{\n    name: \"ignored\",\n}];\n" + topicMap([["Alpha", ["https://www.example.com/a", "http://docs.example.org/b"]], ["Beta", ["https://example.com/c"]]]),
  "src/server/prompts.ts": "server.registerPrompt(\n  \"audit-one\",\n  {},\n);\nserver.registerPrompt(\"plan-two\", {});\n",
  "src/server/resources.ts": "server.registerResource(\"registry-list\", {});\n",
  "src/utils/deps/manifest.ts": "export const M = [{ file: \"package.json\" }, {\n  file: \"go.mod\" }];\n",
  "src/server/register-tools.ts":
    "import { registerDocsTool } from \"../tools/docs.js\";\nregisterDocsTool(server);\n  registerAuditTool (server);\nregisterBatchTool(\n  server,\n);\nserver.registerTool(\"gt_inline\", {});\n",
  "src/tools/docs.ts": "server.registerTool(\"gt_docs\", {});\nserver.registerTool(\"gt_docs\", {});\n",
  "src/tools/audit.ts": "server.registerTool(\n  \"gt_audit\",\n  {},\n);\n",
  "src/tools/batch.ts": "x.registerTool(\"gt_batch\", {});\nx.registerTool(\"not_gt\", {});\n",
  "src/tools/audit.test.ts": "registerTool(\"gt_skipped\", {});\n",
  "src/tools/notes.md": "registerTool(\"gt_note\", {});\n",
  "package.json": pkg,
};
const without = (...paths) => Object.fromEntries(Object.entries(base).filter(([p]) => !paths.includes(p)));
const over = (extra) => ({ ...base, ...extra });

export const TREES = [
  { name: "ok", files: base },
  { name: "no-registry", files: without("src/sources/registry.ts") },
  { name: "no-audit", files: without("src/sources/audit-patterns.ts") },
  { name: "no-audit-scan", files: without("src/tools/audit-scan.ts") },
  { name: "no-source-ext", files: over({ "src/tools/audit-scan.ts": "const SOURCE_EXT = [];\n" }) },
  { name: "no-types", files: without("src/types.ts") },
  { name: "no-library-match", files: over({ "src/types.ts": "export interface Other {}\n" }) },
  { name: "no-fallbacks", files: over({ "src/types.ts": types("\"registry\"") }) },
  { name: "raw-fallback", files: over({ "src/types.ts": types("\"registry\" | \"npm\" | \"mystery\"") }) },
  { name: "no-topic-urls", files: without("src/sources/topic-urls.ts") },
  { name: "empty-topic-map", files: over({ "src/sources/topic-urls.ts": "export const TOPIC_URL_MAP = [];\n" }) },
  { name: "no-prompts", files: without("src/server/prompts.ts") },
  { name: "empty-prompts", files: over({ "src/server/prompts.ts": "" }) },
  { name: "no-resources", files: over({ "src/server/resources.ts": "nothing\n" }) },
  { name: "no-manifests", files: over({ "src/utils/deps/manifest.ts": "export const M = [];\n" }) },
  { name: "rule-without-severity", files: over({ "src/sources/audit-patterns.ts": rules([["security", "high"], ["perf", null]]) }) },
  { name: "no-rules", files: over({ "src/sources/audit-patterns.ts": "export const P = [];\n" }) },
  { name: "no-register-tools", files: without("src/server/register-tools.ts") },
  { name: "no-tools-dir", files: without("src/tools/docs.ts", "src/tools/audit.ts", "src/tools/batch.ts", "src/tools/audit.test.ts", "src/tools/notes.md") },
  { name: "no-package", files: without("package.json") },
  { name: "empty-registry", files: over({ "src/sources/registry.ts": "" }) },
  { name: "language-mismatch", files: over({ "src/sources/registry.ts": registry([["a", ["go"]]]) + "  {\n    id: \"b\",\n  },\n" }) },
  { name: "tool-mismatch", files: over({ "src/server/register-tools.ts": "registerOneTool(s);\n" }) },
  { name: "no-version", files: over({ "package.json": "{}" }) },
  { name: "null-package", files: over({ "package.json": "null" }) },
  { name: "numeric-version", files: over({ "package.json": "{\"version\": 7}" }) },
  { name: "ties-only", files: over({ "src/sources/registry.ts": registry([["a", ["go"]], ["b", ["rust"]], ["c", ["go", "rust"]], ["d", ["Swift"]]]) }) },
  { name: "invalid-package", partial: true, files: over({ "package.json": "{" }) },
];

const sample = JSON.stringify({ metrics: [{ label: "a", before: 4, after: 2, unit: "ms" }] });
const metric = (o) => JSON.stringify({ metrics: [{ label: "x", before: 1, after: 2, unit: "ms", ...o }] });
export const BENCHES = [
  { name: "ok", text: sample },
  { name: "ok-higher", text: metric({ better: "higher" }) },
  { name: "missing", text: null },
  { name: "invalid-json", partial: true, text: "{" },
  { name: "empty-file", partial: true, text: "" },
  { name: "null-json", text: "null" },
  { name: "no-metrics", text: "{}" },
  { name: "empty-metrics", text: "{\"metrics\":[]}" },
  { name: "metrics-object", text: "{\"metrics\":{}}" },
  { name: "twelve-metrics", text: JSON.stringify({ metrics: Array.from({ length: 12 }, () => ({ label: "x", before: 1, after: 2, unit: "ms" })) }) },
  { name: "thirteen-metrics", text: JSON.stringify({ metrics: Array.from({ length: 13 }, () => ({ label: "x", before: 1, after: 2, unit: "ms" })) }) },
  { name: "null-metric", text: "{\"metrics\":[null]}" },
  { name: "blank-label", text: metric({ label: "  " }) },
  { name: "numeric-label", text: metric({ label: 5 }) },
  { name: "zero-before", text: metric({ before: 0 }) },
  { name: "string-after", text: metric({ after: "2" }) },
  { name: "infinite-after", text: "{\"metrics\":[{\"label\":\"x\",\"before\":1,\"after\":1e999,\"unit\":\"ms\"}]}" },
  { name: "no-unit", text: metric({ unit: undefined }) },
  { name: "bad-better", text: metric({ better: "up" }) },
  { name: "second-bad", text: JSON.stringify({ metrics: [{ label: "x", before: 1, after: 2, unit: "ms" }, { label: "y", before: -1, after: 2, unit: "ms" }] }) },
];

export const NUMBERS = [0, -0, 0.004, 0.005, 0.015, 0.045, 0.1, 0.25, 0.35, 0.995, 1, 1.005, 1.45, 1.55, 2.5, 9.995, 9.9951, 10, 12.34, 99.95, 99.949, 100, 123.456, 999.5, 1000, 1234.5, 12345.678, 999999.5, 1e6, 1234567.891, 1e15, 1e21, 5e-7, 1e-7, -1, -1.5, -0.004, -1234.567, NaN, Infinity, -Infinity];
export const DIGITS = [0, 1, 2];
export const WORDS = ["a", "A", "b", "B", "Go", "go", "Rust", "rust", "JSON", "json", "C / C++", "C#", "CSS", "Python", "JavaScript / TypeScript", "Language-agnostic", "Other (3)", "", " ", "a b", "a-b", "a_b", "ab", "a1", "a10", "a2", "1", "10", "2", "_", "-", ".", "x.y", "Zig", "Elixir", "e"];
