// Hero / social preview, 1280x640: wordmark, claim, install command, live counts,
// and sources converging on one verified answer that rests on a measured baseline.
import { C, W } from "./theme.mjs";
import { svgDoc, text, rect, line, circle, textWidth, glowFilter } from "./svg.mjs";
import { mark, panel } from "./parts.mjs";

const H = 640;
const LEFT = 80;
const SOURCES = [
  ["llms.txt", "docs", "GitHub"],
  ["npm", "PyPI", "MDN", "OWASP"],
];

function sourcesPanel(x, y, w, h) {
  const out = panel(x, y, w, h, { title: "Sources", tag: "at request time" });
  const cx = x + w / 2;
  const ground = y + 338;
  const pills = [];
  const strands = [];
  SOURCES.forEach((row, r) => {
    const py = y + 96 + r * 52;
    row.forEach((label, i) => {
      const px = cx + (i - (row.length - 1) / 2) * 104;
      const pw = Math.round(textWidth(label, 14, { mono: true })) + 28;
      pills.push(rect(px - pw / 2, py, pw, 32, { r: 16, fill: C.card, stroke: C.line3 }));
      pills.push(text(px, py + 21, label, { size: 14, mono: true, fill: C.text2, anchor: "middle" }));
      const y0 = py + 32;
      const span = ground - 10 - y0;
      strands.push(`<path d="M${px},${y0} C${px},${y0 + span * 0.55} ${cx},${ground - 10 - span * 0.5} ${cx},${ground - 10}" fill="none" stroke="url(#strand)" stroke-width="1.5"/>`);
    });
  });
  out.push(...strands, ...pills);

  out.push(line(x + 28, ground + 0.5, x + w - 28, ground + 0.5, C.line3));
  for (let tx = x + 28, i = 0; tx <= x + w - 28; tx += 14, i++) {
    out.push(line(tx + 0.5, ground + 1, tx + 0.5, ground + (i % 5 === 0 ? 10 : 5), i % 5 === 0 ? C.line3 : C.line2));
  }
  out.push(circle(cx, ground, 26, { fill: C.teal, "fill-opacity": 0.08 }));
  out.push(circle(cx, ground, 15, { fill: "none", stroke: C.teal, "stroke-opacity": 0.4 }));
  out.push(circle(cx, ground, 6.5, { fill: C.teal, filter: "url(#glow)" }));
  out.push(text(cx, ground + 46, "verified answer", { size: 16, weight: 600, mono: true, fill: C.teal, anchor: "middle" }));

  const bx = x + 40;
  const bw = w - 80;
  const by = ground + 70;
  out.push(rect(bx, by, bw, 78, { r: 10, fill: C.bg0, stroke: C.line2 }));
  [["## Evidence", C.text, 700], ["- Fetched live, sources listed", C.text2, 400], ["- Topic coverage: 1/1 terms", C.text2, 400]].forEach(([s, fill, weight], i) =>
    out.push(text(bx + 18, by + 25 + i * 21, s, { size: 14, mono: true, fill, weight })),
  );
  return out;
}

export function heroSvg(stats) {
  const p = [];
  p.push(mark(LEFT, 62, 40));
  p.push(text(LEFT + 56, 88, "MCP SERVER  /  LIVE DOCUMENTATION  /  CODE AUDITS", { size: 14, weight: 600, mono: true, fill: C.teal, ls: 1.6 }));
  p.push(text(LEFT - 4, 206, "GroundTruth", { size: 96, weight: 700, ls: -3 }));
  p.push(text(LEFT, 262, "Live library documentation, best practices", { size: 28, weight: 500 }));
  p.push(text(LEFT, 300, "and code audits for every MCP client.", { size: 28, weight: 500, fill: C.text2 }));

  const cmd = "npx -y @groundtruth-mcp/gt-mcp@latest";
  const cw = Math.round(textWidth(cmd, 18, { mono: true })) + 68;
  p.push(rect(LEFT, 340, cw, 52, { r: 12, fill: C.card2, stroke: C.line3 }));
  p.push(text(LEFT + 22, 373, "$", { size: 18, mono: true, fill: C.teal, weight: 700 }));
  p.push(text(LEFT + 46, 373, cmd, { size: 18, mono: true }));

  const stats4 = [
    [stats.libraries, "libraries"],
    [stats.toolCount, "tools"],
    [stats.auditPatterns, "audit rules"],
    [stats.ecosystems.length, "ecosystems"],
  ];
  let sx = LEFT;
  stats4.forEach(([n, label], i) => {
    const colW = Math.max(textWidth(String(n), 40, { weight: 700 }), textWidth(label, 16)) + 32;
    if (i > 0) p.push(line(sx - 16.5, 440, sx - 16.5, 506, C.line2));
    p.push(text(sx, 480, String(n), { size: 40, weight: 700, cls: "t" }));
    p.push(text(sx, 506, label, { size: 16, fill: C.text2 }));
    sx += colW;
  });
  p.push(text(LEFT, 572, "Native Rust binary  /  Node.js fallback  /  Linux, macOS, Windows", { size: 15, mono: true, fill: C.muted }));

  p.push(...sourcesPanel(712, 48, W - 712 - 48, H - 96));

  const defs = `${glowFilter("glow", 7, 0.9)}
<linearGradient id="strand" gradientUnits="userSpaceOnUse" x1="0" y1="140" x2="0" y2="378"><stop offset="0" stop-color="${C.line3}"/><stop offset="0.6" stop-color="${C.teal}" stop-opacity="0.35"/><stop offset="1" stop-color="${C.teal}" stop-opacity="0.9"/></linearGradient>`;
  return svgDoc({
    w: W,
    h: H,
    id: "hero",
    title: "GroundTruth: MCP server for live library documentation, best practices and code audits",
    desc: `GroundTruth MCP server (@groundtruth-mcp/gt-mcp), installed with npx. ${stats.libraries} libraries, ${stats.toolCount} MCP tools, ${stats.auditPatterns} audit rules, ${stats.ecosystems.length} ecosystems. Sources such as llms.txt, official docs, GitHub, npm, PyPI, MDN and OWASP converge on one verified answer with an evidence footer.`,
    defs,
    body: p.join("\n"),
  });
}
