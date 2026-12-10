<p align="center">
  <img src="./assets/hero.png" alt="GroundTruth MCP server: live library documentation, best practices and code audits for MCP clients" width="100%" />
</p>

# GroundTruth: MCP server for live library documentation, best practices and code audits

<p align="center">
  <a href="https://www.npmjs.com/package/@groundtruth-mcp/gt-mcp"><img src="https://img.shields.io/npm/v/@groundtruth-mcp/gt-mcp?color=00d4aa&label=npm" alt="npm version" /></a>
  <a href="https://github.com/rm-rf-prod/GroundTruth-MCP/actions/workflows/ci.yml"><img src="https://github.com/rm-rf-prod/GroundTruth-MCP/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-ELv2-orange" alt="Elastic License 2.0" /></a>
  <img src="https://img.shields.io/badge/libraries-795%2B-teal" alt="795+ curated libraries" />
  <img src="https://img.shields.io/badge/audit_patterns-107%2B-red" alt="107+ audit patterns" />
  <img src="https://img.shields.io/badge/tests-2139-brightgreen" alt="2139 tests" />
  <img src="https://img.shields.io/badge/tools-14-blue" alt="14 tools" />
  <img src="https://img.shields.io/badge/node-26.x-green" alt="Node 26" />
</p>

GroundTruth is a self-hosted MCP (Model Context Protocol) server for live library documentation, best practices and code audits. It works with Claude Code, Cursor, VS Code, Claude Desktop, Windsurf and any other MCP client, and it also runs as a command-line tool. It fetches a library's own documentation when you ask, checks that the answer covers your question, and audits your source against 107+ patterns. Use it as a Context7 alternative that runs on your machine: it needs no account or API key and has no rate limit of its own. The server is a native Rust binary with a Node.js fallback, started by one `npx` command.

Tools that answer from remembered documentation write outdated code. They wrap components in `forwardRef` after React 19 made `ref` a regular prop, call `cookies()` synchronously after Next.js made it async, and emit `@tailwind` directives that Tailwind v4 replaced with `@import "tailwindcss"`. GroundTruth reads `llms.txt`, the docs site as Markdown or the GitHub repository at request time, ranks the sections that answer the question and reports a miss when no source covers the topic.

## Install

Requires Node.js 26 (`engines` is `26.x`; CI also tests Node 24). Node runs the launcher, and on platforms without a prebuilt binary it runs the server too.

Claude Code:

```bash
claude mcp add gt -- npx -y @groundtruth-mcp/gt-mcp@latest
```

Cursor, Claude Desktop, Windsurf and other clients with an `mcpServers` block (`.cursor/mcp.json`, `claude_desktop_config.json`, `~/.codeium/windsurf/mcp_config.json`):

```json
{
  "mcpServers": {
    "gt": {
      "command": "npx",
      "args": ["-y", "@groundtruth-mcp/gt-mcp@latest"]
    }
  }
}
```

VS Code (`.vscode/mcp.json`):

```json
{
  "servers": {
    "gt": {
      "type": "stdio",
      "command": "npx",
      "args": ["-y", "@groundtruth-mcp/gt-mcp@latest"]
    }
  }
}
```

Any other MCP client: run `npx -y @groundtruth-mcp/gt-mcp@latest` as a stdio server. For the command line, install it globally and call the tools directly:

```bash
npm install -g @groundtruth-mcp/gt-mcp
gt-mcp bp nextjs caching
```

`@latest` picks up new releases on the next session start. When a newer version exists, tool responses carry a one-line notice (`GT_NO_UPDATE_CHECK=1` turns it off). Configuration is optional and uses `GT_*` environment variables such as `GT_CACHE_DIR`, `GT_TOKEN_LIMIT` and `GT_LOG_LEVEL`; `gt-mcp --help` lists them all.

Optional: set `GT_GITHUB_TOKEN` (no extra scopes) to raise the GitHub limit from 60 to 5,000 requests per hour and to enable code search in `gt_examples`. With Claude Code: `claude mcp add gt -e GT_GITHUB_TOKEN=ghp_yourtoken -- npx -y @groundtruth-mcp/gt-mcp@latest`.

## Tools

Fourteen tools, each also a CLI command (`gt-mcp <command>`).

| Tool | CLI | What it does |
|---|---|---|
| `gt_dispatch` | `ask` | Routes a plain request such as "use gt for drizzle migrations" to the right tool |
| `gt_resolve_library` | `resolve` | Finds a library by name in the registry, then in npm, PyPI, crates.io, Go modules and GitHub |
| `gt_get_docs` | `docs` | Live documentation for one topic; also accepts a docs URL |
| `gt_best_practices` | `bp` | Patterns, anti-patterns and configuration guidance for a library |
| `gt_auto_scan` | `scan` | Reads your dependency manifests and fetches best practices for each dependency |
| `gt_search` | `search` | Any topic without a library: OWASP, MDN, web.dev, W3C, Google APIs and more |
| `gt_audit` | `audit` | Scans source files and Jupyter notebooks, reports issues at `file:line` with a link to the fix |
| `gt_changelog` | `changelog` | Release notes before you upgrade |
| `gt_compat` | `compat` | Browser and runtime support from MDN browser-compat-data and caniuse |
| `gt_compare` | `compare` | Two or three libraries side by side |
| `gt_examples` | `examples` | Real-world code from GitHub |
| `gt_migration` | `migrate` | Migration guides and breaking changes between versions |
| `gt_batch_resolve` | `batch` | Resolves up to 20 libraries in one call |
| `gt_snippets` | `snippets` | Ranked code snippets per library and version, cached on disk |

The server also exposes 2 MCP resources (`library-registry`, `library-docs`) and 8 prompts (`audit-my-project`, `upgrade-check`, `best-practices-scan`, `compare-libraries`, `security-check`, `migration-guide`, `find-examples`, `dependency-audit`).

You do not need the tool names. Ask in plain language ("use gt for nextjs", "gt audit", "use gt to check WCAG focus indicators") and `gt_dispatch` picks the tool.

On the command line, `gt-mcp tools` lists every command, `gt-mcp help <command>` shows its flags, `gt-mcp call <tool> '<json>'` calls any tool, and `--json` prints the full result. Exit codes: 0 ok, 1 tool error, 2 usage error.

<p align="center">
  <img src="./assets/cli.png" alt="Terminal output of gt-mcp docs react useEffect: answer header, an excerpt and the Evidence footer" width="100%" />
</p>

## Coverage

<p align="center">
  <img src="./assets/coverage.png" alt="Coverage: libraries per language ecosystem, audit rules per category and severity, manifests, file types, prompts, resources and resolution fallbacks" width="100%" />
</p>

Coverage is 795+ libraries in 21 ecosystems, plus fallbacks for any package outside the registry. Every number below is counted from the source tree.

| What | Covered | Source |
|---|---|---|
| Libraries | 795+ libraries in 21 ecosystems; 318 publish an `llms.txt`, 760 list curated best-practice pages | `src/sources/registry.ts` |
| Name resolution | Registry first, then npm and PyPI, then crates.io and Go modules, then npm and GitHub search | `src/services/resolve/` |
| Audit rules | 107+ patterns in 18 categories (13 critical, 38 high, 41 medium, 15 low) | `src/sources/audit-patterns.ts` |
| Audited files | `.ts` `.tsx` `.js` `.jsx` `.css` `.scss` `.html` `.mjs` `.py` `.vue` `.svelte` `.ipynb` | `src/tools/audit-scan.ts` |
| Dependency manifests | 13 files, from `package.json` and `Cargo.toml` to `pubspec.yaml`, plus notebooks | `src/utils/deps/manifest.ts` |
| Search topics | 146 curated topics from 44 hosts | `src/sources/topic-urls.ts` |
| MCP surface | 14 tools, 8 prompts, 2 resources | `src/server/` |

The 18 audit categories are `python`, `security`, `accessibility`, `mobile`, `layout`, `nextjs`, `performance`, `react`, `typescript`, `node`, `css`, `angular`, `api`, `i18n`, `seo`, `svelte`, `testing` and `vue`. Pass them to `gt_audit` as `categories`, or use `["all"]`. In a notebook the audit reads code cells only and reports `analysis.ipynb:cell_2:line_5`.

To add a library, open a pull request against the registry with `id`, `name`, `docsUrl` and, if the project publishes one, `llmsTxtUrl`.

## How it works

<p align="center">
  <img src="./assets/architecture.png" alt="Request flow from MCP client through tools, resolve, cache and fetch chain, then sanitize, BM25 ranking and the evidence gate, back to the client" width="100%" />
</p>

The fetch layer tries sources in order and the first useful one wins: `llms.txt` or `llms-full.txt`, the docs page as Markdown through `Accept: text/markdown`, the HTML page converted to Markdown, GitHub, and the Jina reader as a fallback that starts after 1.5 s or after a direct fetch fails. A prompt-injection filter and an SSRF guard clean the content, then BM25 ranks its sections against the topic and fills the token budget.

The evidence gate then counts how many of your topic's terms appear in the content, how often, and whether they show up in a heading or a code block. Link targets and URL query strings do not count, so a 404 page whose navigation contains your topic does not pass. Weak coverage triggers a second, topic-targeted fetch. Zero coverage returns an explicit miss with the sources checked and what to try next. Every successful answer ends with an `## Evidence` footer listing source URLs, fetch date and topic coverage. The check is synonym-aware: an `rls` query is satisfied by a page that says "row level security".

## Performance

<p align="center">
  <img src="./assets/performance.png" alt="Bar chart of Node.js implementation against native binary timings for eight CLI commands, from 27x faster for tools and search to 1.1x for compat" width="100%" />
</p>

The native binary does not wait for Node.js to start and load JavaScript. The table compares both implementations on one machine: medians of repeated runs against an offline cache, so no network is involved. Your numbers will differ with the hardware.

| Command | Node.js | Native | Faster |
|---|---|---|---|
| `tools` | 199.7 ms | 7.4 ms | 27x faster |
| `search` | 188.8 ms | 6.9 ms | 27x faster |
| `resolve` | 182.6 ms | 14.7 ms | 12x faster |
| `scan` (TypeScript project) | 185.1 ms | 30.6 ms | 6.0x faster |
| `audit` | 254.5 ms | 50 ms | 5.1x faster |
| `docs` | 201.2 ms | 46.8 ms | 4.3x faster |
| `migrate` | 727.7 ms | 467.1 ms | 1.6x faster |
| `compat` | 2,264 ms | 2,013 ms | 1.1x faster |

One CLI call starts a process in 155-200 ms with the Node.js implementation and 4-7 ms with the native binary, and about 35 ms through the npm launcher. A client that runs the binary directly skips the launcher. `compat` waits on the network layer in both implementations, so its gap is small. Live calls depend on how fast the documentation sites answer.

## Platforms and the native binary

`npx` and the global `gt-mcp` command start `bin/gt-mcp.js`, a small Node.js launcher. It runs the native Rust binary for your platform from the package's `native/` folder and passes arguments, stdin, stdout, stderr, signals and the exit code through.

| Platform | Runs |
|---|---|
| Linux x64 and arm64 (glibc 2.17 or newer) | Native binary |
| macOS arm64 and x64 | Native binary |
| Windows x64 | Native binary; a release without a Windows build runs the Node.js implementation |
| Alpine and other musl systems, any other platform, or `GT_RUNTIME=node` | Node.js implementation in `dist/` |

The Node.js implementation has the same 14 tools, the same CLI and the same output. It also takes over when the binary cannot start. A client can also run the binary directly from `native/<platform>-<arch>/` inside the installed package, which skips the launcher.

406 recorded CLI and stdio cases and 26 HTTP cases give byte-identical output against the Node.js implementation. The few intentional differences, such as HTTP timeouts and a JSON nesting limit, are listed in [`rust/BREAKS.md`](./rust/BREAKS.md).

## HTTP and Docker

Set `GT_HTTP_PORT` and GroundTruth serves Streamable HTTP on `/mcp` instead of stdio, with `/health` and `/metrics`. It speaks MCP spec 2026-07-28 and still serves 2025-era clients. It binds `127.0.0.1` by default; with `GT_AUTH_TOKEN` set, every path needs `Authorization: Bearer <token>`.

```bash
GT_HTTP_PORT=3100 npx -y @groundtruth-mcp/gt-mcp@latest

docker build -t gt-mcp .
export GT_AUTH_TOKEN="$(openssl rand -hex 32)"
docker run -d --name gt -p 127.0.0.1:3100:3100 -e GT_AUTH_TOKEN gt-mcp
claude mcp add --transport http gt http://localhost:3100/mcp --header "Authorization: Bearer $GT_AUTH_TOKEN"
```

The Docker image copies the static native binary into plain Alpine, with no Node.js. It runs as the unprivileged `gt` user and binds `0.0.0.0` inside the container, so it refuses to start without `GT_AUTH_TOKEN`. Behind a reverse proxy, terminate TLS there and add the public hostname to `GT_HTTP_ALLOWED_HOSTS`, or requests carrying it get 403. An authenticated caller can run `gt_audit` and `gt_auto_scan` on any directory the process can read, so mount nothing you would not want read.

## Security

GroundTruth fetches untrusted web content, so the fetch path is hardened. The SSRF guard blocks private, loopback, link-local and ULA ranges, including on redirects. The prompt-injection sanitizer strips zero-width and bidi characters and redacts matching spans; it is best-effort, so treat fetched documentation as untrusted input. Tokens never leave their origin, audit patterns are ReDoS-safe, and the disk cache holds only fetched documentation under hashed keys. Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/rm-rf-prod/GroundTruth-MCP/security/advisories/new). Scope and threat model are in [SECURITY.md](./SECURITY.md).

## GroundTruth and Context7

Both are MCP servers for library documentation. GroundTruth runs on your machine over stdio or HTTP you host; Context7 uses a hosted backend with a local MCP client.

| | GroundTruth | Context7 |
|---|---|---|
| Answers come from | Official sources fetched at request time | Pre-indexed library documentation |
| Keys and limits | No API key, no rate limit of its own | Recommends an API key for higher rate limits |
| Answer check | Evidence gate; explicit miss when the topic is not covered | No |
| Tools | 14 specialized tools | 2 tools |
| Code audit | 107+ patterns, 18 categories, file:line, live fixes | No |
| Changelog, compat, compare, examples, migration | Yes | No |

## Upgrading

Release 9.0.0 runs the server as a native binary. Your MCP config, the `npx` command, the 14 tools, the CLI and the `GT_*` variables stay the same; `engines` is now `26.x`, and the Docker image holds the binary and no Node.js. Coming from 7.x, version 8.0.0 made HTTP mode bind `127.0.0.1`, return 403 for a foreign `Host` or `Origin` (add yours to `GT_HTTP_ALLOWED_HOSTS`), and stop returning `structuredContent` from prose tools. Every release is described in [CHANGELOG.md](./CHANGELOG.md).

## Development

```bash
pnpm install
pnpm typecheck
pnpm test        # 2139 tests across 283 files
pnpm build
```

The native binary needs Rust 1.97 or newer. Its version is a literal in `rust/gt-meta/src/lib.rs` that `npm version` keeps equal to `package.json`:

```bash
cargo build --release --manifest-path rust/app/Cargo.toml   # writes rust/app/target/release/gt-mcp
```

Each crate under `rust/` is standalone, so tests run per crate. A change in `rust/` either keeps the output of the Node.js implementation or adds its difference to [`rust/BREAKS.md`](./rust/BREAKS.md); design decisions are in [`rust/DECISIONS.md`](./rust/DECISIONS.md). The launcher is [`bin/gt-mcp.js`](./bin/gt-mcp.js), the Node.js implementation is in [`src/`](./src/), and `node scripts/images/render.mjs` regenerates the images in `assets/`. Issues and requests: [github.com/rm-rf-prod/GroundTruth-MCP/issues](https://github.com/rm-rf-prod/GroundTruth-MCP/issues).

## License

[Elastic License 2.0](./LICENSE). Free to use, self-host and build on; you cannot offer it as a managed service. Release history: [CHANGELOG.md](./CHANGELOG.md). Security policy: [SECURITY.md](./SECURITY.md).
