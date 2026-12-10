// Makes tests/data/fixture-expected.json: what the original returns for the cached docs, GitHub files, release notes and
// pages of rust/fixtures/gt-cache with no network. Work on a copy of the fixture (reads can remove corrupt entries).
//   GT_CACHE_DIR=<copy> GT_CACHE_TTL_MS=999999999999 GT_SWR_STALE_TTL_MS=999999999999 GT_LOG_LEVEL=error \
//     bwrap --dev-bind / / --unshare-net node node_modules/tsx/dist/cli.mjs rust/gt-docs/tools/gen-fixture-expected.mts <out.json> <md-urls.txt>
import fs from "node:fs";
import { createHash } from "node:crypto";
import { fetchDocs } from "../../../src/services/doc-fetch.ts";
import { fetchGitHubContent, fetchGitHubReleases } from "../../../src/services/github.ts";
import { fetchMultiplePages, fetchFirstSuccessful, assemblePages } from "../../../src/services/deep-fetch-pages.ts";
import { deepFetchForTopic } from "../../../src/services/deep-fetch.ts";
import type { FetchResult } from "../../../src/types.ts";

const digest = (s: string) => {
  const well = s.isWellFormed() ? s : s.toWellFormed();
  return { len: well.length, hash: createHash("sha256").update(well).digest("hex").slice(0, 16), lone: !s.isWellFormed() };
};
const shape = (r: FetchResult) => ({ url: r.url, sourceType: r.sourceType, content: digest(r.content), contentHash: r.contentHash ?? null, stamped: typeof r.fetchedAt === "string" && /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$/.test(r.fetchedAt) });

const DOCS: Array<[string, string?, string?]> = [
  ["https://pandas.pydata.org/docs"],
  ["https://requests.readthedocs.io/en/latest/"],
  ["https://nextjs.org/docs", "https://nextjs.org/llms.txt"],
  ["https://www.prisma.io/docs", "https://www.prisma.io/docs/llms.txt"],
  ["https://zod.dev", "https://zod.dev/llms.txt"],
  ["https://fastapi.tiangolo.com"],
  ["https://orm.drizzle.team/docs", "https://orm.drizzle.team/llms.txt"],
  ["https://react.dev", "https://react.dev/llms.txt"],
  ["https://hono.dev/docs", "https://hono.dev/llms.txt", "https://hono.dev/llms-full.txt"],
];
const TOPIC_DOCS: Array<[string, string, string | undefined, string | undefined]> = [
  ["https://hono.dev/docs", "routing", "https://hono.dev/llms.txt", "https://hono.dev/llms-full.txt"],
  ["https://zod.dev", "refinements", "https://zod.dev/llms.txt", undefined],
];
const MD = fs.readFileSync(process.argv[3]!, "utf8").split("\n").filter(Boolean);
const DEEP: Array<[string, string, string | undefined, string]> = [
  ["https://zod.dev", "refinements", "https://zod.dev/llms.txt", "https://zod.dev"],
  ["https://nextjs.org/docs", "caching", "https://nextjs.org/llms.txt", "https://nextjs.org/docs"],
  ["https://react.dev", "useEffect", "https://react.dev/llms.txt", "https://react.dev"],
  ["https://www.prisma.io/docs", "getting started", "https://www.prisma.io/docs/llms.txt", "https://www.prisma.io/docs"],
  ["https://orm.drizzle.team/docs", "overview", "https://orm.drizzle.team/llms.txt", "https://orm.drizzle.team/docs"],
  ["https://requests.readthedocs.io/en/latest/", "contributing", undefined, "https://requests.readthedocs.io/en/latest/"],
];

const out: Record<string, unknown> = {};
out.docs = [];
for (const [docsUrl, llms, full] of DOCS) {
  const r = await fetchDocs(docsUrl, llms, full);
  (out.docs as unknown[]).push({ docsUrl, llmsTxtUrl: llms ?? null, llmsFullTxtUrl: full ?? null, topic: null, ...shape(r) });
}
for (const [docsUrl, topic, llms, full] of TOPIC_DOCS) {
  const r = await fetchDocs(docsUrl, llms, full, topic);
  (out.docs as unknown[]).push({ docsUrl, llmsTxtUrl: llms ?? null, llmsFullTxtUrl: full ?? null, topic, ...shape(r) });
}
out.github = [];
for (const [url, p] of [["https://github.com/colinhacks/zod", "README.md"], ["https://github.com/vercel/next.js", "UPGRADING.md"]] as const) {
  const r = await fetchGitHubContent(url, p, true);
  (out.github as unknown[]).push({ url, path: p, result: r === null ? null : { url: r.url, sourceType: r.sourceType, content: digest(r.content), hasHash: r.contentHash !== undefined } });
}
out.releases = [];
for (const url of ["https://github.com/vitejs/vite", "https://github.com/vercel/next.js", "https://github.com/react/react"]) {
  const r = await fetchGitHubReleases(url);
  (out.releases as unknown[]).push({ url, text: r === null ? null : r.isWellFormed() ? r : r.toWellFormed() });
}
const pagesOf = async (urls: string[], max: number) => (await fetchMultiplePages(urls, max)).map((p) => ({ url: p.url, content: digest(p.content) }));
out.pages = {
  urls: MD,
  all: await pagesOf(MD, MD.length),
  firstFive: await pagesOf(MD, 5),
  assembled: digest(assemblePages(await fetchMultiplePages(MD.slice(0, 4), 4))),
};
out.first = [];
for (const url of MD.slice(0, 3)) {
  const r = await fetchFirstSuccessful([url]);
  const tooShort = await fetchFirstSuccessful([url], 10_000_000);
  (out.first as unknown[]).push({ url, result: r === null ? null : { url: r.url, sourceType: r.sourceType, content: digest(r.content) }, tooShort: tooShort === null });
}
out.deep = [];
for (const [docsUrl, topic, llms, url] of DEEP) {
  const initial = await fetchDocs(docsUrl, llms);
  const t0 = Date.now();
  const r = await deepFetchForTopic(initial, topic, url);
  (out.deep as unknown[]).push({ docsUrl, llmsTxtUrl: llms ?? null, topic, ms: Date.now() - t0, initial: shape(initial), result: { url: r.url, sourceType: r.sourceType, content: digest(r.content), hasHash: r.contentHash !== undefined } });
}
fs.writeFileSync(process.argv[2]!, JSON.stringify(out, null, 1) + "\n");
console.log(JSON.stringify({ docs: (out.docs as unknown[]).length, deep: (out.deep as unknown[]).length }));
