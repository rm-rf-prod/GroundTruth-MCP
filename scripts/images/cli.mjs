// CLI, 1600x700: a terminal window showing one docs lookup, excerpted from the real output.
// Columns are placed by x, not by padding spaces, so they align in any monospace font.
import { C, svgDoc, text, rect } from "./theme.mjs";

export const CLI = { w: 1600, h: 700 };

const SIZE = 22;
const LH = 33;

export function cliSvg() {
  const { w, h } = CLI;
  const win = { x: 72, y: 36, w: w - 144, h: h - 72 };
  const left = win.x + 40;
  const p = [];

  p.push(rect(win.x, win.y, win.w, win.h, { r: 14, fill: "#0d1210", stroke: C.line2 }));
  p.push(`<line x1="${win.x + 1}" y1="${win.y + 48.5}" x2="${win.x + win.w - 1}" y2="${win.y + 48.5}" stroke="${C.line}"/>`);
  [0, 1, 2].forEach((i) => p.push(`<circle cx="${win.x + 26 + i * 22}" cy="${win.y + 24}" r="6" fill="${C.line2}"/>`));
  p.push(text(win.x + win.w / 2, win.y + 30, "~/my-app", { size: 15, mono: true, fill: C.muted, anchor: "middle" }));

  const date = new Date().toISOString().slice(0, 10);
  let y = win.y + 48 + 46;
  const t = (x, str, o = {}) => p.push(text(left + x, y, str, { size: SIZE, mono: true, fill: C.text2, ...o }));
  const next = (extra = 0) => (y += LH + extra);

  t(0, "$", { fill: C.teal });
  t(28, "gt-mcp docs react useEffect", { fill: C.text });
  next();
  t(0, "[info] tool.end tool=gt_get_docs req=ea92f5ea 529ms cache=miss resolved=true", { fill: C.muted });
  next();

  t(0, "# React Documentation", { fill: C.text, weight: 700 });
  next();
  t(0, "> Source: deep-fetch \u2014 https://react.dev/reference/react/useEffect.md");
  next();
  t(0, "> Topic: useEffect");
  next(14);

  t(0, "##", { fill: C.muted });
  t(40, "Source: https://react.dev/reference/react/useEffect.md", { fill: C.text, weight: 700 });
  next();
  t(0, "...", { fill: C.muted });
  next(8);
  p.push(rect(left - 14, y - 27, 560, 42, { r: 8, fill: C.card2, stroke: null }));
  t(0, [["## ", { fill: C.muted }], ["`useEffect(setup, dependencies?)`", { fill: C.text }]]);
  next();
  t(0, "Call `useEffect` at the top level of your component to declare an Effect:");
  next();
  t(0, "...", { fill: C.muted });
  next(12);

  t(0, "##", { fill: C.muted });
  t(40, "Evidence", { fill: C.text, weight: 700 });
  next();
  for (const l of [
    `- Fetched live ${date}`,
    "- Source: https://react.dev/reference/react/useEffect.md (deep-fetch)",
    "- Topic coverage: 1/1 terms, 50 occurrences, present in headings + code blocks",
  ]) {
    t(0, l);
    next();
  }
  next(4);
  t(0, "$", { fill: C.teal });
  p.push(`<rect x="${left + 28}" y="${y - 20}" width="13" height="26" fill="${C.teal}" opacity="0.85"/>`);

  return svgDoc({
    w,
    h,
    id: "cli",
    title: "gt-mcp docs react useEffect in a terminal",
    desc:
      "Terminal output, shortened, of gt-mcp docs react useEffect: a log line with the tool name, duration and cache status, " +
      "the Markdown header with its source and topic, the start of the useEffect reference, " +
      "and an Evidence block listing the fetch date, the source URL and topic coverage.",
    body: p.join("\n"),
  });
}
