// Copies of real code from the original (src/, scripts/) as audit projects.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

let repo = "";
export function setRepo(root) { repo = root; }

function copy(tree, project, dir, keep) {
  for (const name of readdirSync(join(repo, dir)).sort()) {
    if (!keep(name)) continue;
    try {
      tree.set(project + "/" + name, readFileSync(join(repo, dir, name)));
    } catch { /* a directory */ }
  }
}

export function realProjects(tree) {
  copy(tree, "real-cli", "src/cli", () => true);
  copy(tree, "real-utils", "src/utils", (n) => n.endsWith(".ts") && !n.includes("sanitize") && !n.includes("html-to-md"));
  copy(tree, "real-tools", "src/tools", (n) => /^(audit|auto-scan)/.test(n));
  copy(tree, "real-scripts", "scripts", (n) => n.endsWith(".mjs"));
  tree.set("real-scripts/postinstall.mjs", readFileSync(join(repo, "postinstall.mjs")));
}
