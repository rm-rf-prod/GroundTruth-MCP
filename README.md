<p align="center">
  <img src="./assets/hero.png" alt="GroundTruth: live, official documentation and code audits for AI coding agents, drawn from llms.txt, docs sites, GitHub, npm, PyPI, MDN and OWASP" width="100%" />
</p>

<h3 align="center">Current, official documentation for coding agents, fetched when they ask.</h3>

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

GroundTruth is a self-hosted MCP server and command-line tool. Models write code from what they were trained on, so they still wrap components in `forwardRef` after React 19 made `ref` a regular prop, call `cookies()` synchronously after Next.js made it async, and emit `@tailwind` directives that Tailwind v4 replaced with `@import "tailwindcss"`. GroundTruth gives the agent the library's own documentation at request time: it reads `llms.txt`, the docs site as markdown, or the GitHub repository, ranks the sections that answer the question, and checks that the answer covers the topic before returning it. It also audits your source with 107+ patterns and links every finding to the current fix. It runs on your machine as a native binary, started by a small Node.js launcher. No account, no API key, no rate limit of its own.

---

## Install (60 seconds)

Requires Node.js 26 (`engines` is `26.x`; CI also tests Node 24). Node runs the launcher, and on platforms without a prebuilt binary it runs the server too.

**Claude Code**

```bash
claude mcp add gt -- npx -y @groundtruth-mcp/gt-mcp@latest
```

**Cursor, Claude Desktop, Windsurf** and other clients that use an `mcpServers` block (`.cursor/mcp.json`, `claude_desktop_config.json`, `~/.codeium/windsurf/mcp_config.json`):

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

**VS Code** (`.vscode/mcp.json`):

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

Any other MCP client: run `npx -y @groundtruth-mcp/gt-mcp@latest` as a stdio server.

**Command line** (same tools, no MCP client needed):

```bash
npm install -g @groundtruth-mcp/gt-mcp
gt-mcp bp nextjs caching
```

`@latest` makes npx pick up new releases on the next session start. When a newer version exists, tool responses carry a one-line notice (`GT_NO_UPDATE_CHECK=1` turns the check off).

### Optional: GitHub token

GroundTruth reads READMEs, release notes, migration guides and code examples from GitHub. Without a token GitHub allows 60 requests per hour. A token with no extra scopes raises that to 5,000 and enables code search in `gt_examples`.

```bash
claude mcp add gt -e GT_GITHUB_TOKEN=ghp_yourtoken -- npx -y @groundtruth-mcp/gt-mcp@latest
```

In a JSON config, add `"env": { "GT_GITHUB_TOKEN": "ghp_yourtoken" }` next to `args`.

### Native binary

`npx` and the global `gt-mcp` command start `bin/gt-mcp.js`, a small Node.js launcher. It runs the native Rust binary for your platform from the package's `native/` folder and passes arguments, stdin, stdout, stderr, signals and the exit code through. The package ships binaries for:

- Linux x64 and arm64: need glibc 2.17 or newer (any mainstream distribution since 2014); Alpine and other musl-based systems run the Node.js implementation instead
- macOS arm64 and x64
- Windows x64

The Node.js implementation in `dist/` takes over when there is no binary for your platform, when the binary cannot start, or when you set `GT_RUNTIME=node`. It has the same 14 tools, the same CLI and the same output. Only the launcher reads `GT_RUNTIME`.

To skip the launcher, point your MCP client at the binary. After `npm install -g @groundtruth-mcp/gt-mcp` it is at `$(npm root -g)/@groundtruth-mcp/gt-mcp/native/<platform>-<arch>/gt-mcp` (`gt-mcp.exe` on Windows), for example `linux-x64`:

```json
{
  "mcpServers": {
    "gt": {
      "command": "/path/to/native/linux-x64/gt-mcp"
    }
  }
}
```

406 recorded CLI and stdio cases and 26 HTTP cases give byte-identical output against the Node.js implementation, and every ported module matches its recorded calls. The intentional differences are listed in [`rust/BREAKS.md`](./rust/BREAKS.md). The ones you can notice:

- The HTTP server closes a connection whose request headers take longer than 60 s, and answers 408 when a POST body takes longer than 300 s.
- A JSON-RPC message nested deeper than 128 levels is refused as invalid JSON.
- When several candidate docs pages load at once, a page that answers up to 50 ms after the first hit still wins if it ranks earlier.

---

## What you get

Fourteen tools. Each does one job, and each is also a CLI command.

| Tool | CLI | What it does |
|---|---|---|
| `gt_dispatch` | `ask` | Routes a plain request ("use gt for drizzle migrations") to the right tool and arguments |
| `gt_resolve_library` | `resolve` | Finds a library by name; falls back to npm, PyPI, crates.io and Go modules |
| `gt_get_docs` | `docs` | Live docs for one topic; also accepts a docs URL |
| `gt_best_practices` | `bp` | Patterns, anti-patterns and configuration guidance for a library |
| `gt_auto_scan` | `scan` | Reads your manifest and fetches best practices for each dependency |
| `gt_search` | `search` | Any topic without a library: OWASP, MDN, web.dev, W3C, AI provider docs, Google APIs |
| `gt_audit` | `audit` | Scans source files and Jupyter notebooks, reports issues at `file:line` (`file:cell_N:line_M` in notebooks) with links to the fix |
| `gt_changelog` | `changelog` | Release notes before you upgrade |
| `gt_compat` | `compat` | Browser and runtime support from MDN browser-compat-data and caniuse |
| `gt_compare` | `compare` | Two or three libraries side by side |
| `gt_examples` | `examples` | Real-world code from GitHub |
| `gt_migration` | `migrate` | Migration guides and breaking changes between versions |
| `gt_batch_resolve` | `batch` | Resolves up to 20 libraries in one call |
| `gt_snippets` | `snippets` | Ranked code snippets per library and version, cached on disk |

The server also exposes 2 MCP resources (`library-registry`, `library-docs`) and 8 prompts (`audit-my-project`, `upgrade-check`, `best-practices-scan`, `compare-libraries`, `security-check`, `migration-guide`, `find-examples`, `dependency-audit`).

You don't need the tool names. Ask in plain language:

```
use gt for nextjs
use gt for drizzle migrations
gt audit
use gt to check WCAG focus indicators
use gt for OpenTelemetry setup
find all issues and fix with gt
```

Or call tools directly:

```typescript
gt_resolve_library({ libraryName: "nestjs" })
gt_get_docs({ libraryId: "nestjs/nest", topic: "guards" })
gt_best_practices({ libraryId: "vercel/next.js", topic: "caching" })
gt_auto_scan({ projectPath: "." })
gt_search({ query: "OWASP SQL injection prevention" })
gt_audit({ projectPath: ".", categories: ["security", "accessibility"] })
gt_changelog({ libraryId: "vercel/next.js", version: "15" })
gt_compat({ feature: "CSS container queries", environments: ["safari"] })
gt_compare({ libraries: ["prisma", "drizzle-orm"], criteria: "TypeScript support" })
gt_examples({ library: "hono", pattern: "middleware" })
```

### `gt_audit`

Walks your project, runs 107+ patterns across 18 categories, reports each issue at `file:line`, then fetches the fix from the authoritative source.

It reads `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.css`, `.scss`, `.html`, `.py`, `.vue`, `.svelte` and `.ipynb` files. For a Python notebook it scans the code cells only, never the outputs, skips IPython magic and shell lines (`%matplotlib inline`, `!ls`), and reports `analysis.ipynb:cell_2:line_5`: the code cell (counting code cells only) and the line inside it. It reads notebooks up to 5 MB and skips notebooks for other kernels (R, Julia) and `.ipynb_checkpoints` folders.

```
gt_audit({ categories: ["all"] })                      // all 18 categories
gt_audit({ categories: ["security", "node"] })         // OWASP + Node.js
gt_audit({ categories: ["python", "security"] })       // Python OWASP scan
gt_audit({ categories: ["accessibility"] })            // WCAG AA
gt_audit({ categories: ["typescript", "react"] })      // type safety + React rules
```

| Category | What it checks |
|---|---|
| `security` | XSS, SQL injection, command injection, SSRF, path traversal, hardcoded credentials, CORS wildcard |
| `accessibility` | Missing alt text, onClick on div, icon-only buttons, inputs without labels, `outline: none` |
| `react` | forwardRef (React 19), useFormState renamed, index as key, conditional hooks |
| `nextjs` | Sync cookies/headers/params (Next.js 16), Tailwind v3 directives, missing metadata |
| `typescript` | `any` type, non-null assertions, `@ts-ignore`, floating Promises |
| `performance` | Missing lazy loading, useEffect data fetching, missing Suspense boundaries |
| `layout` | CLS-causing images, 100vh on mobile, missing font-display |
| `node` | console.log in production, sync fs ops, unhandled callbacks |
| `python` | SQL injection via f-string, eval/exec, subprocess shell=True, pickle.loads |
| Also | `mobile`, `css`, `vue`, `svelte`, `angular`, `testing`, `seo`, `i18n`, `api` |

Sample output:

```
## [CRITICAL] SQL built via template literal
Category: security | Severity: critical | Count: 2

Fix: db.query('SELECT * FROM users WHERE id = $1', [userId])

Files:
  - src/db/users.ts:47
  - src/api/search.ts:23

Live fix: OWASP SQL Injection Prevention Cheat Sheet
```

### `gt_auto_scan`

Point it at a project root. It reads the manifest and lockfile, works out which libraries you use and at which versions, and returns best practices for each, top libraries first. Default output is about 15K characters.

Reads `package.json`, `deno.json`, `requirements.txt`, `pyproject.toml`, `Cargo.toml`, `go.mod`, `pom.xml`, `build.gradle`, `build.gradle.kts`, `composer.json`, `Gemfile` and `pubspec.yaml`.

It also reads Python notebooks (`*.ipynb`) in the project root: the packages named on `%pip install`, `!pip install` and `%conda install` lines, plus imports of libraries the registry knows (first 20 notebooks only). Standard library imports such as `os` or `json` are not listed.

### `gt_search`

For anything that isn't one library.

| Area | Topics |
|---|---|
| Security | OWASP Top 10, SQL injection, XSS / CSP, CSRF, HSTS, CORS, JWT, OAuth 2.1, WebAuthn, SSRF, API security |
| Accessibility | WCAG 2.2, WAI-ARIA, keyboard navigation |
| Performance | Core Web Vitals, image optimization, web fonts, Speculation Rules |
| Web APIs | Fetch, Workers, WebSocket, WebRTC, IndexedDB, Web Crypto, Intersection Observer |
| CSS | Grid, Flexbox, Container Queries, View Transitions, Cascade Layers, :has(), Subgrid |
| AI providers | Claude, OpenAI, Gemini, Mistral, Cohere, Groq, LangChain, LlamaIndex |
| Google | Maps, Analytics, Ads, Cloud, Firebase, Vertex AI, YouTube, Gmail, Sheets |
| Infrastructure | Docker, Kubernetes, GitHub Actions, Terraform, Cloudflare Workers |

---

## CLI

<p align="center">
  <img src="./assets/cli.png" alt="Terminal running gt-mcp docs react useEffect: a log line with the tool name, duration and cache status, the answer header with its source and topic, the start of the useEffect reference, and an Evidence block with the fetch date, the source URL and topic coverage" width="100%" />
</p>

`gt-mcp <command>` runs the same 14 tools in-process and prints the answer. With no arguments, `gt-mcp` is the stdio MCP server.

```bash
gt-mcp docs react useEffect                  # live docs for one topic
gt-mcp bp nextjs caching                     # best practices
gt-mcp search "OWASP SSRF prevention"
gt-mcp audit .                               # audit the current project
gt-mcp scan .                                # best practices for every dependency
gt-mcp compat "CSS container queries"
gt-mcp ask "how do I paginate with drizzle"  # let gt_dispatch pick the tool
gt-mcp call gt_compare '{"libraries":["prisma","drizzle-orm"]}'
echo '{"libraryName":"drizzle"}' | gt-mcp call gt_resolve_library -
```

| Command | Does |
|---|---|
| `tools` | Lists every command, its tool and its arguments (`--json` for machine output) |
| `call <tool> [<json>\|-]` | Calls any tool with JSON arguments; `-` reads them from stdin |
| `help [command]` | Shows a command's flags, generated from the tool's input schema |
| `--json` | Prints the full `CallToolResult` as JSON instead of the text |

Exit codes: `0` ok, `1` tool error, `2` usage error. Logs stay quiet on stderr unless something goes wrong (`GT_LOG_LEVEL` defaults to `warn` for commands). The server flags still work: `--version`, `--health`, `--routing-table`, `--help`.

---

## Performance

<p align="center">
  <img src="./assets/performance.png" alt="Bar chart comparing the Node.js implementation with the native binary for one CLI call per command, offline cache: tools 200 to 7.4 ms (27x), search 189 to 6.9 ms (27x), resolve 183 to 14.7 ms (12x), scan of a TypeScript project 185 to 30.6 ms (6.0x), audit 255 to 50 ms (5.1x), docs 201 to 46.8 ms (4.3x), migrate 728 to 467 ms (1.6x), compat 2,264 to 2,013 ms (1.1x)" width="100%" />
</p>

The server is a native binary, so a call no longer waits for Node.js to start and load the JavaScript. The numbers compare the Node.js implementation with the native binary on one machine. They are medians of repeated runs against an offline cache, so no network is involved; your numbers will differ with the hardware. Live calls are still bound by how fast the docs sites answer.

One CLI call starts a process in 155-200 ms with the Node.js implementation and 4-7 ms with the native binary. Through the npm launcher it takes about 35 ms, of which about 29 ms is Node.js starting. A client that runs the binary directly skips the launcher.

One-shot commands:

| Command | Node.js | Native | Faster |
|---|---|---|---|
| `tools` | 199.7 ms | 7.4 ms | 27x |
| `search` | 188.8 ms | 6.9 ms | 27x |
| `batch` | 191.1 ms | 13.8 ms | 13.8x |
| `resolve` | 182.6 ms | 14.7 ms | 12.4x |
| `changelog` | 182.0 ms | 17.2 ms | 10.6x |
| `ask` | 188.2 ms | 19.4 ms | 9.7x |
| `snippets` | 226.4 ms | 23.7 ms | 9.6x |
| `compare` | 225.3 ms | 24.7 ms | 9.1x |
| `scan` of a TypeScript project | 185.1 ms | 30.6 ms | 6.0x |
| `bp` | 222.2 ms | 40.0 ms | 5.6x |
| `audit` | 254.5 ms | 50.0 ms | 5.1x |
| `docs` | 201.2 ms | 46.8 ms | 4.3x |
| `examples` | 271.1 ms | 100.8 ms | 2.7x |
| `migrate` | 727.7 ms | 467.1 ms | 1.6x |
| `compat` | 2,264 ms | 2,013 ms | 1.1x |

`compat` waits on the network layer in both implementations, so the gap is small.

Warm calls inside one MCP session, 40 calls:

| Tool | Node.js | Native | Faster |
|---|---|---|---|
| `gt_best_practices` | 4.07 ms | 1.92 ms | 2.1x |
| `gt_audit` | 11.34 ms | 5.30 ms | 2.1x |
| `gt_get_docs` | 6.33 ms | 3.40 ms | 1.9x |
| `gt_search` | 0.72 ms | 0.47 ms | 1.5x |
| `gt_resolve_library` | 0.46 ms | 0.34 ms | 1.4x |

Where the time goes in live calls: docs pages are requested as markdown, the reader service is only a fallback (it starts after 1.5 s or after a direct fetch fails), and cached pages are served stale-while-revalidate, so a page up to 7 days old is returned at once and refreshed in the background. The speed and token-size work of earlier releases is in the 8.0.0 notes in [CHANGELOG.md](./CHANGELOG.md).

---

## How it works

<p align="center">
  <img src="./assets/architecture.png" alt="Request flow: an MCP client or the gt-mcp CLI calls one of 14 tools; the library is resolved from the 795-entry registry or npm, PyPI, crates.io and Go modules; the cache is checked; the fetch chain tries llms.txt, markdown negotiation, HTML to markdown, GitHub docs and a reader fallback; content is sanitized, ranked with BM25, checked by the evidence gate and returned with sources. The server runs as a native Rust binary, with the Node.js implementation as the fallback" width="100%" />
</p>

1. **Resolve.** The library name is matched against the curated registry, then npm, PyPI, crates.io and Go modules.
2. **Cache.** An in-memory LRU, bounded by entry count and by characters, then the disk cache in `~/.gt-mcp-cache`.
3. **Fetch.** Sources are tried in order and the first useful one wins:
   1. `llms.txt` / `llms-full.txt`, the files maintainers publish for LLMs. A nested `llms.txt` resolves to the library's own index.
   2. The docs page as markdown, via `Accept: text/markdown` content negotiation where the site supports it. The Next.js caching page is 715 KB as HTML and 16 KB as markdown.
   3. The HTML page, converted to markdown directly.
   4. GitHub: README, docs files, releases. GitHub-hosted libraries read their own README, not GitHub's site-wide `llms.txt`.
   5. The Jina reader, as a hedged fallback that starts after 1.5 s or after a direct fetch fails.
4. **Sanitize.** Prompt-injection filter, SSRF guard, navigation and boilerplate stripped.
5. **Rank.** BM25 scores each section against the topic and fills the token budget with the ones that mention it.
6. **Check.** The evidence gate (below) decides whether the answer covers the topic.
7. **Answer.** Ranked excerpts with source URLs, fetch date and topic coverage.

The fetch layer keeps connections alive for 60 s, shares one in-flight request between identical callers, honours per-call cancellation and the `GT_TOOL_TIMEOUT_MS` deadline, caches 404s and oversized bodies so they are not retried, and skips a host for a while after repeated failures.

### Where the code lives

| Path | What |
|---|---|
| `bin/gt-mcp.js` | Launcher: starts the native binary, falls back to `dist/` |
| `rust/app` | The `gt-mcp` binary |
| `rust/gt-server` | MCP layer (stdio and Streamable HTTP), CLI and entry point |
| `rust/gt-host` | Registers the 14 tools, the docs resource, the install key and the routing table on the server |
| `rust/gt-tools-*` | The tools: `audit`, `bp`, `compat`, `docs`, `search` |
| `rust/gt-net`, `gt-docs`, `gt-svc` | Fetch layer and caches; documentation fetching; search, resolution, intent routing and snippet indexing |
| `rust/gt-core`, `gt-sources`, `gt-registry`, `gt-utils` | Shared helpers (regex layer, tokenizer, HTML), source tables and audit patterns, registry ids |
| `src/` | The Node.js implementation (TypeScript), built to `dist/` |
| `rust/app-cases`, `rust/http-harness`, `rust/fixtures` | Recorded CLI, stdio and HTTP cases and the offline cache they run against |
| `rust/DECISIONS.md`, `rust/BREAKS.md` | Design decisions and the intentional differences from the Node.js implementation |

---

## Evidence, not vibes

The failure mode of every docs tool is the confident non-answer: you ask about row-level security, the tool hands back the Postgres landing page, and your model writes something plausible from it.

GroundTruth checks the content it fetched against the question before returning it. The check counts how many of your topic's terms appear, how often, and whether they show up in a heading or inside a code block. Link targets and URL query strings don't count, so a 404 page whose navigation happens to contain your topic doesn't pass.

- **Weak coverage triggers a second, topic-targeted fetch** instead of shipping the first page that loaded.
- **Zero coverage returns an explicit miss.** You get the sources that were checked, an outline of what those pages do cover, and what to try next. Treat it as a true negative.
- **Every successful answer ends with an `## Evidence` footer**: source URLs, fetch date and topic-coverage numbers, so you can check where it came from.

The check is synonym-aware: an `rls` query is satisfied by a page that says "row level security", and a page found by expanding "migration" to "upgrade guide" isn't failed for lacking the literal word.

Library routing is tested against two corpora that run in the test suite with no network: 212 generic developer phrases that must detect no library, and 217 queries that name a library and must detect the right registry entry.

---

## Coverage

<p align="center">
  <img src="./assets/coverage.png" alt="Bar chart of 795 registry entries across 21 language ecosystems: JavaScript and TypeScript 528, Python 162, Go 50, Rust 34, Java 30, C and C++ 26, language-agnostic 24, C# 15, Kotlin 12, then CSS, PHP, YAML, SQL, Elixir, Ruby and others" width="100%" />
</p>

795+ curated libraries across 21 language ecosystems, plus automatic fallback to npm, PyPI, crates.io and Go modules for anything outside the registry. A scheduled workflow (`url-health.yml`) fetches the curated documentation URLs every Monday to catch moved or removed pages.

| Ecosystem | Examples |
|---|---|
| JavaScript / TypeScript | Next.js, React, Tailwind CSS, shadcn/ui, TanStack Query, Zustand, Hono, NestJS, tRPC, Vite, Vitest, Playwright |
| Python | Django, FastAPI, Flask, Pydantic, SQLAlchemy, Celery, NumPy, Pandas, Polars, PyTorch, scikit-learn |
| Java / Kotlin | Spring Boot, Hibernate, Quarkus, Micronaut, Ktor, Jetpack Compose, JUnit, Mockito |
| .NET | ASP.NET Core, Entity Framework Core, .NET MAUI, xUnit.net, Serilog |
| Go / Rust | Gin, Echo, Fiber, GORM, Tokio, Axum, Actix Web, Serde, sqlx |
| Ruby / PHP / Elixir | Ruby on Rails, Sidekiq, RSpec, Laravel, Livewire, Symfony, Phoenix, Ecto, Oban |
| Mobile | Flutter, Riverpod, SwiftUI, Alamofire, React Native, Expo |
| C / C++ | CMake, Clang / LLVM, OpenCV, gRPC |
| Databases | PostgreSQL, Redis, MongoDB, SQLite, ClickHouse, Elasticsearch, Prisma, Drizzle ORM |
| Infrastructure | Docker, Kubernetes, Helm, Terraform, Pulumi, Ansible, Cloudflare Workers |
| Observability | OpenTelemetry, Prometheus, Grafana, Grafana Loki, Sentry |
| AI | Claude API, OpenAI SDK, Gemini API, Vercel AI SDK, LangChain Python, HuggingFace Transformers |

The full list is the registry source: [`src/sources/registry.ts`](./src/sources/registry.ts).

---

## Security

GroundTruth fetches untrusted web content and hands it to a model, so the fetch path is hardened:

- **SSRF guard** blocks private, loopback, link-local and ULA ranges, on redirects too. IP-literal URLs are checked against the full blocklist, including cloud metadata at `100.100.100.200` and `fd00:ec2::254`, NAT64 and 6to4.
- **Prompt-injection sanitizer** decodes HTML entities and strips zero-width and bidi characters before scanning, then redacts the exact matching span using an offset map. It is best-effort pattern redaction; treat fetched docs as untrusted input.
- **Tokens stay on their origin.** `GT_GITHUB_TOKEN` and `GT_JINA_API_KEY` are never forwarded to another origin, including on redirects.
- **Audit patterns are ReDoS-safe.** The worst-case input went from 9.5 s to 1 ms.
- **HTTP mode** binds `127.0.0.1` by default, validates `Host` and `Origin`, and compares the bearer token in constant time.
- **No user data on disk.** The disk cache holds fetched documentation under hashed keys, not prompts or tool inputs. The native binary creates the cache directory with mode 0700 and uses it only when you own it.
- **Limits on hostile input.** Decompressed response bodies, regex backtracking, HTML tables, JSON nesting, manifest and lockfile reads, and HTTP request timeouts all have size or time limits. They are listed in [`rust/BREAKS.md`](./rust/BREAKS.md).

Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/rm-rf-prod/GroundTruth-MCP/security/advisories/new). Scope and threat model: [SECURITY.md](./SECURITY.md).

---

## HTTP and Docker

Set `GT_HTTP_PORT` and GroundTruth serves Streamable HTTP instead of stdio. It speaks MCP spec 2026-07-28 and still serves 2025-era clients.

| Path | Purpose |
|---|---|
| `/mcp` | MCP endpoint (POST, GET, DELETE) |
| `/health` | Health JSON, including a cache-directory check |
| `/metrics` | Prometheus metrics |

**Local, loopback only:**

```bash
GT_HTTP_PORT=3100 npx -y @groundtruth-mcp/gt-mcp@latest
```

It binds `127.0.0.1`. Without `GT_AUTH_TOKEN` it starts open to local callers and logs a warning. With a token, every path, `/health` and `/metrics` included, needs `Authorization: Bearer <token>`.

**Docker:**

```bash
docker build -t gt-mcp .
export GT_AUTH_TOKEN="$(openssl rand -hex 32)"
docker run -d --name gt -p 127.0.0.1:3100:3100 -e GT_AUTH_TOKEN gt-mcp
claude mcp add --transport http gt http://localhost:3100/mcp --header "Authorization: Bearer $GT_AUTH_TOKEN"
```

The build compiles the native binary from `rust/` in a Rust image and copies it into a plain Alpine image, so the final image holds one static binary and no Node.js. It runs as the unprivileged `gt` user and binds `0.0.0.0` inside the container, so it refuses to start without `GT_AUTH_TOKEN`. Its healthcheck sends the token. The `-p 127.0.0.1:` prefix keeps the port on the host's loopback; drop it to serve other machines.

**Behind a reverse proxy:** the server speaks plain HTTP. Terminate TLS at the proxy and add the public hostname to `GT_HTTP_ALLOWED_HOSTS`, otherwise requests carrying it get 403. On a non-loopback bind the server will not start without `GT_AUTH_TOKEN`.

**Sessions:** stateless by default. `GT_HTTP_STATEFUL=1` gives each 2025-era client its own session, closed after 30 minutes without a request.

**Timeouts:** request headers, and the idle wait on a keep-alive connection, must arrive within 60 s or the socket closes. A POST body must arrive within 300 s or the answer is 408.

An authenticated caller can make the server fetch public URLs and run `gt_audit` and `gt_auto_scan` on any directory the process can read. Don't mount anything into the container you wouldn't want read.

---

## Configuration

Everything is optional. Invalid numeric or enum values fail at startup instead of falling back silently.

| Variable | Default | Purpose |
|---|---|---|
| `GT_HTTP_PORT` | unset | Serve MCP over Streamable HTTP on this port instead of stdio |
| `GT_HTTP_HOST` | `127.0.0.1` | HTTP bind address; any non-loopback address needs `GT_AUTH_TOKEN` |
| `GT_HTTP_ALLOWED_HOSTS` | unset | Comma-separated extra `Host`/`Origin` values the HTTP server accepts |
| `GT_HTTP_STATEFUL` | unset | `1` gives each 2025-era HTTP client its own session |
| `GT_AUTH_TOKEN` | unset | Bearer token required on `/mcp`, `/health` and `/metrics` |
| `GT_GITHUB_TOKEN` | unset | GitHub API token: 5,000 requests per hour instead of 60, enables `gt_examples` code search |
| `GT_JINA_API_KEY` | unset | Jina reader key, lifts page rendering off the anonymous rate limit |
| `GT_CACHE_DIR` | `~/.gt-mcp-cache` | Disk cache directory |
| `GT_CACHE_TTL_MS` | `1800000` | Default cache lifetime |
| `GT_SWR_STALE_TTL_MS` | `3600000` | How long past expiry a cached page may still be served |
| `GT_TOKEN_LIMIT` | `8000` | Default answer size in tokens |
| `GT_MAX_TOKEN_LIMIT` | `20000` | Largest `tokens` value a call may ask for |
| `GT_TOOL_TIMEOUT_MS` | `55000` | Deadline per tool call |
| `GT_FETCH_TIMEOUT_MS` | `15000` | Timeout per outbound HTTP request |
| `GT_MAX_CONCURRENT_FETCHES` | `12` | Outbound requests in flight at once |
| `GT_CONCURRENCY` | `8` | Parallel library fetches in `gt_auto_scan` (max 12) |
| `GT_DEEP_FETCH_MAX_PAGES` | `8` | Linked pages read when the first page misses the topic |
| `GT_DEEP_FETCH_RELEVANCE_THRESHOLD` | `0.3` | First-page topic relevance (0-1) that skips the deep fetch |
| `GT_DEEP_FETCH_TIMEOUT_MS` | `25000` | Time budget for one deep fetch |
| `GT_CIRCUIT_BREAKER_THRESHOLD` | `3` | Consecutive failures before a host is skipped |
| `GT_CIRCUIT_BREAKER_RESET_MS` | `60000` | How long a failing host is skipped |
| `GT_LOG_FORMAT` | `text` | `text` or `json`; logs go to stderr |
| `GT_LOG_LEVEL` | `info` (`warn` for CLI commands) | `debug`, `info`, `warn` or `error` |
| `GT_NO_UPDATE_CHECK` | unset | `1` skips the npm registry update check and its notice |
| `GT_NO_WATERMARK` | unset | `1` drops the notice line and the invisible watermark |
| `GT_RUNTIME` | unset | `node` makes the launcher run the Node.js implementation instead of the native binary |
| `NODE_DISABLE_COMPILE_CACHE` | unset | `1` skips the on-disk compile cache of the Node.js implementation; the native binary ignores it |

`gt-mcp --help` prints this list without `GT_RUNTIME`, which only the launcher reads.

---

## Upgrading

From 8.x, your MCP config, the `npx` command, the 14 tools, the CLI and the `GT_*` variables stay the same. Two things change. The server now runs as a native binary ([Native binary](#native-binary) lists the platforms, the Node.js fallback and the few intentional differences), and `engines` is `26.x` instead of `>=24`, so npm prints an engine warning on other Node versions. The Docker image now holds the binary and no Node.js.

From 7.x, 8.0.0 made four breaking changes. Stdio users who read the text content were not affected by the first three.

| Change | What to do |
|---|---|
| HTTP mode binds `127.0.0.1` by default (7.x bound all interfaces) | To expose it, set `GT_HTTP_HOST=0.0.0.0` and `GT_AUTH_TOKEN`. The Docker image already sets the host and needs the token. |
| Requests with a foreign `Host` or `Origin` get 403 | Add your public hostname to `GT_HTTP_ALLOWED_HOSTS`. |
| Prose tools no longer return `structuredContent` | Read the text content; it carries the full answer. `gt_resolve_library`, `gt_batch_resolve` and `gt_dispatch` keep their structured result. |
| Node.js 24 or newer (9.0.0 declares 26.x) | Upgrade Node. |

The notes for every release are in [CHANGELOG.md](./CHANGELOG.md).

---

## vs. Context7

Context7 is a good product. The differences:

| | GroundTruth | Context7 |
|---|---|---|
| Hosting | Self-hosted (stdio) + HTTP mode | Cloud backend, local MCP client |
| Rate limits | None | 1,000 free/month ($10/seat for 5,000) |
| Transport | Stdio + Streamable HTTP | Stdio + Streamable HTTP |
| Source priority | llms.txt, markdown docs, HTML, GitHub, reader fallback, fetched at query time | Vector DB with proprietary crawl pipeline |
| Answer verification | Evidence gate on every topic query; explicit miss when unverifiable | No |
| Tools | 14 specialized tools | 2 tools |
| Code audit | 107+ patterns, 18 categories, file:line, live fixes | No |
| Freeform search | OWASP, MDN, AI docs, Google APIs, web standards | Library docs only |
| Changelog, compat, compare, examples, migration | Yes | No |
| MCP Resources + Prompts | 2 resources, 8 prompts | No |
| Lockfile detection | Reads exact versions from lockfiles | No |
| Libraries | 795+ curated + npm/PyPI/crates.io/Go fallback | Undisclosed (claims "thousands") |
| API key required | No | No |

Context7 indexes docs into a vector database, which is fast but lags behind new releases. GroundTruth fetches from the source at query time and tells the model when it found nothing on the topic.

---

## Contributing

Adding a library is a pull request to [`src/sources/registry.ts`](./src/sources/registry.ts) with `id`, `name`, `docsUrl`, and `llmsTxtUrl` if the project publishes one.

```bash
pnpm install
pnpm typecheck
pnpm test        # 2139 tests across 283 files
pnpm build
```

The native binary needs Rust 1.97 or newer. The binary reads its version from the repository's `package.json` at build time, so build from a checkout:

```bash
cargo build --release --manifest-path rust/app/Cargo.toml   # writes rust/app/target/release/gt-mcp
cargo test --manifest-path rust/gt-core/Cargo.toml          # tests of one crate
```

Each crate under `rust/` is a standalone crate with its own `Cargo.lock`, so tests run per crate. A change in `rust/` either keeps the output of the Node.js implementation or adds its difference to [`rust/BREAKS.md`](./rust/BREAKS.md).

CI runs the Node.js suite on Node 24 and 26 and builds the native binary for every platform (`native.yml`). The publish workflow builds the binaries again, adds them to the package under `native/` and publishes with provenance. Issues and requests: [github.com/rm-rf-prod/GroundTruth-MCP/issues](https://github.com/rm-rf-prod/GroundTruth-MCP/issues).

### Reference

| What | Where |
|---|---|
| Tool schemas and parameters | `tools/list` in any MCP client, `gt-mcp tools`, or [`src/tools/`](./src/tools/) |
| Complete library list | [`src/sources/registry.ts`](./src/sources/registry.ts) |
| Audit rules, 18 categories | [`src/sources/audit-patterns.ts`](./src/sources/audit-patterns.ts) |
| Routing table | `gt-mcp --routing-table` |
| Health, telemetry, circuit-breaker state | `gt-mcp --health`, or `/health` in HTTP mode |
| Release history | [CHANGELOG.md](./CHANGELOG.md) |
| Launcher | [`bin/gt-mcp.js`](./bin/gt-mcp.js) |
| Native binary source | [`rust/app`](./rust/app/) |
| Differences from the Node.js implementation | [`rust/BREAKS.md`](./rust/BREAKS.md) |
| Design decisions | [`rust/DECISIONS.md`](./rust/DECISIONS.md) |

---

## Star history

<a href="https://star-history.com/#rm-rf-prod/GroundTruth-MCP&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=rm-rf-prod/GroundTruth-MCP&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=rm-rf-prod/GroundTruth-MCP&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=rm-rf-prod/GroundTruth-MCP&type=Date" />
  </picture>
</a>

---

## License

[Elastic License 2.0](./LICENSE). Free to use, self-host and build on. The one thing you can't do is offer it as a managed service.
