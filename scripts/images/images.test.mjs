// node --test scripts/images/
import { test } from "node:test";
import assert from "node:assert/strict";
import { writeFileSync, mkdtempSync, readFileSync, readdirSync, existsSync } from "fs";
import { tmpdir } from "os";
import { join, dirname, resolve } from "path";
import { fileURLToPath } from "url";
import { verdict, performanceSvg } from "./performance.mjs";
import { loadStats, loadBench } from "./data.mjs";
import { heroSvg } from "./hero.mjs";
import { architectureSvg } from "./architecture.mjs";
import { coverageSvg } from "./coverage.mjs";
import { cliSvg } from "./cli.mjs";
import { textWidth } from "./svg.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "../..");
const benchFile = join(here, "bench.json");
const stats = loadStats();
const bench = loadBench(benchFile);
const images = {
  hero: heroSvg(stats),
  architecture: architectureSvg(stats),
  coverage: coverageSvg(stats),
  cli: cliSvg(),
  performance: performanceSvg(bench),
};
const readme = readFileSync(join(repo, "README.md"), "utf-8");

test("verdict names the direction honestly", () => {
  const v = (m) => { const r = verdict(m); return `${r.factor} ${r.word}`; };
  assert.equal(v({ before: 810, after: 120, unit: "ms" }), "6.8x faster");
  assert.equal(v({ before: 46, after: 3.8, unit: "ms" }), "12x faster");
  assert.equal(v({ before: 100, after: 130, unit: "ms" }), "1.3x slower");
  assert.equal(v({ before: 182, after: 96, unit: "MB" }), "1.9x smaller");
  assert.equal(v({ before: 210, after: 1450, unit: "req/s", better: "higher" }), "6.9x higher");
  assert.equal(v({ before: 200, after: 100, unit: "req/s", better: "higher" }), "2.0x lower");
});

test("loadBench rejects malformed files", () => {
  const dir = mkdtempSync(join(tmpdir(), "gt-bench-"));
  const file = (o) => { const f = join(dir, `${Math.random()}.json`); writeFileSync(f, JSON.stringify(o)); return f; };
  assert.throws(() => loadBench(file({})), /non-empty array/);
  assert.throws(() => loadBench(file({ metrics: [{ label: "x", before: 0, after: 1, unit: "ms" }] })), /before/);
  assert.throws(() => loadBench(file({ metrics: [{ label: "x", before: 1, after: 1, unit: "ms", better: "up" }] })), /better/);
  assert.equal(bench.length, 8);
});

test("counts are parsed from source and agree with each other", () => {
  const { audit, surface } = stats;
  assert.ok(stats.libraries > 0);
  assert.equal(stats.toolNames.length, stats.toolCount);
  assert.equal(audit.total, audit.categories.reduce((s, c) => s + c.total, 0));
  assert.equal(audit.total, Object.values(audit.severity).reduce((s, n) => s + n, 0));
  assert.ok(stats.ecosystems.reduce((s, e) => s + e.count, 0) >= stats.libraries, "every library lands in an ecosystem");
  for (const list of [audit.extensions, surface.prompts, surface.resources, surface.manifests, surface.fallbacks]) assert.ok(list.length > 0);
  assert.ok(surface.topics > 0 && surface.topicHosts > 0);
});

test("textWidth uses measured advances", () => {
  assert.equal(Math.round(textWidth("iiii", 100)), Math.round(textWidth("iiii", 100, { weight: 400 })));
  assert.ok(textWidth("WWWW", 20) > textWidth("iiii", 20) * 2);
  assert.equal(textWidth("abc", 10, { mono: true }), 3 * 10 * 0.56);
});

for (const [name, svg] of Object.entries(images)) {
  test(`${name}: well-formed, accessible and free of authoring traces`, () => {
    assert.match(svg, /^<svg [^>]*width="1280"/);
    assert.match(svg, /<title id="[^"]+">[^<]+<\/title>/);
    assert.match(svg, /<desc id="[^"]+">[^<]+<\/desc>/);
    assert.doesNotMatch(svg, /<!--|TODO|FIXME|NaN|undefined|Infinity/);
    assert.doesNotMatch(svg, /\p{Extended_Pictographic}/u);
    assert.doesNotMatch(svg, /claude|anthropic|openai|generated|\bAI\b|agent/i);
    assert.equal((svg.match(/<g>/g) ?? []).length, (svg.match(/<\/g>/g) ?? []).length - 1, "balanced groups (the frame group is the extra close)");
  });

  test(`${name}: committed SVG and 2x PNG match the generator`, () => {
    const svgPath = join(repo, "assets", `${name}.svg`);
    assert.ok(existsSync(svgPath), `assets/${name}.svg missing: run node scripts/images/render.mjs`);
    assert.equal(readFileSync(svgPath, "utf-8"), svg, `assets/${name}.svg is stale: run node scripts/images/render.mjs`);
    const [, w, h] = svg.match(/width="(\d+)" height="(\d+)"/);
    const png = readFileSync(join(repo, "assets", `${name}.png`));
    assert.equal(png.readUInt32BE(16), w * 2);
    assert.equal(png.readUInt32BE(20), h * 2);
  });
}

test("image generators stay under 200 lines", () => {
  for (const f of readdirSync(here).filter((n) => n.endsWith(".mjs"))) {
    const lines = readFileSync(join(here, f), "utf-8").split("\n").length;
    assert.ok(lines <= 200, `${f} has ${lines} lines`);
  }
});

test("README: links and images exist, fences balance, no authoring traces", () => {
  for (const [, target] of readme.matchAll(/(?:src="|\]\()(\.\/[^")#]+)/g)) assert.ok(existsSync(join(repo, target)), `missing ${target}`);
  assert.equal((readme.match(/^```/gm) ?? []).length % 2, 0);
  assert.doesNotMatch(readme, /<!--|TODO|FIXME|\u2013|\u2014|\p{Extended_Pictographic}/u);
  for (const name of Object.keys(images)) assert.ok(readme.includes(`./assets/${name}.png`), `README does not show ${name}`);
});

test("README facts match the source", () => {
  const { audit, surface } = stats;
  const has = (s) => assert.ok(readme.includes(s), `README lacks: ${s}`);
  has(`${stats.libraries}+ libraries in ${stats.ecosystems.length} ecosystems`);
  has(`${audit.total}+ patterns in ${audit.categories.length} categories`);
  has(Object.entries(audit.severity).map(([k, v]) => `${v} ${k}`).join(", "));
  has(`${surface.topics} curated topics from ${surface.topicHosts} hosts`);
  has(`${stats.toolCount} tools, ${surface.prompts.length} prompts, ${surface.resources.length} resources`);
  has(`${stats.toolCount} specialized tools`);
  const llms = readFileSync(join(repo, "llms.txt"), "utf-8");
  const coverageLine = `${stats.ecosystems.length} language ecosystems, ${surface.prompts.length} MCP prompts, ${surface.resources.length} MCP resources and ${surface.topics} curated search topics`;
  assert.ok(llms.includes(coverageLine), `llms.txt lacks: ${coverageLine}`);
  has(`${stats.registryFacts.llmsTxt} publish`);
  has(`${stats.registryFacts.bestPractices} list curated`);
  const resolution = readme.split("\n").find((l) => l.startsWith("| Name resolution |")) ?? "";
  for (const label of ["Registry", ...surface.fallbacks]) assert.ok(resolution.includes(label), `Name resolution row lacks ${label}`);
  for (const n of [...stats.toolNames, ...surface.prompts, ...surface.resources, ...audit.extensions, ...audit.categories.map((c) => c.name)]) has(`\`${n}\``);
  for (const f of surface.manifests.filter((f) => ["package.json", "Cargo.toml", "pubspec.yaml"].includes(f))) has(f);
  has(`${surface.manifests.length} files`);
  for (const m of bench) {
    const f = (v) => new Intl.NumberFormat("en-US", { maximumFractionDigits: 1 }).format(v);
    const v = verdict(m);
    has(`| ${f(m.before)} ${m.unit} | ${f(m.after)} ${m.unit} | ${v.factor} ${v.word} |`);
  }
});
