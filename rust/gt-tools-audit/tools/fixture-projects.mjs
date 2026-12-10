// The fixture projects of the oracle test: authored edge cases, one project per range of audit patterns, and copies
// of real code. buildTree returns Map<path under projects/, text | Buffer | {link}>.
import { snippetsA } from "../../gt-sources/tools/audit-snippets-a.mjs";
import { snippetsB } from "../../gt-sources/tools/audit-snippets-b.mjs";
import { realProjects, setRepo } from "./fixture-real.mjs";
import { scanProjects } from "./fixture-scan.mjs";

const TS_ISSUE = "console.log(1);\n";
const authored = { ...snippetsA, ...snippetsB };

/** One project per 190 site files, so each fits the 200-file cap of maxFiles. */
export const SITE_GROUPS = ["sites-a", "sites-b"];

function sites(tree) {
  const pad = (k) => String(k).padStart(3, "0");
  const found = [];
  Object.keys(authored).map(Number).sort((a, b) => a - b).forEach((k) => {
    const a = authored[k];
    for (const kind of ["hit", "miss"]) {
      (a[kind] ?? []).forEach((b, i) => {
        const [lines, , path] = Array.isArray(b[0]) ? [b[0], b[1], b[2]] : [b, 0, undefined];
        found.push(["p" + pad(k) + "-" + kind + i + "/" + (path ?? a.paths?.[kind] ?? "src/app/t.tsx"), lines.join("\n") + "\n"]);
      });
    }
  });
  found.forEach(([path, text], n) => tree.set(SITE_GROUPS[Math.floor(n / 190)] + "/" + path, text));
}

function edges(tree) {
  const put = (path, text = TS_ISSUE) => tree.set(path, text);
  // readdir order: bytes, so B before a before é; extensions are case-sensitive; a dot-file has no extension
  for (const name of ["B.ts", "a.ts", "é.ts", "Z.js", "_x.ts", "10.ts", "9.ts", "ä.py", "x.TS", ".hidden.ts", "noext", "a.d.ts", "b.test.ts", "c.spec.tsx", "d.stories.jsx"]) put("order/" + name);
  put("order/ä.py", 'print("x")\n');
  for (const dir of ["z", "A", "a-dir", "B-dir", "é-dir"]) put("order/" + dir + "/inner.ts");
  put("order/__tests__/in-tests.ts");
  for (const dir of ["node_modules", "dist", "build", ".next", ".turbo", "coverage", ".cache", "out", ".vercel", "storybook-static", "__pycache__", ".venv", "venv", "env", ".ipynb_checkpoints", ".git", "kept"]) put("skipdirs/" + dir + "/x.ts");
  put("skipdirs/top.ts");
  let dir = "deep";
  for (let d = 0; d <= 8; d++) { put(dir + "/l" + d + ".ts"); dir += "/d" + (d + 1); }
  for (let i = 0; i < 30; i++) put("many/" + (i % 3 ? "sub" + (i % 3) + "/" : "") + "f" + String(i).padStart(2, "0") + ".ts");
  for (let i = 0; i < 12; i++) put("overflow/f" + String(i).padStart(2, "0") + ".ts");
  put("overflow/f12.ts", TS_ISSUE.repeat(4));
  put("clean/index.ts", "export const a = 1;\n");
  put("clean/style.css", "a { color: red; }\n");
  put("empty/README.md", "# nothing to scan\n");
  put("comments/a.ts", ["// console.log(1);", "  // console.log(2);", "# console.log(3)", "/* console.log(4);", "console.log(5);", "*/", "const s = \"/*\"; console.log(6);", "const g = '**/*.ts'; console.log(7);", "/* one */ console.log(8);", "console.log(9); // tail", "" ].join("\n"));
  tree.set("comments/b.py", "# print('x')\nprint('y')\n\"\"\"\nprint('z')\n\"\"\"\n");
  put("linked/real.ts");
  put("linked/real-dir/inner.ts");
  tree.set("linked/link-file.ts", { link: "real.ts" });
  tree.set("linked/link-dir", { link: "real-dir" });
  tree.set("linked/evil", { link: "/etc" });
  tree.set("evil-link", { link: "/etc" });
  put("encoding/bom.ts", "﻿" + TS_ISSUE);
  put("encoding/crlf.ts", "const a = 1;\r\nconsole.log(1);\r\n\r\n");
  put("encoding/astral.ts", "const s = '\u{1F600}中文'; console.log(1);\n// \u{1F600}\nconst t = 'ü'; console.log(2);\n");
  tree.set("encoding/invalid.ts", Buffer.concat([Buffer.from("const a = '"), Buffer.from([0xff, 0xfe, 0xc3, 0x28]), Buffer.from("'; console.log(1);\n")]));
  put("encoding/empty.ts", "");
  put("encoding/one-line.ts", "console.log(1);");
  put("app-cwd/package.json", JSON.stringify({ name: "app-cwd", dependencies: { react: "^19.0.0", zod: "^4.0.0" } }, null, 2) + "\n");
  put("app-cwd/src/main.ts", "export function main() {\n  console.log('hi');\n}\n");
  put("styles/a.css", ".hero { height: 100vh; }\n@font-face {\n}\n");
  put("styles/a.html", '<html>\n<img src="/a.png">\n<script src="/a.js"></script>\n</html>\n');
}

function notebooks(tree) {
  const nb = (cells, meta) => JSON.stringify({ nbformat: 4, nbformat_minor: 5, metadata: meta ?? { kernelspec: { language: "python", name: "python3" } }, cells }, null, 1) + "\n";
  const code = (src) => ({ cell_type: "code", source: src, outputs: [], execution_count: null, metadata: {} });
  const md = (src) => ({ cell_type: "markdown", source: src, metadata: {} });
  tree.set("nb/ok.ipynb", nb([md(["# t\n"]), code(["import os\n", "print('a')\n", "%matplotlib inline\n", "!pip install x\n", "eval(input())\n"]), code("x = 1\nprint(x)\r\nprint(2)"), code([])]));
  tree.set("nb/r-kernel.ipynb", nb([code(["print('a')\n"])], { kernelspec: { language: "R" } }));
  tree.set("nb/malformed.ipynb", "{ not json");
  tree.set("nb/not-a-notebook.ipynb", "[1,2]");
  tree.set("nb/v3.ipynb", JSON.stringify({ nbformat: 3, metadata: {}, worksheets: [{ cells: [{ cell_type: "code", input: ["print('v3')"] }] }] }));
  tree.set("nb/empty.ipynb", nb([]));
  tree.set("nb/sub/inner.ipynb", nb([code(["print('inner')\n"])]));
  tree.set("nb/plain.py", "print('plain')\n");
}

export function buildTree(repo) {
  setRepo(repo);
  const tree = new Map();
  sites(tree);
  edges(tree);
  notebooks(tree);
  realProjects(tree);
  scanProjects(tree);
  return tree;
}
