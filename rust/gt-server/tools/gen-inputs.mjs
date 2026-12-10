// Writes the extra record inputs of the cli-rs and server-rs units: tools/inputs/cli-rs.jsonl and server-rs.jsonl.
// Run from the repo root: node rust/gt-server/tools/gen-inputs.mjs
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const surface = JSON.parse(readFileSync(join(here, "../data/surface.json"), "utf8"));
const keys = new Set();
for (const t of surface["tools/list"].tools) for (const k of Object.keys(t.inputSchema.properties ?? {})) keys.add(k);

const flagKeys = [
  ...keys, "", "a", "A", "ABC", "aB", "Ab", "x1Y2", "URL", "getHTTPResponse", "snake_case", "kebab-case", "a b", "-", "_", "0", "9Z",
  "\u00c4\u00d6", "\u00df", "\u0130", "\u01c5", "a\u{1F600}B", "\u{1F600}A", "\u212a", "\u0391B", "a\nB", "\tT",
];
const commands = JSON.parse(readFileSync(join(here, "data-commands.json"), "utf8"));
const words = [
  ...commands.flatMap((c) => [c.name, c.tool, ...c.aliases]), "tools", "call", "help", "Docs", "DOCS", " docs", "docs ", "gt_", "version",
  "unknown", "typo", "", "-", "--", "-x", "--json", "--help", "-h", "--version", "-v", "\u00e4", "x",
];
const lists = [[], ...words.map((w) => [w]), ["docs", "--json"], ["unknown", "docs"], ["--help", "docs"], ["x", "--version"], ["docs", "react", "hooks"]];
const routeLines = lists.flatMap((args) => [true, false].map((tty) => ({ fn: "route", args: [args, tty] })));

// Only arguments the original returns from: a matched flag ends its process, which `record` cannot keep.
const flagSets = [
  [], ["x"], ["docs", "react"], ["docs", "--json"], ["tools", "call"], ["--Version"], ["-V"], ["--versionx"], ["--health-check"],
  ["--route-table"], [""], ["--"], ["--help=1"], ["help"], ["-vh"], ["--json"], ["--unknown", "docs"], ["-x", "-y"], ["--v"], ["-"],
];

const write = (name, lines) => {
  const dir = join(here, "inputs");
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, name), lines.map((l) => JSON.stringify(l)).join("\n") + "\n");
};
write("cli-rs.jsonl", [...flagKeys.map((k) => ({ fn: "flagName", args: [k] })), ...routeLines]);
write("server-rs.jsonl", [{ fn: "helpText", args: [] }, ...flagSets.map((a) => ({ fn: "handleCliFlags", args: [a] }))]);
