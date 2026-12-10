// Coverage image panels: libraries per ecosystem, audit rules per category and severity, chip rows.
import { C, SEV } from "./theme.mjs";
import { text, rect, hbar, textWidth, esc } from "./svg.mjs";
import { panel } from "./parts.mjs";
import { SEVERITIES } from "./data-surface.mjs";

const PAD = 24;

/** Libraries per language ecosystem: one bar per ecosystem, value at the tip. */
export function ecosystemPanel(x, y, w, h, stats, pitch) {
  const out = panel(x, y, w, h, { title: "Libraries by language ecosystem", tag: `${stats.libraries} entries` });
  const rows = stats.ecosystems;
  const labelW = Math.ceil(Math.max(...rows.map((r) => textWidth(r.label, 16)))) + 16;
  const x0 = x + PAD + labelW;
  const room = 44;
  const scale = (x + w - PAD - room - x0) / Math.max(...rows.map((r) => r.count));
  const top = y + 74;
  rows.forEach((r, i) => {
    const cy = top + pitch * i + pitch / 2;
    const agnostic = r.label === "Language-agnostic";
    const len = Math.max(2, Math.round(r.count * scale));
    out.push(`<g><title>${esc(r.label)}: ${r.count}</title>`);
    out.push(text(x + PAD, cy + 5.5, r.label, { size: 16, fill: agnostic ? C.text2 : C.text }));
    out.push(hbar(x0, cy - 6, len, 12, agnostic ? C.barMuted : C.bar, 3));
    out.push(text(x0 + len + 10, cy + 5.5, String(r.count), { size: 15, weight: 600, cls: "t" }));
    out.push("</g>");
  });
  const note = [
    `${stats.registryFacts.llmsTxt} entries publish an llms.txt, ${stats.registryFacts.bestPractices} list curated best-practice pages.`,
    "An entry for several languages counts in each.",
  ];
  note.forEach((l, i) => out.push(text(x + PAD, y + h - 34 + i * 20, l, { size: 14, fill: C.muted })));
  return out;
}

/** Audit rules per category, stacked by severity. */
export function auditPanel(x, y, w, h, stats, pitch) {
  const { audit } = stats;
  const out = panel(x, y, w, h, { title: "Audit rules by category", tag: `${audit.total} rules` });
  const rows = audit.categories;
  const labelW = Math.ceil(Math.max(...rows.map((r) => textWidth(r.name, 16)))) + 18;
  const x0 = x + PAD + labelW;
  const room = 36;
  const unit = (x + w - PAD - room - x0) / Math.max(...rows.map((r) => r.total));
  const top = y + 74;
  rows.forEach((r, i) => {
    const cy = top + pitch * i + pitch / 2;
    out.push(`<g><title>${esc(r.name)}: ${r.total} rules (${SEVERITIES.map((s) => `${r.severity[s]} ${s}`).join(", ")})</title>`);
    out.push(text(x + PAD, cy + 5.5, r.name, { size: 16 }));
    let sx = x0;
    for (const s of SEVERITIES) {
      const n = r.severity[s];
      if (!n) continue;
      const sw = n * unit;
      out.push(rect(sx, cy - 6, Math.max(2, sw - 2), 12, { r: 2.5, fill: SEV[s], stroke: null }));
      sx += sw;
    }
    out.push(text(sx + 8, cy + 5.5, String(r.total), { size: 15, weight: 600, cls: "t" }));
    out.push("</g>");
  });
  // Legend, counts per severity across all rules.
  let lx = x + PAD;
  const ly = y + h - 28;
  for (const s of SEVERITIES) {
    const label = `${s} ${audit.severity[s]}`;
    out.push(rect(lx, ly - 11, 14, 14, { r: 3, fill: SEV[s], stroke: null }));
    out.push(text(lx + 22, ly + 1, label, { size: 15, fill: C.text2, cls: "t" }));
    lx += 22 + textWidth(label, 15) + 26;
  }
  return out;
}

/** Wraps chips into rows inside maxW; returns the elements and the height used. */
export function chips(x, y, maxW, labels, { size = 14, pitch = 36 } = {}) {
  const out = [];
  let cx = 0;
  let row = 0;
  for (const label of labels) {
    const cw = Math.ceil(textWidth(label, size, { mono: true })) + 22;
    if (cx > 0 && cx + cw > maxW) {
      cx = 0;
      row++;
    }
    out.push(rect(x + cx, y + row * pitch, cw, 28, { r: 8, fill: C.card, stroke: C.line2 }));
    out.push(text(x + cx + 11, y + row * pitch + 19, label, { size, mono: true, fill: C.text2 }));
    cx += cw + 8;
  }
  return { out, height: (row + 1) * pitch - (pitch - 28) };
}

/** Labelled chip rows ("what else is covered"). */
export function surfacePanel(x, y, w, rows) {
  const labelW = 236;
  const body = [];
  let cy = y + 58 + 22;
  for (const { label, note, items } of rows) {
    const c = chips(x + PAD + labelW, cy, w - PAD * 2 - labelW, items);
    body.push(text(x + PAD, cy + 18, label, { size: 16, weight: 600 }));
    body.push(text(x + PAD, cy + 38, note, { size: 14, fill: C.muted }));
    body.push(...c.out);
    cy += Math.max(c.height, 44) + 18;
  }
  const h = cy - y;
  return { parts: [...panel(x, y, w, h, { title: "Inputs and surfaces" }), ...body], height: h };
}
