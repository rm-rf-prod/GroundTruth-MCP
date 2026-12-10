// Answers every module case with the original, in one child process with the hermetic env of call-original.mjs:
// prints the JSON of [{name, fn, input, output}]. A call the original throws on is answered {"error": "throws"}.
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { MODULE_CASES } from "./module-inputs.mjs";

const RUST = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const { renderCodeSearch } = await import(join(RUST, "original/tools/examples-render.js"));
const functions = { render_code_search: renderCodeSearch };
const answered = MODULE_CASES.map((c) => {
  let output;
  try { output = functions[c.fn](c.input); } catch { output = { error: "throws" }; }
  return { name: c.name, fn: c.fn, input: c.input, output };
});
process.stdout.write(JSON.stringify(answered));
process.exit(0);
