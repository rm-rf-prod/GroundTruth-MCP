// CLI, 1280 wide: a terminal window showing one docs lookup, excerpted from real output
// (captured with: gt-mcp docs react useEffect). Columns sit at fixed x, so they align in any monospace font.
import { C, W } from "./theme.mjs";
import { svgDoc, text, rect, line, circle } from "./svg.mjs";
import { assertFits } from "./parts.mjs";

const SIZE = 18;
const LH = 28;
const FETCHED = "2026-12-10";

export function cliSvg() {
  const win = { x: 48, y: 44, w: W - 96 };
  const left = win.x + 40;
  const p = [];
  const rows = [];
  const row = (o) => rows.push(o);

  row({ spans: [["$ ", { fill: C.teal, weight: 700 }], ["gt-mcp docs react useEffect", { fill: C.text }]] });
  row({ spans: [["# React Documentation", { fill: C.text, weight: 700 }]], gap: 10, tag: "answer header" });
  row({ spans: [["> Source: deep-fetch \u2014 ", { fill: C.text2 }], ["https://react.dev/reference/react/useEffect.md", { fill: C.tealSoft }]] });
  row({ spans: [["> Topic: useEffect", { fill: C.text2 }]], gap: 16 });
  row({ spans: [["## ", { fill: C.muted }], ["Source: https://react.dev/reference/react/useEffect.md", { fill: C.text, weight: 700 }]], tag: "ranked sections" });
  row({ spans: [["...", { fill: C.muted }]], gap: 4 });
  row({ spans: [["## ", { fill: C.muted }], ["`useEffect(setup, dependencies?)`", { fill: C.text }]], band: true });
  row({ spans: [["Call `useEffect` at the top level of your component to declare an Effect:", { fill: C.text2 }]] });
  row({ spans: [["...", { fill: C.muted }]], gap: 16 });
  row({ spans: [["## ", { fill: C.muted }], ["Evidence", { fill: C.text, weight: 700 }]], tag: "evidence footer" });
  row({ spans: [[`- Fetched live ${FETCHED}`, { fill: C.text2 }]] });
  row({ spans: [["- Source: https://react.dev/reference/react/useEffect.md (deep-fetch)", { fill: C.text2 }]] });
  row({ spans: [["- Topic coverage: 1/1 terms, 50 occurrences, present in headings + code blocks", { fill: C.text2 }]], gap: 14 });
  row({ spans: [["$ ", { fill: C.teal, weight: 700 }]], cursor: true });

  const barH = 52;
  let y = win.y + barH + 44;
  const placed = rows.map((r) => {
    const at = y;
    y += LH + (r.gap ?? 0);
    return { ...r, y: at };
  });
  const winH = y - win.y + 8;

  p.push(rect(win.x, win.y, win.w, winH, { r: 16, fill: "#0a100e", stroke: C.line3, filter: "url(#lift)" }));
  p.push(rect(win.x + 1, win.y + 1, win.w - 2, barH - 1, { r: 15, fill: C.card2, stroke: null }));
  p.push(rect(win.x + 1, win.y + 30, win.w - 2, barH - 30, { r: 0, fill: C.card2, stroke: null }));
  p.push(line(win.x + 1, win.y + barH + 0.5, win.x + win.w - 1, win.y + barH + 0.5, C.line2));
  [C.line3, C.line3, C.line3].forEach((c, i) => p.push(circle(win.x + 28 + i * 22, win.y + barH / 2, 6.5, { fill: c })));
  p.push(text(win.x + win.w / 2, win.y + barH / 2 + 5, "~/my-app", { size: 14, mono: true, fill: C.muted, anchor: "middle" }));

  for (const r of placed) {
    if (r.band) p.push(rect(win.x + 18, r.y - 21, win.w - 36, 32, { r: 8, fill: C.card2, stroke: null }));
    const plain = r.spans.map((s) => s[0]).join("");
    assertFits(plain, SIZE, win.w - 80 - 200, { mono: true });
    if (r.cursor) {
      p.push(text(left, r.y, r.spans, { size: SIZE, mono: true }));
      p.push(rect(left + 2 * SIZE * 0.56, r.y - 16, 10, 21, { r: 1, fill: C.teal, stroke: null, opacity: 0.85 }));
    } else {
      p.push(text(left, r.y, r.spans, { size: SIZE, mono: true }));
    }
    if (r.tag) {
      const tw = Math.ceil(r.tag.length * 13 * 0.56) + 24;
      const tx = win.x + win.w - 36 - tw;
      p.push(rect(tx, r.y - 19, tw, 26, { r: 13, fill: C.tealDeep, stroke: C.teal, opacity: 0.9 }));
      p.push(text(tx + tw / 2, r.y - 1.5, r.tag, { size: 13, mono: true, fill: C.tealSoft, anchor: "middle" }));
    }
  }

  const h = win.y + winH + 44;
  return svgDoc({
    w: W,
    h,
    id: "cli",
    title: "gt-mcp docs react useEffect in a terminal",
    desc:
      "Terminal output, shortened, of gt-mcp docs react useEffect: the Markdown header with its source and topic, " +
      "the start of the useEffect reference, and an Evidence block listing the fetch date, the source URL and topic coverage.",
    body: p.join("\n"),
  });
}
