// Request flow, 1280 wide. Row 1 runs left to right out to the sources, row 2 runs back
// right to left, and the answer returns to the client it came from.
import { C, W, M } from "./theme.mjs";
import { svgDoc, text, rect, line, circle, glowFilter } from "./svg.mjs";
import { header, panel, footer, assertFits } from "./parts.mjs";

const COLS = [216, 304, 224, 288];
const GAP = 40;
const PAD = 24;
const BODY = 58 + 34;
// Fallback order of src/services/resolve.ts: each step tries its sources in parallel.
const RESOLVE_STEPS = ["npm, PyPI", "crates.io, Go modules", "npm, GitHub search"];

function arrow(x1, y1, x2, y2, color = C.line3, marker = "ah") {
  return `<path d="M${x1},${y1} L${x2},${y2}" stroke="${color}" stroke-width="1.5" fill="none" marker-end="url(#${marker})"/>`;
}

/** Plain text lines inside a card; throws when one would leave the card. */
function lines(card, rows, o = {}) {
  const { size = 17, pitch = 28, mono = false, fill = C.text2, start = BODY } = o;
  return rows.map((r, i) => text(card.x + PAD, card.y + start + i * pitch, assertFits(r, size, card.w - 2 * PAD, { mono }), { size, mono, fill }));
}

export function architectureSvg(stats) {
  const { surface } = stats;
  for (const label of surface.fallbacks) if (!RESOLVE_STEPS.join(" ").includes(label)) throw new Error(`resolve step list lacks ${label}`);
  const head = header({
    eyebrow: "How it works",
    title: "How a request flows",
    subtitle: "Every answer is fetched from the official source at request time, then cleaned, ranked and checked.",
  });
  const p = [...head.parts];
  const y1 = head.bottom + 22;
  const h1 = 318;
  let cx = M;
  const c = COLS.map((w) => {
    const col = { x: cx, w };
    cx += w + GAP;
    return col;
  });
  const row1 = c.map((col) => ({ ...col, y: y1, h: h1 }));
  const [client, tools, resolve, fetch] = row1;

  p.push(...panel(client.x, y1, client.w, h1, { title: "Client", tag: "01" }));
  p.push(...lines(client, ["Any MCP client", "stdio or HTTP", "gt-mcp CLI"]));
  p.push(rect(client.x + PAD, y1 + h1 - 62, client.w - 2 * PAD, 38, { r: 9, fill: C.bg0, stroke: C.line2 }));
  p.push(text(client.x + PAD + 14, y1 + h1 - 38, assertFits("use gt for react", 14, client.w - 2 * PAD - 28, { mono: true }), { size: 14, mono: true, fill: C.text2 }));

  p.push(...panel(tools.x, y1, tools.w, h1, { title: `${stats.toolCount} tools`, tag: "02" }));
  const names = stats.toolNames.map((n) => n.replace(/^gt_/, ""));
  const half = Math.ceil(names.length / 2);
  const colW = Math.ceil(Math.max(...names.map((n) => n.length)) * 14 * 0.56) + 18;
  [names.slice(0, half), names.slice(half)].forEach((col, i) =>
    p.push(...lines({ ...tools, x: tools.x + i * colW, w: tools.w - i * colW }, col, { mono: true, size: 14, pitch: 28 })),
  );

  p.push(...panel(resolve.x, y1, resolve.w, h1, { title: "Resolve", tag: "03" }));
  p.push(text(resolve.x + PAD, y1 + BODY, "Registry", { size: 17, weight: 600 }));
  p.push(text(resolve.x + resolve.w - PAD, y1 + BODY, String(stats.libraries), { size: 16, mono: true, fill: C.teal, anchor: "end" }));
  p.push(...lines(resolve, ["no match, tries in turn", ...RESOLVE_STEPS], { start: BODY + 32, pitch: 28, size: 17 }).map((t, i) => (i === 0 ? t.replace(C.text2, C.muted).replace('font-size="17"', 'font-size="15"') : t)));

  p.push(...panel(fetch.x, y1, fetch.w, h1, { title: "Cache and fetch", tag: "04" }));
  p.push(text(fetch.x + PAD, y1 + BODY, "Cache", { size: 17, weight: 600 }));
  p.push(text(fetch.x + fetch.w - PAD, y1 + BODY, "memory LRU, disk", { size: 15, mono: true, fill: C.muted, anchor: "end" }));
  p.push(line(fetch.x + PAD, y1 + BODY + 16.5, fetch.x + fetch.w - PAD, y1 + BODY + 16.5, C.line2));
  const steps = ["llms.txt", "Markdown negotiation", "HTML to Markdown", "GitHub docs", "Reader fallback"];
  const sy = y1 + BODY + 54;
  const rail = fetch.x + PAD + 11;
  p.push(line(rail + 0.5, sy - 6, rail + 0.5, sy - 6 + (steps.length - 1) * 31, C.line3));
  steps.forEach((s, i) => {
    const ty = sy + i * 31;
    p.push(circle(rail, ty - 6, 11, { fill: C.card2, stroke: C.line3 }));
    p.push(text(rail, ty - 1.5, String(i + 1), { size: 12, mono: true, fill: C.text2, anchor: "middle" }));
    p.push(text(rail + 26, ty, assertFits(s, 17, fetch.w - 2 * PAD - 26), { size: 17, fill: C.text2 }));
  });
  p.push(text(fetch.x + PAD, y1 + h1 - 20, "first good hit wins", { size: 14, mono: true, fill: C.muted }));

  const a1 = y1 + 29;
  for (let i = 0; i < 3; i++) p.push(arrow(row1[i].x + row1[i].w + 6, a1, row1[i + 1].x - 8, a1));

  const y2 = y1 + h1 + 72;
  const h2 = 172;
  const row2 = [
    [fetch, "05", "Sanitize", ["Prompt-injection filter", "SSRF guard", "Boilerplate stripped"]],
    [resolve, "06", "BM25 ranking", ["Scores sections", "for the topic", "Fits a token budget"]],
    [tools, "07", "Evidence gate", ["Topic terms must appear", "in the source text, or", "the answer is a miss"]],
  ];
  p.push(arrow(fetch.x + fetch.w / 2, y1 + h1 + 6, fetch.x + fetch.w / 2, y2 - 8));
  for (const [col, num, title, rows] of row2) {
    p.push(...panel(col.x, y2, col.w, h2, { title, tag: num }));
    p.push(...lines({ ...col, y: y2 }, rows));
  }
  const ans = { x: client.x, y: y2, w: client.w };
  p.push(...panel(ans.x, y2, ans.w, h2, { title: "Answer", tag: "08" }));
  p.push(rect(ans.x, y2, ans.w, h2, { r: 16, fill: "none", stroke: C.teal, sw: 1.5, filter: "url(#glow)" }));
  p.push(...lines({ ...ans }, ["Ranked excerpts", "Sources and date", "Topic coverage"]));

  const a2 = y2 + 29;
  p.push(arrow(fetch.x - 6, a2, resolve.x + resolve.w + 8, a2));
  p.push(arrow(resolve.x - 6, a2, tools.x + tools.w + 8, a2));
  p.push(arrow(tools.x - 6, a2, client.x + client.w + 8, a2, C.teal, "aht"));
  const ax = client.x + 44;
  p.push(arrow(ax, y2 - 6, ax, y1 + h1 + 8, C.teal, "aht"));
  p.push(text(ax + 16, (y2 + y1 + h1) / 2 + 5, "returned with sources", { size: 14, mono: true, fill: C.teal }));

  const noteY = y2 + h2 + 40;
  p.push(text(M, noteY, "Runs as a native Rust binary. Platforms without a prebuilt binary, or GT_RUNTIME=node, use the Node.js", { size: 16, fill: C.text2 }));
  p.push(text(M, noteY + 24, "implementation: same flow, same output.", { size: 16, fill: C.text2 }));
  const h = noteY + 24 + 84;
  p.push(...footer(h));

  const mk = (id, color) => `<marker id="${id}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="9" markerHeight="9" orient="auto"><path d="M0,1 L9,5 L0,9 Z" fill="${color}"/></marker>`;
  const defs = [mk("ah", C.line3), mk("aht", C.teal), glowFilter("glow", 6, 0.8)].join("\n");

  return svgDoc({
    w: W,
    h,
    id: "architecture",
    title: "GroundTruth request flow",
    desc:
      `01 Client (any MCP client over stdio or HTTP, or the gt-mcp CLI) calls one of ${stats.toolCount} tools. ` +
      `03 Resolve maps the name through the registry of ${stats.libraries} libraries, then ${RESOLVE_STEPS.join(", then ")}. ` +
      `04 Cache and fetch checks the memory LRU and disk cache, then tries ${steps.join(", ")}; the first good hit wins. ` +
      "05 Sanitize filters prompt injection, blocks SSRF and strips boilerplate. 06 BM25 ranks sections against the topic within a token budget. " +
      "07 The evidence gate requires the topic terms in the source text or reports a miss. 08 The answer returns to the client with ranked excerpts, sources, fetch date and topic coverage. " +
      "The server runs as a native Rust binary; platforms without a prebuilt binary, or GT_RUNTIME=node, use the Node.js implementation with the same flow and output.",
    defs,
    body: p.join("\n"),
  });
}
