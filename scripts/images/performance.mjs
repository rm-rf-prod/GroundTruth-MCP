// Performance, 1280 wide: Node.js and native binary timings per command, drawn as small multiples.
// Metrics carry different units, so every row has its own scale (never one shared axis).
import { C, W, M } from "./theme.mjs";
import { svgDoc, text, rect, hbar, line, textWidth, esc } from "./svg.mjs";
import { header, panel, footer } from "./parts.mjs";

const TIME_UNITS = new Set(["ns", "us", "µs", "ms", "s", "sec", "min"]);

const fmt = (v) => new Intl.NumberFormat("en-US", { maximumFractionDigits: v < 10 ? 2 : v < 100 ? 1 : 0 }).format(v);
const withUnit = (v, unit) => (unit ? `${fmt(v)} ${unit}` : fmt(v));

/** "6.8x faster", or the honest word when a metric got worse. */
export function verdict(m) {
  const lowerIsBetter = (m.better ?? "lower") === "lower";
  const ratio = lowerIsBetter ? m.before / m.after : m.after / m.before;
  const improved = ratio >= 1;
  const x = improved ? ratio : 1 / ratio;
  const factor = `${x >= 10 ? Math.round(x) : x.toFixed(1)}x`;
  const timed = TIME_UNITS.has(m.unit.toLowerCase());
  const word = lowerIsBetter
    ? improved ? (timed ? "faster" : "smaller") : timed ? "slower" : "larger"
    : improved ? "higher" : "lower";
  return { factor, word, improved };
}

function wrap(label, max = 24) {
  const lines = [""];
  for (const wd of label.split(/\s+/)) {
    const cur = lines[lines.length - 1];
    if (cur && (cur + " " + wd).length > max) lines.push(wd);
    else lines[lines.length - 1] = cur ? `${cur} ${wd}` : wd;
  }
  return lines.slice(0, 2);
}

export function performanceSvg(metrics) {
  const head = header({
    eyebrow: "Performance",
    title: "Node.js implementation vs native binary",
    subtitle: "One CLI call per row, offline cache, median of repeated runs, one machine. Each row has its own scale.",
  });
  const p = [...head.parts];
  const PAD = 28;
  const pitch = 74;
  const y = head.bottom + 22;
  const h = 58 + 12 + pitch * metrics.length + 12;
  const w = W - 2 * M;
  p.push(...panel(M, y, w, h, { title: "One-shot commands, shorter bar is faster" }));

  // Legend in the panel header.
  let lx = M + w - 24;
  for (const [label, color] of [["Native binary", C.bar], ["Node.js", C.barMuted]]) {
    lx -= textWidth(label, 16);
    p.push(text(lx, y + 37, label, { size: 16, fill: C.text2 }));
    lx -= 24;
    p.push(rect(lx, y + 24, 14, 14, { r: 3, fill: color, stroke: null }));
    lx -= 24;
  }

  const labelW = Math.ceil(Math.max(...metrics.flatMap((m) => wrap(m.label).map((l) => textWidth(l, 18))))) + 32;
  const x0 = M + PAD + labelW;
  const verdictRight = M + w - PAD;
  const valueRoom = 92;
  const barMax = verdictRight - 168 - valueRoom - x0;
  const top = y + 58 + 12;
  const barH = 17;

  metrics.forEach((m, i) => {
    const ry = top + pitch * i;
    const mid = ry + pitch / 2;
    if (i > 0) p.push(line(M + PAD, ry + 0.5, M + w - PAD, ry + 0.5, C.line));
    const lines = wrap(m.label);
    lines.forEach((l, j) => p.push(text(M + PAD, mid + 6 + (j - (lines.length - 1) / 2) * 22, l, { size: 18 })));
    if (m.better === "higher") p.push(text(M + PAD, mid + 6 + ((lines.length + 1) / 2) * 22 - 2, "higher is better", { size: 14, mono: true, fill: C.muted }));

    const max = Math.max(m.before, m.after);
    [[m.before, C.barMuted, C.text2, "Node.js"], [m.after, C.bar, C.text, "native"]].forEach(([v, fill, ink, name], j) => {
      const by = Math.round(mid - barH - 2 + j * (barH + 4));
      const len = Math.max(2, Math.round((v / max) * barMax));
      p.push(`<g><title>${esc(m.label)}, ${name}: ${esc(withUnit(v, m.unit))}</title>`);
      p.push(hbar(x0, by, len, barH, fill, 3));
      p.push(text(x0 + len + 10, by + 13.5, withUnit(v, m.unit), { size: 15, fill: ink, weight: j ? 600 : 400, cls: "t" }));
      p.push("</g>");
    });

    const v = verdict(m);
    p.push(text(verdictRight, mid + 9, [[v.factor, { weight: 700, fill: v.improved ? C.teal : C.text, size: 28 }], [` ${v.word}`, { fill: C.text2, size: 17 }]], { anchor: "end", cls: "t" }));
  });
  p.push(line(x0 + 0.5, top + 10, x0 + 0.5, top + pitch * metrics.length - 10, C.line3));

  const total = y + h + 28 + 56;
  p.push(...footer(total));

  const desc = metrics
    .map((m) => `${m.label}: Node.js ${withUnit(m.before, m.unit)}, native ${withUnit(m.after, m.unit)}, ${verdict(m).factor} ${verdict(m).word}`)
    .join(". ");
  return svgDoc({
    w: W,
    h: total,
    id: "performance",
    title: "GroundTruth performance, Node.js implementation and native binary",
    desc: `Paired horizontal bars per command, Node.js implementation and native binary, each row on its own scale. ${desc}.`,
    body: p.join("\n"),
  });
}
