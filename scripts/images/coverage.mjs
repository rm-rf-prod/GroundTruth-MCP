// Coverage: everything the server covers, counted from src/ at render time.
import { W, M } from "./theme.mjs";
import { svgDoc } from "./svg.mjs";
import { header, kpi, footer } from "./parts.mjs";
import { ecosystemPanel, auditPanel, surfacePanel } from "./coverage-parts.mjs";

const GAP = 16;

export function coverageSvg(stats) {
  const { audit, surface } = stats;
  const head = header({
    eyebrow: "Coverage",
    title: "What GroundTruth covers",
    subtitle: "Libraries, audit rules, search topics and the MCP surface, as counted in the repository.",
  });
  const p = [...head.parts];

  const tiles = [
    [stats.libraries, "Libraries", "registry"],
    [stats.ecosystems.length, "Ecosystems", "by language"],
    [audit.total, "Audit rules", `${audit.categories.length} categories`],
    [surface.topics, "Search topics", `${surface.topicHosts} hosts`],
    [stats.toolCount, "Tools", "MCP and CLI"],
    [surface.prompts.length, "Prompts", "templates"],
    [surface.resources.length, "Resources", "gt:// URIs"],
  ];
  const tw = (W - 2 * M - GAP * (tiles.length - 1)) / tiles.length;
  let y = head.bottom + 14;
  tiles.forEach(([v, label, note], i) => p.push(...kpi(Math.round(M + i * (tw + GAP)), y, Math.round(tw), 108, v, label, note)));
  y += 108 + 20;

  const pw = (W - 2 * M - GAP) / 2;
  const ecoPitch = 22;
  const auditPitch = Math.round((ecoPitch * stats.ecosystems.length) / audit.categories.length);
  const ph = 74 + ecoPitch * stats.ecosystems.length + 62;
  p.push(...ecosystemPanel(M, y, pw, ph, stats, ecoPitch));
  p.push(...auditPanel(M + pw + GAP, y, pw, ph, stats, auditPitch));
  y += ph + GAP;

  const rows = [
    { label: "Dependency manifests", note: "read by gt_auto_scan", items: [...surface.manifests, "*.ipynb"] },
    { label: "Audited file types", note: "scanned by gt_audit", items: audit.extensions },
    { label: "Prompts", note: "MCP workflow templates", items: surface.prompts },
    { label: "Resources", note: "browsable over MCP", items: surface.resources },
    { label: "Name resolution", note: "when the registry has no match", items: surface.fallbacks },
  ];
  const sp = surfacePanel(M, y, W - 2 * M, rows);
  p.push(...sp.parts);
  y += sp.height + 24;

  const h = y + 56;
  p.push(...footer(h));

  const eco = stats.ecosystems.map((e) => `${e.label} ${e.count}`).join(", ");
  const cats = audit.categories.map((c) => `${c.name} ${c.total}`).join(", ");
  return svgDoc({
    w: W,
    h,
    id: "coverage",
    title: `GroundTruth coverage: ${stats.libraries} libraries, ${audit.total} audit rules, ${stats.toolCount} tools`,
    desc:
      `${stats.libraries} registry libraries across ${stats.ecosystems.length} language ecosystems (${eco}); a library for several languages counts in each. ` +
      `${audit.total} audit rules in ${audit.categories.length} categories (${cats}); severity: ${Object.entries(audit.severity).map(([k, v]) => `${v} ${k}`).join(", ")}. ` +
      `${surface.topics} curated search topics from ${surface.topicHosts} hosts, ${stats.toolCount} tools, ${surface.prompts.length} prompts (${surface.prompts.join(", ")}), ${surface.resources.length} resources (${surface.resources.join(", ")}). ` +
      `Dependency manifests: ${surface.manifests.join(", ")} and notebooks. Audited file types: ${audit.extensions.join(", ")}. Name resolution falls back to ${surface.fallbacks.join(", ")}.`,
    body: p.join("\n"),
  });
}
