// Runs one original handler directly (no MCP server around it, so the structuredContent policy of guardToolHandler
// does not apply) and prints its whole result as one JSON line: node call-handler.mjs <tool> '<args json>'.
// The zod defaults the SDK fills before the handler runs are applied here the same way.
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const RUST = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const load = (file) => import(join(RUST, "original", file));
export const handlers = {};
const server = { registerTool: (name, config, cb) => { handlers[name] = { config, cb }; } };
(await load("tools/resolve.js")).registerResolveTool(server);
(await load("tools/search.js")).registerSearchTool(server);
(await load("tools/dispatch.js")).registerDispatchTool(server);
(await load("tools/snippets.js")).registerSnippetsTool(server);
(await load("tools/examples.js")).registerExamplesTool(server);

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  const [, , tool, argsJson] = process.argv;
  const { config, cb } = handlers[tool];
  const parsed = config.inputSchema.parse(JSON.parse(argsJson));
  process.stdout.write(JSON.stringify(await cb(parsed, {})) + "\n");
  process.exit(0);
}
