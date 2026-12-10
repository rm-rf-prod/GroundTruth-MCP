// What the server exposes besides the registry: audit rules, prompts, resources, manifests, topic map.
// Everything is parsed from src/ at render time; a parse that finds nothing throws instead of drawing zeros.
import { read } from "../lib/fs-scan.mjs";

export const SEVERITIES = ["critical", "high", "medium", "low"];

const names = (src, re, what) => {
  const found = [...src.matchAll(re)].map((m) => m[1]);
  if (found.length === 0) throw new Error(`${what}: nothing found in source`);
  return found;
};

/** Audit rules by category and severity, plus the file extensions gt_audit reads. */
export function loadAudit() {
  const src = read("src/sources/audit-patterns.ts");
  const rows = [...src.matchAll(/^\s+category:\s+"([^"]+)",\s*\n\s+severity:\s+"(critical|high|medium|low)"/gm)];
  const total = (src.match(/^\s+category:\s+"/gm) ?? []).length;
  if (total === 0 || rows.length !== total) throw new Error(`audit parse mismatch: ${total} rules, ${rows.length} with a severity`);
  const byCat = new Map();
  for (const [, cat, sev] of rows) {
    const c = byCat.get(cat) ?? { name: cat, total: 0, severity: Object.fromEntries(SEVERITIES.map((s) => [s, 0])) };
    c.total++;
    c.severity[sev]++;
    byCat.set(cat, c);
  }
  const categories = [...byCat.values()].sort((a, b) => b.total - a.total || a.name.localeCompare(b.name));
  const severity = Object.fromEntries(SEVERITIES.map((s) => [s, rows.filter((r) => r[2] === s).length]));
  const ext = read("src/tools/audit-scan.ts").match(/SOURCE_EXT\s*=\s*new Set\(\[([^\]]+)\]/);
  if (!ext) throw new Error("audit-scan.ts: SOURCE_EXT not found");
  const extensions = [...ext[1].matchAll(/"(\.\w+)"/g)].map((m) => m[1]);
  return { total, categories, severity, extensions };
}

const FALLBACK_LABEL = { npm: "npm", pypi: "PyPI", crates: "crates.io", go: "Go modules", github: "GitHub" };

export function loadSurface() {
  const types = read("src/types.ts").match(/interface LibraryMatch[\s\S]*?source:\s*([^;]+);/);
  if (!types) throw new Error("types.ts: LibraryMatch.source not found");
  const fallbacks = [...types[1].matchAll(/"(\w+)"/g)]
    .map((m) => m[1])
    .filter((s) => s !== "registry")
    .map((s) => FALLBACK_LABEL[s] ?? s);

  const topicSrc = read("src/sources/topic-urls.ts");
  const topicBody = topicSrc.slice(topicSrc.indexOf("export const TOPIC_URL_MAP"));
  const topics = names(topicBody, /^\s{4}name:\s+"([^"]+)"/gm, "topic map").length;
  const hosts = new Set([...topicBody.matchAll(/"https?:\/\/(?:www\.)?([^/"]+)/g)].map((m) => m[1]));

  return {
    prompts: names(read("src/server/prompts.ts"), /registerPrompt\(\s*"([^"]+)"/g, "prompts"),
    resources: names(read("src/server/resources.ts"), /registerResource\(\s*"([^"]+)"/g, "resources"),
    manifests: names(read("src/utils/deps/manifest.ts"), /\{\s*file:\s*"([^"]+)"/g, "manifests"),
    fallbacks,
    topics,
    topicHosts: hosts.size,
  };
}
