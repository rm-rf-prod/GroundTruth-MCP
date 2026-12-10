// The fixture projects of the oracle test: lockfiles that pin a version of a registry library, so gt_get_docs takes
// its version-pinned path. Keys are paths below tests/fixtures/projects/; a value is file text.
const npmLock = (deps) => JSON.stringify({ name: "app", lockfileVersion: 3, packages: { "": { name: "app" }, ...Object.fromEntries(Object.entries(deps).map(([n, v]) => ["node_modules/" + n, { version: v }])) } }, null, 2) + "\n";

export function buildTree() {
  const tree = new Map();
  tree.set("lock-npm/package-lock.json", npmLock({ react: "18.2.0", next: "15.1.0", zod: "3.24.1", hono: "4.6.0", prisma: "6.0.1", "drizzle-orm": "0.38.0" }));
  tree.set("lock-pnpm/pnpm-lock.yaml", "lockfileVersion: '9.0'\npackages:\n  /react@18.3.1:\n    resolution: {integrity: sha512-x}\n  /next@14.2.5:\n    resolution: {integrity: sha512-y}\n");
  tree.set("lock-poetry/poetry.lock", '[[package]]\nname = "fastapi"\nversion = "0.115.0"\n\n[[package]]\nname = "requests"\nversion = "2.32.3"\n');
  tree.set("lock-none/readme.txt", "no lockfile here\n");
  tree.set("lock-bad/package-lock.json", "{ not json");
  tree.set("cwd/readme.txt", "working directory of the gt_dispatch cases that route to a project tool\n");
  return tree;
}
