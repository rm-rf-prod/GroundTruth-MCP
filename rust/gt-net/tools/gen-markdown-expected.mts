// Makes tests/data/markdown-expected.json: docsifyToRaw and directToMarkdown / fullDirect of the original on
// crafted inputs. Run from the repository root:
//   node node_modules/tsx/dist/cli.mjs rust/gt-net/tools/gen-markdown-expected.mts
import fs from "node:fs";
import { docsifyToRaw, directToMarkdown } from "../../../src/services/http/markdown.ts";
import { hashContent } from "../../../src/services/http/request.ts";
import { convertHtmlToMarkdown } from "../../../src/utils/html-to-md.ts";

const docsify = [
  "https://getpino.io/#/docs/web", "https://x.dev/base/#/guide/a?x=1", "https://x.dev/#/a.md", "https://x.dev/#/a.MARKDOWN", "https://x.dev/#/a//",
  "https://x.dev/#/", "https://x.dev/#/?q", "https://x.dev/page", "https://x.dev/#/a\nb", "http://h/#/a/b/c.md?z", "HTTPS://x.dev/#/a", "ftp://x.dev/#/a",
  "https://x.dev/a/b/#/c/d", "https://x.dev/a#b/#/c", "https://x.dev/#/a#/b", "https://x.dev/#/a.md/", "https://x.dev/#/a?b?c", "https://x.dev/#/\u00e9t\u00e9", "https://x.dev//#/a",
  "https://x.dev/#//a", "https://x.dev/#/a?x\ny", "https://x.dev/#/ ", "https://x.dev/ #/a",
];
const para = (n: number) => "<p>" + "A paragraph of real documentation text about the subject at hand. ".repeat(n) + "</p>";
const lead = "<p>" + "A lead paragraph of real text that is long enough to pass the length gate. ".repeat(4) + "</p>";
const big = "word ".repeat(3000);
const pages: Array<{ text: string; contentType: string | null }> = [
  { text: "# Title\n\n" + "Plain markdown body with enough words to pass the gate. ".repeat(4), contentType: "text/markdown" },
  { text: "short markdown", contentType: "text/markdown" },
  { text: "<!DOCTYPE html><html><body><main><h1>Guide</h1>" + para(12) + "</main></body></html>", contentType: "text/html; charset=utf-8" },
  { text: "<html><body><nav>" + "<a href='/x'>link</a> ".repeat(80) + "</nav><main><h1>Lead</h1><p>" + "One short lead paragraph that is the only content here, kept intentionally brief but long enough. ".repeat(3) + "</p></main><div class='hidden'>" + "hidden words that count as visible text ".repeat(400) + "</div></body></html>", contentType: "text/html" },
  { text: "<html><body><div id=\"root\"></div><script src=\"/app.js\"></script></body></html>", contentType: "text/html" },
  { text: "Just a moment... checking your browser. " + "x ".repeat(100), contentType: "text/plain" },
  { text: "<html><body><article><h2>API</h2>" + para(4) + "<pre><code>const a = 1;\nconst b = 2;</code></pre>" + para(6) + "</article></body></html>", contentType: null },
  { text: "# Docs\n\n" + "word ".repeat(30) + "\n```js\ncode\n```\n", contentType: "text/plain; charset=utf-8" },
  { text: "plain text that is exactly long enough to count: " + "z".repeat(60), contentType: "" },
  { text: "<p>" + "tiny ".repeat(10) + "</p>", contentType: "text/html" },
  { text: "<html><body><div class='content'>" + lead + "</div><aside>" + big + "</aside></body></html>", contentType: "text/html" },
  { text: "<html><body><main>" + lead + "</main><aside>" + big + "</aside><footer>" + big + "</footer></body></html>", contentType: "text/html" },
];
// A page the original rejects although its HTML converts to 200+ chars lost its content to the 1/20 gate: thin.
const dm = pages.map((p) => {
  const page = { text: p.text, contentType: p.contentType ?? "" };
  const direct = directToMarkdown(page);
  const thin = direct === null && /<html|<p/i.test(p.text) && convertHtmlToMarkdown(p.text).length >= 200;
  return { ...p, direct, thin, converted: thin ? convertHtmlToMarkdown(p.text) : null };
});
const hashes = ["", "a", "hello world", "\u00e9\u{1F600}", "x".repeat(10000)].map((s) => [s, hashContent(s)]);
fs.writeFileSync("rust/gt-net/tests/data/markdown-expected.json", JSON.stringify({ docsify: docsify.map((u) => [u, docsifyToRaw(u)]), direct: dm.map((d) => ({ text: d.text, contentType: d.contentType ?? "", md: d.direct, thin: d.thin, converted: d.converted })), hashes }));
console.log(JSON.stringify({ docsify: docsify.length, pages: pages.length, hits: dm.filter((d) => d.direct !== null).length, thin: dm.filter((d) => d.thin).length }));
