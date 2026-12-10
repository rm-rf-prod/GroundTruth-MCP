// Reusable pieces: brand mark, panel, page header, footer, stat tile.
import { C, W, M } from "./theme.mjs";
import { text, rect, line, circle, textWidth } from "./svg.mjs";

/** The mark: sources converge on one point that rests on a measured baseline. */
export function mark(x, y, s = 44) {
  const px = (f) => +(x + f * s).toFixed(2);
  const py = (f) => +(y + f * s).toFixed(2);
  const sw = +(s * 0.05).toFixed(2);
  const out = [rect(x, y, s, s, { r: s * 0.26, fill: "url(#markfill)", stroke: C.line3 })];
  for (const f of [0.22, 0.5, 0.78]) {
    out.push(`<path d="M${px(f)},${py(0.2)} L${px(0.5)},${py(0.58)}" stroke="${C.teal}" stroke-opacity="0.6" stroke-width="${sw}" stroke-linecap="round" fill="none"/>`);
  }
  out.push(line(px(0.2), py(0.76), px(0.8), py(0.76), C.text2, sw, { "stroke-linecap": "round" }));
  out.push(circle(px(0.5), py(0.58), +(s * 0.09).toFixed(2), { fill: C.teal }));
  return out.join("\n");
}

/** Lighter card: gradient fill, hairline border, soft lift. Title row and tag are optional. */
export function panel(x, y, w, h, { title, tag, lift = true } = {}) {
  const out = [rect(x, y, w, h, { r: 16, fill: "url(#panelfill)", stroke: C.line2, filter: lift ? "url(#lift)" : undefined })];
  out.push(line(x + 16, y + 1.5, x + w - 16, y + 1.5, "#ffffff", 1, { "stroke-opacity": 0.07 }));
  if (title) {
    out.push(text(x + 24, y + 38, title, { size: 20, weight: 600 }));
    out.push(line(x + 1, y + 58.5, x + w - 1, y + 58.5, C.line));
  }
  if (tag) out.push(text(x + w - 24, y + 37, tag, { size: 14, mono: true, fill: C.muted, anchor: "end" }));
  return out;
}

/** Stat tile: big value, one label line, optional note. */
export function kpi(x, y, w, h, value, label, note) {
  const out = panel(x, y, w, h, {});
  out.push(text(x + 22, y + 52, String(value), { size: 42, weight: 700, cls: "t" }));
  out.push(text(x + 22, y + 82, label, { size: 17, fill: C.text2 }));
  if (note) out.push(text(x + 22, y + 104, note, { size: 14, mono: true, fill: C.muted }));
  return out;
}

/** Page header: eyebrow, title, one-line subtitle. Returns the lines and the y where content may start. */
export function header({ eyebrow, title, subtitle }) {
  const out = [
    text(M, 82, eyebrow.toUpperCase(), { size: 14, weight: 600, mono: true, fill: C.teal, ls: 2.2 }),
    text(M, 130, title, { size: 40, weight: 700, ls: -0.8 }),
  ];
  if (subtitle) out.push(text(M, 166, subtitle, { size: 20, fill: C.text2 }));
  out.push(...lockup(W - M, 64, "end"));
  return { parts: out, bottom: subtitle ? 190 : 150 };
}

/** Throws when a line would leave its box: layouts are sized from measured widths, never guessed. */
export function assertFits(str, size, maxW, opts = {}) {
  const w = textWidth(str, size, opts);
  if (w > maxW) throw new Error(`text too wide (${Math.round(w)} > ${Math.round(maxW)}): ${str}`);
  return str;
}

/** Small brand lockup, right-aligned at x when anchor is "end". */
export function lockup(x, y, anchor = "start") {
  const s = 30;
  const label = "GroundTruth";
  const tw = Math.ceil(textWidth(label, 18, { weight: 700 }));
  const x0 = anchor === "end" ? x - s - 10 - tw : x;
  return [mark(x0, y - 4, s), text(x0 + s + 10, y + 18, label, { size: 18, weight: 700, ls: -0.2 })];
}

/** Bottom rail: divider plus package name and repository. */
export function footer(h) {
  return [
    line(M, h - 56.5, W - M, h - 56.5, C.line),
    text(M, h - 26, "@groundtruth-mcp/gt-mcp", { size: 14, mono: true, fill: C.muted }),
    text(W - M, h - 26, "github.com/rm-rf-prod/GroundTruth-MCP", { size: 14, mono: true, fill: C.muted, anchor: "end" }),
  ];
}
