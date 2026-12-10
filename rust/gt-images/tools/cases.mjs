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
  { dy: 3, opacity: 0.5 }, { weight: "bold" },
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
const STATS = {
  empty: {},
  nullish: null,
  small: { libraries: 4, ecosystems: [{ label: "Go", count: 3 }, { label: "Rust", count: 2 }], perLibrary: [{ $set: ["Go"] }, { $set: ["Go", "Rust"] }, { $set: ["Go"] }, { $set: ["Rust"] }], auditPatterns: 5, auditCategories: 2, toolCount: 3, toolNames: ["gt_a", "gt_b", "gt_c"], version: "0.0.1" },
  wide: { libraries: 1234567, ecosystems: Array.from({ length: 30 }, (_, i) => ({ label: "Eco " + i, count: 40 - i })), perLibrary: [], auditPatterns: 1000, auditCategories: 99, toolCount: 14, toolNames: Array.from({ length: 14 }, (_, i) => "gt_tool_" + i), version: "10.20.30" },
  strings: { libraries: "7", ecosystems: [], perLibrary: [], auditPatterns: "x", auditCategories: null, toolCount: "2", toolNames: [], version: 5 },
};
const METRICS = {
  one: [{ label: "Cold start", before: 810, after: 120, unit: "ms" }],
  higher: [{ label: "Warm queries per second with a rather long label to wrap", before: 210, after: 1450, unit: "req/s", better: "higher" }, { label: "Memory", before: 182, after: 96, unit: "MB" }],
  worse: [{ label: "Slower", before: 100, after: 130, unit: "ms" }, { label: "Larger", before: 10, after: 12.5, unit: "KB" }, { label: "Lower", before: 200, after: 100, unit: "ops", better: "higher" }],
  eight: Array.from({ length: 8 }, (_, i) => ({ label: "Metric number " + i, before: 5 + i, after: 1 + i, unit: i % 2 ? "s" : "MB" })),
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

const ARITY = { esc: 1, text: 4, rect: 5, line: 7, hbar: 6, textWidth: 3, svgDoc: 1, glowFilter: 3, verdict: 1, performanceSvg: 1, topEcosystems: 2 };
const SIZES = [{ $num: "NaN" }, 0, 10, 18.5, 22, 48, "30"];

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
  for (const w of [0, 1, 2, 3, 8.5, -4, { $num: "NaN" }]) add("hbar", 10, 20, w, 22, "#0af", 4);
  add("hbar", 10, 20, 100, 22, "#0af", U);
  for (const sz of SIZES) for (const w of [U, 400, 600, 700, {}, { weight: 700 }, { mono: true }]) add("textWidth", "Hello, world 0123", sz, w);
  for (const s of ["", "i l . ,", "WWW MMM", "caf\u00e9 \u{1F600}", 5, null]) add("textWidth", s, 20, 400);
  add("svgDoc", { w: 100, h: 50, id: "x", title: "T<", desc: "D&", body: "<g/>", defs: "<d/>" });
  add("svgDoc", { w: 100, h: 50, id: "x", title: "T", desc: "D", body: "<g/>" });
  add("svgDoc", { w: "10", h: 5.5, id: 3, title: 4, desc: 5, body: 6, defs: null });
  for (const a of [["g", 6, 0.5], ["glow", 0, 1], ["x", { $num: "NaN" }, U], [U, U, U], ["a<b", "7", "0.3"]]) add("glowFilter", ...a);
  const six = [[810, 120, "ms"], [46, 3.8, "ms"], [100, 130, "ms"], [182, 96, "MB"], [210, 1450, "req/s", "higher"], [200, 100, "req/s", "higher"], [1, 1, "s"], [0, 5, "ms"], [5, 0, "ms"], [1, 9.99, "ms", "higher"], [9, 10, "min"], [3, 1, "\u00b5s"], [3, 1, "Sec"], [1, 1, "ms", "up"]];
  for (const [before, after, unit, better] of six) add("verdict", { before, after, unit, better });
  add("verdict", { before: "10", after: "2", unit: "ms" });
  add("verdict", { before: 4, after: 2 });
  add("verdict", { before: 4, after: 2, unit: 5 });
  add("verdict", { before: 4, after: 2, unit: "ms", better: null });
  for (const [k, m] of Object.entries(METRICS)) add("performanceSvg", m);
  for (const [k, s] of Object.entries(STATS)) {
    for (const fn of ["heroSvg", "architectureSvg", "coverageSvg", "cliSvg"]) add(fn, s);
    for (const n of [U, 0, 1, 2, 5, 14, -1, 1.5, "3", null, { $num: "NaN" }]) add("topEcosystems", s, n);
  }
  for (const fn of ["heroSvg", "architectureSvg", "coverageSvg", "cliSvg"]) add(fn, { $ref: "tree" });
  for (const ref of ["real", "tree"]) for (const n of [U, 0, 1, 3, 5, 14, 100]) add("topEcosystems", { $ref: ref }, n);
  return out;
}
