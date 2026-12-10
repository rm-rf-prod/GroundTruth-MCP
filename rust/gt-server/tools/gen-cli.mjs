// Differential data for the CLI parsers: util.parseArgs on a battery of argv lists and V8's JSON.parse messages.
import { parseArgs } from "node:util";
import { dump, testDataDir } from "./gen-lib.mjs";

const configs = {
  tools: { options: { json: { type: "boolean" } }, allowPositionals: false },
  call: { options: { json: { type: "boolean" } }, allowPositionals: true },
  tool: {
    options: {
      json: { type: "boolean" },
      help: { type: "boolean", short: "h" },
      "library-id": { type: "string" },
      topic: { type: "string" },
      libraries: { type: "string", multiple: true },
      "force-refresh": { type: "boolean" },
    },
    allowPositionals: true,
    allowNegative: true,
  },
};

const words = [
  "--json", "--help", "-h", "-hh", "-hx", "-x", "-", "--", "--=", "--=x", "---x", "--no-json", "--no-help", "--no-library-id", "--no-bogus",
  "--library-id", "--library-id=react", "--library-id=", "--library-id=-x", "--topic", "--topic=a=b", "--libraries", "--libraries=a,b", "--libraries=x",
  "--force-refresh", "--force-refresh=1", "--json=true", "--bogus", "--bogus=1", "-h=1", "-hjson", "-j", "react", "useEffect", "-5", "a b", "", "--Topic",
  "--library-id --x", "-library-id", "--__proto__", "--constructor", "--toString=1",
];
let seed = 12345;
const rnd = (n) => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), seed % n);
const cases = [];
for (const [cfg, c] of Object.entries(configs)) {
  const argvs = [[]];
  for (const w of words) argvs.push([w]);
  for (let i = 0; i < 700; i++) argvs.push(Array.from({ length: 1 + rnd(4) }, () => words[rnd(words.length)]));
  for (const argv of argvs) {
    let out;
    try {
      const r = parseArgs({ args: argv, ...c, strict: true });
      out = { ok: true, values: { ...r.values }, positionals: r.positionals };
    } catch (e) {
      out = { ok: false, error: e.message, code: e.code };
    }
    cases.push({ cfg, argv, ...out });
  }
}
dump(testDataDir, "parse-args", cases);

const valid = ['{"a":1,"b":[1,2,{"c":"d"}],"e":null}', '[1,2,3]', '"str"', '{"libraryName":"drizzle"}', 'true', '-12.5e+3'];
const bad = new Set(["{bad",""," ","x","nul","tru","{'a':1}","{\"a\":1,}","[1,]","{\"a\" 1}","{\"a\":}","{a:1}","01","1.","-","1e","--1","\"\\x\"","\"a\nb","{\"a\":1}}","[1 2]","{\"a\":1 \"b\":2}","undefined","NaN","{\"a\":\"x","\"\\ud800","\u0000","{\"a\":tru}","{,}","[,]","}","]",":","a","\"","'","{\"a\":1}x","1 2","{\"a\"","{\"a\":","[","[1","[1,","\"abc","tab\t","\"tab\t\"","{\"\\u12\":1}","123abc","-x","+1",".5","0x10","Infinity","{'","{\"","{\"a\":1,","{\"a\":1,\"","[1,2","nullx","truefalse","{\n\"a\" : \n}","{\"a\":[1,2}","[{]","[}","﻿{}","{\"a\":\"\\q\"}","[1,2,3]]","é","{\"é\":1,}","[\"日本語\" 1]","xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]);
for (const v of valid) for (let i = 0; i < v.length; i++) { bad.add(v.slice(0, i)); const ch = ["x", "}", "]", ",", ":", '"', "\\", "\n"]; for (const c of ch) { bad.add(v.slice(0, i) + c + v.slice(i + 1)); bad.add(v.slice(0, i) + c + v.slice(i)); } }
const jcases = [];
for (const s of bad) { try { JSON.parse(s); jcases.push({ s, ok: true }); } catch (e) { jcases.push({ s, ok: false, error: e.message }); } }
dump(testDataDir, "v8-json", jcases);
