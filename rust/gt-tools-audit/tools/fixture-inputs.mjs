// The inputs of the oracle test: every audit and scan app case translated to tool arguments, then the cases the
// original's handler tests cover and the real projects. {RUST} stands for the absolute path of rust/.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { SITE_GROUPS } from "./fixture-projects.mjs";

const RUST = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const P = (name) => "{RUST}/gt-tools-audit/tests/fixtures/projects/" + name;
const CATEGORIES = ["layout", "performance", "accessibility", "security", "react", "nextjs", "typescript", "node", "python", "vue", "svelte", "angular", "testing", "mobile", "api", "css", "seo", "i18n"];

/** The argv of an app case: the command and its one positional. */
function appCases() {
  const out = [];
  for (const file of readdirSync(join(RUST, "app-cases")).filter((f) => f.endsWith(".toml")).sort()) {
    const text = readFileSync(join(RUST, "app-cases", file), "utf8");
    // TOML strings: "basic" ones parse as JSON, 'literal' ones are taken as written
    const line = text.match(/^args = (.*)$/m)?.[1] ?? "[]";
    const argv = [...line.matchAll(/"((?:[^"\\]|\\.)*)"|'([^']*)'/g)].map((m) => (m[2] !== undefined ? m[2] : JSON.parse('"' + m[1] + '"')));
    const tool = { audit: "gt_audit", scan: "gt_auto_scan", "auto-scan": "gt_auto_scan" }[argv[0]];
    if (!tool) continue;
    // cwd-relative names resolve against a fixture directory standing in for the app case's working directory
    const repoPath = argv[1].startsWith("rust/");
    out.push({
      name: "app-" + file.replace(/\.toml$/, ""),
      tool,
      args: { projectPath: repoPath ? "{RUST}/" + argv[1].slice(5) : argv[1] },
      cwd: repoPath ? undefined : P("app-cwd"),
    });
  }
  return out;
}

export function buildInputs(tree) {
  const inputs = appCases();
  const audit = (name, args, cwd) => inputs.push({ name: "audit-" + name, tool: "gt_audit", args, cwd });
  const scan = (name, args, cwd) => inputs.push({ name: "scan-" + name, tool: "gt_auto_scan", args, cwd });
  const TS_APP = "{RUST}/fixtures/projects/ts-app";
  const PY_APP = "{RUST}/fixtures/projects/py-app";

  for (const group of SITE_GROUPS) {
    audit(group + "-all", { projectPath: P(group), maxFiles: 200, tokens: 1000 });
    for (const c of CATEGORIES) audit(group + "-" + c, { projectPath: P(group), categories: [c], maxFiles: 200, tokens: 1000 });
    audit(group + "-pair", { projectPath: P(group), categories: ["security", "react"], maxFiles: 200, tokens: 1000 });
  }
  audit("sites-a-small", { projectPath: P("sites-a"), maxFiles: 5, tokens: 8000 });
  for (const real of ["real-cli", "real-utils", "real-tools", "real-scripts"]) {
    audit(real, { projectPath: P(real), tokens: 1000 });
    audit(real + "-200", { projectPath: P(real), maxFiles: 200, categories: ["all"], tokens: 2000 });
  }
  for (const maxFiles of [1, 2, 7, 30, 200]) audit("many-" + maxFiles, { projectPath: P("many"), maxFiles, tokens: 1000 });
  for (const name of ["order", "skipdirs", "deep", "overflow", "clean", "empty", "comments", "linked", "encoding", "styles", "nb", "app-cwd"]) {
    audit(name, { projectPath: P(name), tokens: 1000 });
    audit(name + "-200", { projectPath: P(name), maxFiles: 200, categories: ["all"], tokens: 1000 });
  }
  audit("order-ts-only", { projectPath: P("order"), categories: ["typescript"], tokens: 1000 });
  audit("nb-python", { projectPath: P("nb"), categories: ["python"], tokens: 1000 });
  audit("nb-nothing", { projectPath: P("nb"), categories: ["seo"], tokens: 1000 });
  audit("order-none", { projectPath: P("order"), categories: [], tokens: 1000 });
  for (const tokens of [1000, 2000, 4000, 8000]) audit("ts-app-" + tokens, { projectPath: TS_APP, tokens });
  audit("py-app-4000", { projectPath: PY_APP });
  audit("ts-app-defaults", { projectPath: TS_APP });
  audit("real-cli-defaults", { projectPath: P("real-cli") });
  audit("page-category-react", { projectPath: TS_APP, categories: ["react", "nextjs"], tokens: 1500 });
  for (const [name, projectPath, cwd] of [
    ["etc", "/etc"], ["proc", "/proc/self"], ["root", "/root/x"], ["var-log", "/var/log/x"], ["hidden", "/tmp/gt-no-such-dir/.hidden/x"],
    ["evil-link", P("evil-link")], ["evil-inside", P("linked/evil")], ["missing", "/tmp/gt-no-such-dir-zz"], ["file", P("clean/index.ts")],
    ["dotdot", P("order") + "/../clean"], ["trailing-slash", P("clean") + "/"], ["allowed-dot", "/tmp/gt-no-such-dir/.github"],
    ["omitted", undefined, P("clean")], ["empty-string", "", P("order")], ["dot", ".", P("comments")], ["relative", "styles", P("order") + "/.."],
  ]) {
    const args = projectPath === undefined ? { tokens: 1000 } : { projectPath, tokens: 1000 };
    audit("path-" + name, args, cwd);
    scan("path-" + name, projectPath === undefined ? {} : { projectPath }, cwd);
  }

  const projects = [...new Set([...tree.keys()].map((p) => p.split("/")[0]).filter((n) => n.startsWith("scan-")))];
  for (const name of projects) scan(name, { projectPath: P(name) });
  for (const name of ["scan-js-many", "scan-js-cached", "scan-lock-npm", "scan-py", "scan-multi"]) {
    scan(name + "-security", { projectPath: P(name), topic: "security" });
    scan(name + "-topic-long", { projectPath: P(name), topic: "caching strategies for data fetching and revalidation " + "x".repeat(240) });
  }
  scan("js-cached-empty-topic", { projectPath: P("scan-js-cached"), topic: "" });
  scan("js-cached-1000", { projectPath: P("scan-js-cached"), tokensPerLib: 1000 });
  scan("js-cached-4000", { projectPath: P("scan-js-cached"), tokensPerLib: 4000, topic: "routing" });
  scan("js-cached-min", { projectPath: P("scan-js-cached"), tokensPerLib: 500 });
  scan("lock-npm-4000", { projectPath: P("scan-lock-npm"), tokensPerLib: 4000, topic: "refinements" });
  scan("ts-app", { projectPath: TS_APP });
  scan("py-app", { projectPath: PY_APP });
  scan("ts-app-topic", { projectPath: TS_APP, topic: "server actions", tokensPerLib: 2000 });
  scan("py-app-topic", { projectPath: PY_APP, topic: "async", tokensPerLib: 1000 });
  for (const name of ["order", "empty", "clean", "real-cli", "app-cwd", "nb"]) scan("noscan-" + name, { projectPath: P(name) });
  return inputs;
}
