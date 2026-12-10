// Makes tests/data/guards-expected.json: the original content guards on the fixture cache documents (whole
// and cut to several lengths) and on crafted pages. Run from the repository root:
//   node node_modules/tsx/dist/cli.mjs rust/gt-net/tools/gen-guards-expected.mts
import fs from "node:fs";
import * as g from "../../../src/services/content-guards.ts";

const cacheRows = JSON.parse(fs.readFileSync("rust/gt-net/tests/data/gt-cache-expected.json", "utf8")) as Array<{ data: string }>;
const fence = "```";
const pad = (s: string, n: number) => s + " lorem ipsum dolor sit amet".repeat(Math.ceil(n / 27)).slice(0, Math.max(0, n - s.length));
const crafted: string[] = [
  "", "x", "# Title\n\nshort", "Warning: Target URL returned error 404: Not Found\nMarkdown Content:\n" + "x".repeat(300),
  "# 404\n\nThe page could not be found.\n" + "y".repeat(400), "# Not Found\n\nThis resource not found.\n" + fence + "\ncode\n" + fence + "\n" + "y".repeat(400),
  "Sign in to continue", "please sign in to continue reading this page", pad("Members only area. Create an account.", 900), pad("Members only area. Create an account.", 1200),
  "Just a moment... checking your browser before accessing", pad("Checking your browser. Ray ID: abc", 2000) + fence + "\ncode\n" + fence, pad("Ray ID: 123", 1600),
  "Rate limit exceeded. Too many requests, please try again later.", pad("status 429 error", 1700) + fence + "x" + fence, pad("Error 429", 400),
  pad("Start your free trial. Book a demo. Pricing. Trusted by teams.", 800), pad("Start your free trial. Book a demo.", 800) + "\n" + fence + "\ncode\n" + fence,
  '<div id="root"></div>', '<div id="app"> </div>', "Loading... please wait", "Loading...\n" + pad("# Docs", 1600) + "\n" + fence + "\ncode\n" + fence + "\n",
  "Please enable JavaScript to continue", "<!DOCTYPE html><html><head><meta charSet=\"utf-8\"><link rel=\"preload\" href=\"/a\"><script src=\"/x.js\"></script></head>" + "z".repeat(300),
  '<!doctype html><div class="' + "c".repeat(60) + '"></div><script>x</script><div id="__next"></div>' + "p".repeat(200),
  pad("<link rel=\"apple-touch-icon\" href=a>apple-touch-icon apple-touch-icon <script>", 400) + "_next/static/",
  "data:text/javascript;base64,AAAA " + "q".repeat(250) + ' id="___gatsby" data-react-helmet="true"',
  "# Page not found\n\nOops! Sorry, that page doesn't exist.", "oops! this thing doesn't exist", pad("page   not   found", 2500), pad("page not found", 3100), "# 404\nsomething",
  "# not found\n", "## Not Found.\n\nresource doesn't exist", "\u{1F600} emoji \u00e9 text ".repeat(80), "\r\n".repeat(200) + "a", " ".repeat(200),
  "<p>" + "hello world ".repeat(30) + "</p>", pad("# Real docs\n\n", 1800) + "\n" + fence + "js\nconst a = 1;\n" + fence,
  "ß".repeat(300), "İ".repeat(100) + " just a moment", "Σ".repeat(10) + " premium content",
];
const cases: Array<Record<string, unknown>> = [];
const run = (text: string) => {
  const gb = g.isGarbageContent(text);
  return [g.isHtmlBlob(text), g.isErrorPage(text), g.isLoginWall(text), g.isCloudflareChallenge(text), g.isRateLimitPage(text), g.isMarketingPage(text), g.isEmptySPAShell(text), gb.garbage, gb.reason];
};
const safeCut = (s: string, n: number) => { let k = Math.min(n, s.length); if (k > 0 && k < s.length) { const c = s.charCodeAt(k - 1); if (c >= 0xd800 && c <= 0xdbff) k--; } return s.slice(0, k); };
for (const text of crafted) cases.push({ text, r: run(text) });
const cuts = [60, 150, 250, 450, 700, 999, 1200, 1500, 1700, 2600, 3200, 5200];
cacheRows.forEach((row, src) => {
  if (!row.data) return;
  cases.push({ src, n: null, r: run(row.data) });
  for (const n of cuts) { if (n < row.data.length) cases.push({ src, n: safeCut(row.data, n).length, r: run(safeCut(row.data, n)) }); }
});
fs.writeFileSync("rust/gt-net/tests/data/guards-expected.json", JSON.stringify(cases));
console.log(JSON.stringify({ cases: cases.length, garbage: cases.filter((c) => (c.r as unknown[])[7]).length }));
