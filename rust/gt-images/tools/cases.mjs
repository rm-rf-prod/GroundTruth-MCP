// Calls of the drawing functions: a pool of awkward values per argument plus calls that draw real things.

const U = { $undefined: true };
const POOL = [
  U, null, true, false, 0, { $num: "-0" }, { $num: "NaN" }, { $num: "Infinity" }, 1, 2.5, -3, 1e21, 12345.678,
  "", "a", "x y", "a<b>&\"'", "caf\u00e9", "\u65e5\u672c", "12", " 7 ", [], [1, "x", null], ["a", "b"], {}, { a: 1 },
  { label: "x" }, { $set: [1, 2] },
];
const OPTS = [
  {}, { size: 12 }, { size: "20", weight: 700 }, { fill: "#fff", anchor: "middle" }, { mono: true, ls: -2 }, { anchor: "end", size: 0 },
  { r: 4, fill: "red", stroke: null }, { r: 0, stroke: "#123", sw: 2 }, { fill: null }, { size: U }, { ls: 0.5, mono: 1 },
  { dy: 3, opacity: 0.5 }, { weight: "bold" }, { filter: "url(#f)", opacity: 0.4 }, { weight: 500 }, { weight: 640 }, { weight: 449 },
];
const SPANS = [
  [["a", { weight: 700 }], [" b", { size: 10, fill: "#abc" }]],
  [["only", {}]],
  [],
  [["x"]],
  [["a<b", { mono: true }], ["&", { ls: 1 }]],
  ["plain"],
  [[1, { size: 9 }]],
  [null],
];
const sev = (critical, high, medium, low) => ({ critical, high, medium, low });
const AUDIT = {
  total: 5,
  categories: [{ name: "security", total: 3, severity: sev(1, 1, 0, 1) }, { name: "perf", total: 2, severity: sev(0, 1, 1, 0) }],
  severity: sev(1, 2, 1, 1),
  extensions: [".ts", ".js"],
};
const SURFACE = { prompts: ["p-one", "p-two"], resources: ["r-one"], manifests: ["package.json", "go.mod"], fallbacks: ["npm", "PyPI"], topics: 12, topicHosts: 4 };
const small = {
  libraries: 4, ecosystems: [{ label: "Go", count: 3 }, { label: "Rust", count: 2 }, { label: "Language-agnostic", count: 1 }],
  perLibrary: [{ $set: ["Go"] }, { $set: ["Go", "Rust"] }, { $set: ["Go"] }, { $set: ["Rust"] }], registryFacts: { llmsTxt: 2, bestPractices: 3 },
  audit: AUDIT, surface: SURFACE, auditPatterns: 5, auditCategories: 2, toolCount: 3, toolNames: ["gt_a", "gt_b", "gt_c"], version: "0.0.1",
};
const wide = {
  ...small, libraries: 1234567, ecosystems: Array.from({ length: 30 }, (_, i) => ({ label: "Eco " + i, count: 40 - i })),
  audit: { ...AUDIT, categories: Array.from({ length: 12 }, (_, i) => ({ name: "category " + i, total: 12 - i, severity: sev(i % 2, i % 3, 1, 12 - i - (i % 2) - (i % 3) - 1) })) },
  surface: { ...SURFACE, prompts: Array.from({ length: 14 }, (_, i) => "prompt-name-" + i), fallbacks: ["npm", "PyPI", "GitHub", "crates.io", "Go modules"] },
  toolCount: 14, toolNames: Array.from({ length: 14 }, (_, i) => "gt_tool_" + i), version: "10.20.30",
};
const STATS = {
  empty: {},
  nullish: null,
  small,
  wide,
  longTools: { ...small, toolNames: ["gt_" + "x".repeat(60), "gt_b"] },
  noFallbacks: { ...small, surface: { ...SURFACE, fallbacks: ["mystery"] } },
  strings: { ...small, libraries: "7", ecosystems: [], toolCount: "2", toolNames: [], audit: { ...AUDIT, categories: [] }, version: 5 },
  noAudit: { ...small, audit: {} },
  badSurface: { ...small, surface: { fallbacks: [] } },
};
const METRICS = {
  one: [{ label: "Cold start", before: 810, after: 120, unit: "ms" }],
  higher: [{ label: "Warm queries per second with a rather long label to wrap", before: 210, after: 1450, unit: "req/s", better: "higher" }, { label: "Memory", before: 182, after: 96, unit: "MB" }],
  worse: [{ label: "Slower", before: 100, after: 130, unit: "ms" }, { label: "Larger", before: 10, after: 12.5, unit: "KB" }, { label: "Lower", before: 200, after: 100, unit: "ops", better: "higher" }],
  twelve: Array.from({ length: 12 }, (_, i) => ({ label: "Metric number " + i, before: 5 + i, after: 1 + i, unit: i % 2 ? "s" : "MB" })),
  odd: [{ label: "", before: 0, after: 0, unit: "" }, { label: "x", before: 1, after: 0, unit: null }, { label: 5, before: "3", after: "1", unit: "min" }],
  notArray: { length: 2 },
  empty: [],
};

function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), s | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const ARITY = {
  esc: 1, text: 4, rect: 5, line: 7, circle: 4, hbar: 6, textWidth: 3, svgDoc: 1, glowFilter: 3, mark: 3, panel: 5, kpi: 7, header: 1,
  assertFits: 4, lockup: 3, footer: 1, ecosystemPanel: 6, auditPanel: 6, chips: 5, surfacePanel: 4, verdict: 1, performanceSvg: 1,
};
const SIZES = [{ $num: "NaN" }, 0, 10, 18.5, 22, 48, "30"];
const HEADS = [{ eyebrow: "a", title: "b" }, { eyebrow: "ab", title: "t", subtitle: "s" }, { eyebrow: "\u00df", title: ["x"], subtitle: ["y", 1] }, { eyebrow: "a" }, { eyebrow: [], title: "b" }, { title: "b" }, { eyebrow: "a", title: "b", subtitle: 0 }];
const ROWS = [
  [{ label: "A", note: "n", items: ["x", "y"] }],
  [{ label: "Wrapped", note: "many chips", items: Array.from({ length: 30 }, (_, i) => "item-number-" + i) }, { label: "B", note: "", items: [] }],
  [{ label: "Odd", note: "n", items: "abc" }],
  [{ label: "Odd", note: "n", items: [1] }],
  [{ items: [] }],
  [[]],
  [5],
  [],
];

export function cases() {
  const out = [];
  const add = (fn, ...args) => out.push({ fn, args });
  const pick = rng(7);
  for (const [fn, n] of Object.entries(ARITY)) {
    for (let i = 0; i < 40; i++) add(fn, ...Array.from({ length: n }, () => POOL[Math.floor(pick() * POOL.length)]));
  }
  for (const s of ["", "a<b>&\"' c", "caf\u00e9", "\u{1F600} x", 5, null, U, ["a", "b"], { a: 1 }]) add("esc", s);
  for (const o of OPTS) for (const c of ["Hello", "a<b", "", 5, "\u{1F600} x"]) add("text", 10, 20.5, c, o);
  for (const sp of SPANS) for (const o of OPTS.slice(0, 5)) add("text", 1, 2, sp, o);
  for (const o of OPTS) add("rect", 1, 2, 30, 40, o);
  add("rect", 1, 2, 3, 4);
  add("rect", 1, 2, 3, 4, U);
  for (const sw of [U, 1, 2, "x", null]) add("line", 0, 0, 10, 10, "#abc", sw, U);
  add("line", 1, 2, 3, 4, "red", U, { opacity: 0.5, "stroke-dasharray": "2 2" });
  add("line", 1, 2, 3, 4, "red", 1.5, { a: "<b>" });
  for (const o of [U, null, {}, { fill: "red" }, "ab", 5, { r: 9 }, { "stroke-opacity": 0.5 }]) add("circle", 1, 2.5, 3, o);
  for (const w of [0, 1, 2, 3, 8.5, -4, { $num: "NaN" }]) add("hbar", 10, 20, w, 22, "#0af", 4);
  add("hbar", 10, 20, 100, 22, "#0af", U);
  for (const sz of SIZES) for (const w of [U, 400, 449, 450, 500, 549, 550, 600, 649, 650, 700, 900, {}, { weight: 700 }, { mono: true }]) add("textWidth", "Hello, world 0123 ~\u00e9", sz, w);
  for (const s of ["", "i l . ,", "WWW MMM", "caf\u00e9 \u{1F600}", 5, null, U, ["a", "b"], { $set: ["a", "bc"] }]) for (const o of [{}, { mono: true }]) add("textWidth", s, 20, o);
  add("svgDoc", { w: 100, h: 50, id: "x", title: "T<", desc: "D&", body: "<g/>", defs: "<d/>" });
  add("svgDoc", { w: 100, h: 50, id: "x", title: "T", desc: "D", body: "<g/>" });
  add("svgDoc", { w: "10", h: 5.5, id: 3, title: 4, desc: 5, body: 6, defs: null });
  for (const a of [["g", 6, 0.5], ["glow", 0, 1], ["x", { $num: "NaN" }, U], [U, U, U], ["a<b", "7", "0.3"]]) add("glowFilter", ...a);
  for (const a of [[80, 62, 40], [1, 2], [0, 0, 44], [10.5, 3.25, 30], [{ $num: "NaN" }, 1, 2], [1, 2, "10"], [null, null, null], [1, 2, 0], [-5, 7, 3.3333]]) add("mark", ...a);
  for (const o of [U, {}, { title: "T" }, { title: "T", tag: "01" }, { tag: "t", lift: false }, { title: ["a"], tag: 5 }, { title: "<x>", lift: null }]) add("panel", 10, 20, 300, 200, o);
  add("panel", "a", 2, 3, 4, { title: "T" });
  add("panel", 1, "b", 3, 4, { tag: "t" });
  for (const a of [[1, 2, 300, 108, 795, "Libraries", "registry"], [1, 2, 300, 108, "x", "Name", U], [1, 2, 3, 4, [1], ["a", { size: 9 }], 0]]) add("kpi", ...a);
  for (const h of HEADS) add("header", h);
  for (const a of [["abc", 10, 5], ["abc", 10, 500], ["abcdef", 10, 5, { mono: true }], ["abc", 10, "100"], ["", 10, 0], ["abc", 10, { $num: "NaN" }], [["a"], 10, 500], ["x", { $num: "Infinity" }, 5]]) add("assertFits", ...a);
  for (const a of [[1280 - 64, 64, "end"], [64, 64], [64.5, 10, "start"], ["a", 2, "end"], [10, "b", "end"], [1, 2, null]]) add("lockup", ...a);
  for (const h of [100, 450.5, 0, "x", -1]) add("footer", h);
  for (const [k, s] of Object.entries(STATS)) {
    for (const pitch of [22, 10.5, "x"]) {
      add("ecosystemPanel", 64, 300, 560, 200, s, pitch);
      add("auditPanel", 664, 300, 560, 200, s, pitch);
    }
    add("auditPanel", "a", 2, 300, 200, s, 22);
  }
  for (const ref of ["real", "tree"]) for (const fn of ["ecosystemPanel", "auditPanel"]) add(fn, 64, 300, 560, 300, { $ref: ref }, 22);
  for (const labels of [["a", "b"], [], ["wide-label-one", "wide-label-two", "wide-label-three"], "abc", [1], [null], U, { $set: ["a", "b"] }]) for (const o of [U, {}, { size: 20, pitch: 40 }, { size: "x" }]) add("chips", 10, 20, 100, labels, o);
  add("chips", "a", 20, 100, ["x"]);
  for (const rows of ROWS) add("surfacePanel", 64, 300, 1152, rows);
  add("surfacePanel", "a", 2, 3, ROWS[0]);
  add("surfacePanel", 64, 300, 1152, U);
  add("surfacePanel", 64, 300, 1152, { 0: { label: "A" }, length: 1 });
  const six = [[810, 120, "ms"], [46, 3.8, "ms"], [100, 130, "ms"], [182, 96, "MB"], [210, 1450, "req/s", "higher"], [200, 100, "req/s", "higher"], [1, 1, "s"], [0, 5, "ms"], [5, 0, "ms"], [1, 9.99, "ms", "higher"], [9, 10, "min"], [3, 1, "\u00b5s"], [3, 1, "Sec"], [1, 1, "ms", "up"]];
  for (const [before, after, unit, better] of six) add("verdict", { before, after, unit, better });
  add("verdict", { before: "10", after: "2", unit: "ms" });
  add("verdict", { before: 4, after: 2 });
  add("verdict", { before: 4, after: 2, unit: 5 });
  add("verdict", { before: 4, after: 2, unit: "ms", better: null });
  for (const [k, m] of Object.entries(METRICS)) add("performanceSvg", m);
  add("performanceSvg", { $ref: "bench" });
  for (const [k, s] of Object.entries(STATS)) for (const fn of ["heroSvg", "architectureSvg", "coverageSvg"]) add(fn, s);
  for (const fn of ["heroSvg", "architectureSvg", "coverageSvg"]) for (const ref of ["real", "tree"]) add(fn, { $ref: ref });
  add("cliSvg");
  add("cliSvg", 5);
  return out;
}
