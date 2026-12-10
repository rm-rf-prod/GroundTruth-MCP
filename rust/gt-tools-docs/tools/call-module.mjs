// Runs the module cases (module-inputs.mjs) against the original modules and prints
// [{name, fn, input, output: {ok} | {error}}] as one JSON document.
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { moduleInputs } from "./module-inputs.mjs";

const RUST = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const load = (file) => import(join(RUST, "original", file));
const [format, report, snipResolve, bp, dresolve, drep, render] = await Promise.all([
  "tools/resolve-format.js", "tools/snippets-report.js", "tools/snippets-resolve.js", "tools/best-practices-report.js",
  "tools/docs-resolve.js", "tools/docs-report.js", "utils/evidence/render.js",
].map(load));

const brief = (e) => (e ? { id: e.id, name: e.name, docsUrl: e.docsUrl, llmsTxtUrl: e.llmsTxtUrl, llmsFullTxtUrl: e.llmsFullTxtUrl, githubUrl: e.githubUrl } : null);
const fns = {
  format_results: (i) => format.formatResults(i),
  safe_match: (i) => format.safeMatch(i),
  render_no_index: (i) => report.renderNoIndex(i),
  render_no_topic_match: (i) => report.renderNoTopicMatch(i),
  render_snippet_result: (i) => report.renderSnippetResult(i),
  resolve_library_entry: (i) => brief(snipResolve.resolveLibraryEntry(i)),
  resolve_snippet_target: (i) => snipResolve.resolveSnippetTarget(i),
  render_best_practices: (i) => bp.renderBestPractices(i),
  is_valid_package_name: (i) => dresolve.isValidPackageName(i),
  resolve_library_from_id: (i) => brief(dresolve.resolveLibraryFromId(i)),
  resolve_docs_target: async (i) => dresolve.resolveDocsTarget(i.libraryId, i.entryId === null ? null : dresolve.resolveLibraryFromId(i.entryId)),
  render_docs: (i) => drep.renderDocs(i),
  build_evidence_block: (i) => render.buildEvidenceBlock(i),
  weak_evidence_note: (i) => render.weakEvidenceNote(i),
};

const cases = [];
for (const c of await moduleInputs()) {
  let output;
  try { output = { ok: await fns[c.fn](structuredClone(c.input)) }; } catch (e) { output = { error: String(e && e.message) }; }
  cases.push({ name: c.name, fn: c.fn, input: c.input, output });
}
process.stdout.write(JSON.stringify(cases));
