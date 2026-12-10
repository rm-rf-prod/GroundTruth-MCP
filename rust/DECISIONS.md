# Decisions

## ADR-001: Port everything
Status: accepted (2026-12-03)
Context: Entry points: gt-mcp (stdio MCP, one-shot CLI, GT_HTTP_PORT HTTP), postinstall.mjs, scripts/ (release and README image tooling).
Decision: All of it moves to Rust, scripts/ and postinstall.mjs included.
Consequences: scripts/ obligations stay open until ported; scripts that run at release time (update-version, changelog, stats) become Rust binaries or subcommands; nothing gets waived for being tooling.
See ADR-018: scripts/ and postinstall.mjs are still the Node.js files in the 9.0.0 package.

## ADR-002: Breaking changes allowed, free hand
Status: accepted (2026-12-03)
Context: Breaking changes are allowed, with a free hand instead of case-by-case approval.
Decision: The port may change cache format, env vars, CLI, schemas or output where that makes it simpler or faster. Each break updates the affected cases and gets one line in BREAKS.md (what, why, cases touched).
Consequences: Standing approval for case changes that implement a listed break; any other case change is still a port bug. Default stays: match the original unless a break is written down first.

## ADR-003: Equivalence bar
Status: accepted (2026-12-03)
Context: Recorded cases from the frozen-cache harness.
Decision: Byte-equal on recorded cases; JSON-RPC key order normalized; network tools proven against the frozen cache; validation error text reproduced.
Consequences: Breaks under ADR-002 are the only exceptions, each in BREAKS.md.

## ADR-004: Same npx install command
Status: accepted (2026-12-03)
Context: Users run npx -y @groundtruth-mcp/gt-mcp@latest in MCP client configs.
Decision: npm package keeps its name and bins; a small JS shim plus per-platform binary packages in optionalDependencies (esbuild/Biome layout). Targets linux x64/arm64, macOS x64/arm64, windows x64.
Consequences: CI cross-build matrix and one npm package per platform.
Superseded by ADR-018: one npm package that bundles every binary.

## ADR-005: Tangled units as one piece, tables as data
Status: accepted (2026-12-03)
Context: analyze: intent+sources, the services core, cli+server import each other.
Decision: Each tangled group ports as one piece. Plain data tables ship as embedded JSON proven by canonical-JSON equality; tables with code (AUDIT_PATTERNS test closures, lookup functions) port as code.
Consequences: No glue between parts of a tangled piece.

## ADR-006: Staged cutover
Status: accepted (2026-12-03)
Context: The port is large and the original stays the reference until the Rust build proves equal.
Decision: The Rust build ships beside the original before it becomes the default.
Consequences: The original stays buildable from src/ as the oracle for every recorded case.
Amended by ADR-018: the Rust build is the default from 9.0.0.

## ADR-007: The profiler measures only
Status: accepted (2026-12-03)
Context: tokenize port: 1.3x per call, 1.1x end to end (inside noise).
Decision: the profiler and benchmark tool measure the hot paths; its verified Rust is reused in the port; no interim napi release.
Consequences: the verified tokenize port feeds src/utils.

## ADR-008: rmcp for the MCP layer
Status: accepted (2026-12-03)
Context: rmcp 3.12.1 covers 2024-11-05..2026-07-28, stdio and streamable HTTP.
Decision: rmcp with a hand-written ServerHandler, serde_json preserve_order, golden tools/list from the original.
Consequences: Host/Origin checks need own middleware plus a Rust test (harness cannot set Host).
Superseded by ADR-018: the MCP layer does not use rmcp.

## ADR-009: regress for all regexes
Status: accepted (2026-12-03)
Context: 707 sites; regress 686/686 compile and match V8.
Decision: regress everywhere, UCS-2 mode where astral chars matter; JS API surface (replace, split, lastIndex) built on top.
Consequences: A faster engine only later, for measured hot patterns rewritten to ASCII classes.

## ADR-010: gt_migration: highest priority wins
Status: accepted (2026-12-03)
Context: Original races cached candidates; winner varies between runs.
Decision: Port takes the highest-priority candidate that succeeds.
Consequences: Deterministic; listed in BREAKS.md.


## ADR-011: Embedded data tables vs the gate's runtime check
Status: accepted (2026-12-03)
Context: utils-rs matches 10473/10473 cases, but gate's runtime check fails because data/registry.json (795 registry ids, ADR-005) holds 25 values that also appear in recorded results.
Decision: keep the embedded JSON. Prove it with `node node_modules/tsx/dist/cli.mjs rust/utils-rs/tools/gen-data.mjs --check` (each table equals the original's export; tested to fail on a tampered table). That one gate check is a known exception for units that embed source tables; every other gate check must pass.
Consequences: no generated-Rust workaround to dodge the check; reports quote the failed runtime line.

## ADR-012: Own linear-time matcher runs every regex (supersedes ADR-009)
Status: accepted (2026-12-03)
Context: security review measured regress 13-70x slower than V8 on hostile page text (cubic on the image-exfil pattern: 10 KB > 40 s), freezing the server; a probe found super-linear blow-ups in most HTML patterns too.
Decision: utils-rs `src/port/re_*.rs` (memoized backtracking, linear) runs every pattern via `rx.rs`; regress stays as fallback for anything the matcher does not parse and as the oracle in `re_tests.rs` (3000 generated texts per pattern must match regress exactly). `re_speed_tests.rs`: 36 attack strings at 128 KB under 200 ms each in release.
Consequences: we maintain a small regex engine; every new pattern gets added to the equivalence corpus. regress's /i folding of U+0131, U+017F, U+212A is kept (BREAKS.md).

## ADR-013: Network code is proven against the frozen cache
Status: accepted (2026-12-09)
Context: Functions that fetch cannot be recorded one by one like pure functions.
Decision: Network code follows ADR-003 (proven against the frozen cache): pure helpers get unit records; functions that fetch stay out of the unit check (bridge --keep, RULES.md) and are proven by app replay against rust/fixtures/gt-cache plus Rust tests against a local server.
Consequences: Lowered test counts are restored by adding tests, not by resetting baselines.

## ADR-014: Logic in plain library crates, unit crates as recording shells
Status: accepted (2026-12-09)
Context: services, tools, server and cli import each other (two small cycles inside services); a napi unit crate that depends on another unit crate links that crate's exports too.
Decision: The code lives in plain rlib crates without napi, like gt-core: gt-net (fetch layer, caches, circuit breaker, metrics), gt-docs (doc fetch, GitHub, packages, sitemap, llms index, deep fetch, MDN BCD), gt-svc (search, resolve, best practices, snippet index, sources for compat/migration/changelog, telemetry), gt-sources (audit patterns and source tables), gt-tools (the 14 tools), gt-server (MCP layer for stdio and HTTP, CLI). Each bridged unit crate (http-rs, services-rs, resolve-rs, search-rs, bp-rs, svc-snippets-rs, sources-rs, tools-rs, cli-rs, server-rs, ...) re-exports the recorded functions from them; the front door glue calls gt-server.
Consequences: The lift keeps the logic crates as they are; only the shells go away. One writer per shared crate at a time. Logic crates may call the gated unit crates (utils-rs, html-rs, evidence-rs, snippets-rs, deps-rs, intent-rs) through `<crate>::port`: napi symbols resolve at load time, so a plain binary links them (tested 2026-12-09).

## ADR-015: Always the latest versions
Status: accepted (2026-12-09)
Decision: dependency and toolchain versions follow the latest releases and are not pinned back. Because npm publish ships `catalog:` verbatim, runtime `dependencies` carry the latest range directly and `catalog:` stays for devDependencies.
Consequences: the Rust release (ADR-004) follows the same rule for its npm launcher and platform packages.

## ADR-016: shell units over shared logic crates may fail only the gate's size line
Status: accepted (2026-12-09)
Context: ADR-014 keeps the logic in plain rlib crates (gt-server, gt-svc, gt-core, ...) and makes unit crates thin shells. The size check of the proof harness counts every path dependency that is not itself a gated unit crate, against only the TypeScript lines the unit's recorded cases ran. cli-rs (107 TS lines ran) and server-rs (273) therefore count all 17,900 lines of gt-server and its dependencies (65x-167x).
Decision: a shell unit whose only failing gate lines are size (and the ADR-011 runtime line) counts as ported when diff is N/N, its logic crate passes fmt, clippy and tests, and the app replay covers its commands.
Consequence: shared-crate code of another unit can also trip the literals check (a template the other unit's original spells out); at most two `// recorded-literal:` markers name that unit's file.

## ADR-017: Direct scans for ten hot whole-page patterns (amends ADR-012)
Status: accepted (2026-12-09)
Context: warm per-call bp and docs were slower than the original (bp 6.05 vs 3.68 ms, docs 11.38 vs 5.83 ms); ten patterns over whole pages dominated.
Decision: those ten run as hand-written linear scans in gt-core `scan16.rs` and `scan16_lines.rs` instead of `gt_core::rx`. Each scan is equivalence-tested against `rx` on 20k-80k random inputs plus a 100k-unit adversarial input. The heading pattern in `sections.rs` stays on `rx`. `rx_cache.rs` caches compiled programs only (bounded to 512), never results, so ADR-003 holds.
Consequences: the backtrack-cap BREAKS row no longer applies to these ten patterns (the scans have no cap and return the true JS result). Reverting is local: swap the call site back to its `fixed(...)` pattern. Per call after the change: bp 1.83 ms, docs 2.94 ms, audit 4.54 ms (all faster than the original).

## ADR-018: One package with bundled binaries and a Node.js launcher
Status: accepted (2026-12-10); supersedes ADR-004 and ADR-008, amends ADR-001 and ADR-006
Context: ADR-004 planned a JS shim and one npm package per platform in optionalDependencies. The port is complete: every command runs in Rust, the 406 recorded CLI and stdio cases and the 26 HTTP cases match, and nothing falls back to the original. The MCP layer (gt-server) is written on hyper and serde_json and has no rmcp dependency.
Decision: The release is one npm package with the same name and bins.
- Layout: bin/gt-mcp.js (the launcher behind the `gt-mcp` and `@groundtruth-mcp/gt-mcp` bins), dist/ (the Node.js implementation built from src/), native/<platform>-<arch>/gt-mcp (gt-mcp.exe on Windows) and postinstall.mjs. native/ is not committed; the publish workflow assembles it from the artifacts of native.yml and checks that every binary is part of the package.
- Targets: linux-x64 and linux-arm64 (cargo-zigbuild against glibc 2.17; a static musl build waits out the resolver timeout on every lookup when no network is up, so musl-based systems run the Node.js implementation), darwin-arm64, darwin-x64 and win32-x64. The Windows build is optional: when it fails the package ships without it and Windows runs the Node.js implementation.
- Launcher: runs the native binary when it exists and is executable, and passes arguments, stdio, signals and the exit code through. It runs dist/index.js instead when the binary is missing, cannot start, or GT_RUNTIME=node is set. Only the launcher reads GT_RUNTIME.
- MCP layer: hand-written JSON-RPC over hyper, serde_json with preserve_order, golden tools/list from the original (ADR-008 without rmcp).
- The Node.js implementation stays shipped and stays in src/, as the fallback and as the reference for the recorded cases (ADR-006).
- scripts/ and postinstall.mjs are the Node.js files that package.json runs in this release. Moving them to Rust (ADR-001) is not part of this ADR.
- The Docker image builds rust/app and runs the binary on Alpine without Node.js.
Consequences: One package holds all five binaries. ADR-015's rule for platform packages does not apply; runtime dependencies keep the latest range. A change in rust/ keeps the Node.js output or adds its difference to BREAKS.md (ADR-002).

## ADR-019: Waive 3 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 3 obligations: `export:src/constants.ts#GITHUB_API_URL`, `export:src/constants.ts#GITHUB_RAW_URL`, `export:src/constants.ts#PYPI_URL`
Decision: waived, because dead export: grep of src/ and scripts/ finds only its declaration in src/constants.ts; nothing reads it, so no case can exercise it
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-020: Waive 1 obligation
Status: accepted (2026-12-10)
Context: no recorded case exercises 1 obligation: `export:src/services/server-instructions.ts#INSTRUCTIONS_BYTE_BUDGET`
Decision: waived, because read only by src/services/server-instructions.test.ts (grep of src/ and scripts/); no runtime reader
Consequences: `app lift` no longer stops on it, and nothing proves the lifted program reproduces it; delete the entry from the decisions file to make it block again

## ADR-021: Waive 1 obligation
Status: accepted (2026-12-10)
Context: no recorded case exercises 1 obligation: `export:src/constants.ts#REGISTRY_BADGE_SIZE`
Decision: waived, because no runtime reader in src/ (grep); scripts/lib/readme-stats.mjs only rewrites its value in constants.ts; Rust tests that name it:
Consequences: `app lift` no longer stops on it, and nothing proves the lifted program reproduces it; delete the entry from the decisions file to make it block again

## ADR-022: Waive 5 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 5 obligations: `export:src/services/http/negative-cache.ts#RETRYABLE_STATUS`, `export:src/sources/doc-url-patterns.ts#DEFAULT_URL_PATTERNS`, `export:src/sources/intent-hints.ts#INTENT_WORDS`, `export:src/sources/migration-paths.ts#MIGRATION_URL_SUFFIXES`, `export:src/sources/routing-rationale.ts#ROUTING_FALLBACK`
Decision: waived, because constant read only by a code path no recorded case takes (cache-hit runs never reach it). Rust tests that name them (name match, not re-run here): gt-net/tests/http_negatives.rs, gt-sources/src/simple_tables.rs (inline tests), gt-sources/src/intent_hints.rs (inline tests), gt-svc/tests/migration_stub.rs, gt-sources/src/migration.rs (inline tests)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-023: Waive 4 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 4 obligations: `error:src/cli/run.ts#call:throw e;`, `error:src/cli/run.ts#dispatch:throw new Error(`tool ${cmd.tool} is not registered`);`, `error:src/cli/run.ts#dispatch:throw new UsageError(`unknown command '${word}'; run 'gt-mcp`, `error:src/cli/run.ts#invoke:throw e;`
Decision: waived, because unreachable by construction: runCli rejects unknown words before dispatch, all 14 tools are registered, and call/invoke rethrow only exceptions that are neither RpcError nor UsageError. No Rust test file or inline test names these (grep by name); ports found in: gt-server/src/cli/run.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-024: Waive 4 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 4 obligations: `error:src/services/disk-cache.ts#DiskCache.get:throw new Error("malformed cache entry");`, `error:src/services/telemetry.ts#withTelemetry:throw err;`, `error:src/utils/guard.ts#assertPublicUrl:throw new Error(`Unsupported URL protocol: ${parsed.protocol`, `error:src/utils/guard.ts#safeguardPath:throw err;`
Decision: waived, because guard or cache failure branch no CLI input reaches (non-ENOENT realpath error, protocol check after URL parse, malformed disk-cache entry, rethrown tool exception). No Rust test file or inline test names these (grep by name); ports found in: gt-net/src/guard.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-025: Waive 1 obligation
Status: accepted (2026-12-10)
Context: no recorded case exercises 1 obligation: `error:src/services/http/request.ts#fetchWithTimeout:throw new Error(`Too many redirects for ${url}`);`
Decision: waived, because network error branch (redirect loop, HTTP error status, empty fetch) that needs a live peer; the recorded cases answer from the frozen cache. Rust tests that name them (name match, not re-run here): gt-net/tests/http_redirect.rs
Consequences: `app lift` no longer stops on it, and nothing proves the lifted program reproduces it; delete the entry from the decisions file to make it block again

## ADR-026: Waive 5 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 5 obligations: `error:src/services/http/request.ts#fetchWithTimeout:throw err;`, `error:src/services/mdn-bcd.ts#fetchJson:throw new Error(`HTTP ${res.status} for ${url}`);`, `error:src/services/migration-sources.ts#fetchConventionalUpgradeDocs:throw new Error("no content");`, `error:src/services/search/fetch-topic.ts#addWebSearchSources:throw new Error("no content");`, `error:src/services/search/fetch-topic.ts#fetchAll:throw new Error("no content");`
Decision: waived, because network error branch (redirect loop, HTTP error status, empty fetch) that needs a live peer; the recorded cases answer from the frozen cache. No Rust test file or inline test names these (grep by name); ports found in: gt-svc/src/search/fetch_topic.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-027: Waive 2 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 2 obligations: `error:src/server/main.ts#(module):process.exit(1)`, `error:src/server/main.ts#(module):process.exit(1)~2`
Decision: waived, because fatal-exit handlers of src/server/main.ts (unhandledRejection, main() rejection) need an internal failure; no input reaches them. No Rust test file or inline test names these (grep by name); ports found in: none found
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-028: Waive 1 obligation
Status: accepted (2026-12-10)
Context: no recorded case exercises 1 obligation: `error:src/cli/run.ts#readProcessStdin:throw new UsageError("'-' reads stdin, but stdin is a termin`
Decision: waived, because stdin is never a terminal in a recorded case (cases pipe stdin), so the TTY refusal cannot be recorded. No Rust test file or inline test names these (grep by name); ports found in: none found
Consequences: `app lift` no longer stops on it, and nothing proves the lifted program reproduces it; delete the entry from the decisions file to make it block again

## ADR-029: Waive 3 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 3 obligations: `env:GT_AUTH_TOKEN`, `env:GT_HTTP_ALLOWED_HOSTS`, `env:GT_HTTP_STATEFUL`
Decision: waived, because HTTP server env var: the HTTP harness starts the server with GT_HTTP_PORT and GT_HTTP_HOST only, and no recorded case sets this one. Rust coverage by name (not re-run here): gt-server/src/http/guards.rs (inline test bearer_check), gt-server/tests/http_replay.rs (options(): allowed_hosts config), gt-server/tests/http_replay.rs (options(): stateful config)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-030: Waive 9 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 9 obligations: `export:src/server/http.ts#createHttpServer`, `export:src/server/mcp-endpoint.ts#createMcpEndpoint`, `export:src/services/circuit-breaker.ts#getCircuitSummary`, `export:src/services/lru-cache.ts#LRUCache.size`, `export:src/services/metrics.ts#formatPrometheus`, `export:src/services/metrics.ts#getMetricsSummary`, `export:src/services/metrics.ts#getUptimeSeconds`, `export:src/services/telemetry-outcomes.ts#getInvocationSummary`, `export:src/services/telemetry.ts#getInvocationSummary`
Decision: waived, because reached only by the HTTP harness cases in rust/http-harness (input-001-get-health, input-002-get-nope, input-013-get-metrics, replayed 26/26 per MAP.md); the ledger reads 0 http cases in this repo, so no cli case can be bound. Rust references by name: gt-core/src/s16_tests.rs, gt-core/src/html_noise_tests.rs, gt-core/src/tokenize_tests.rs, gt-docs/tests/fixture_cache.rs, gt-core/src/re_hardening_tests.rs, gt-docs/src/testkit.rs (+60 more)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-031: Waive 7 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 7 obligations: `export:src/services/fetcher.ts#fetchAsMarkdown`, `export:src/services/http/body.ts#readBodyCapped`, `export:src/services/http/markdown.ts#directToMarkdown`, `export:src/services/http/markdown.ts#fetchAsMarkdown`, `export:src/services/migration-sources.ts#fetchConventionalUpgradeDocs`, `export:src/services/migration-sources.ts#searchForUpgradeGuide`, `export:src/services/search/fetch-topic.ts#fetchAll`
Decision: waived, because needs a live HTTP response: every fetch in the recorded cases is answered from rust/fixtures/gt-cache with the network off, so no case reaches it. Rust tests that name them (name match, not re-run here): gt-net/tests/http_flow.rs, gt-net/tests/http_deadline.rs, gt-net/tests/http_markdown.rs, gt-svc/tests/migration_stub.rs, gt-svc/tests/migration_search_stub.rs, gt-svc/tests/collect_stub.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-032: Waive 6 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 6 obligations: `export:src/services/doc-fetch-sources.ts#fetchLlmsDocs`, `export:src/services/fetcher.ts#fetchGitHubExamples`, `export:src/services/github.ts#fetchGitHubExamples`, `export:src/services/http/body.ts#discardBody`, `export:src/services/http/body.ts#responseHeader`, `export:src/services/llms-index.ts#followNestedLlmsIndex`
Decision: waived, because needs a live HTTP response: every fetch in the recorded cases is answered from rust/fixtures/gt-cache with the network off, so no case reaches it. No Rust test file or inline test names these (grep by name); ports found in: gt-docs/src/doc_fetch/find.rs, gt-docs/src/doc_fetch_sources.rs, gt-docs/src/fetcher.rs, gt-docs/src/github.rs (+12 more)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-033: Waive 3 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 3 obligations: `export:src/services/mdn-bcd.ts#renderBcdTable`, `export:src/utils/evidence/render.ts#weakEvidenceNote`, `export:src/utils/guard.ts#generateRequestId`
Decision: waived, because reached only on a path no recorded case takes (weak-evidence note, pending-update notice, BCD table render, error-call telemetry). Rust tests that name them (name match, not re-run here): gt-docs/tests/mdn_bcd_failures.rs, gt-docs/tests/mdn_bcd_table.rs, gt-tools-docs/src/tests/evidence.rs, gt-tools-docs/tests/oracle/modules.rs, gt-utils/src/port/path_guard_tests.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-034: Waive 2 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 2 obligations: `export:src/services/telemetry.ts#endCallError`, `export:src/utils/version-check.ts#setPendingUpdate`
Decision: waived, because reached only on a path no recorded case takes (weak-evidence note, pending-update notice, BCD table render, error-call telemetry). No Rust test file or inline test names these (grep by name); ports found in: gt-net/src/telemetry.rs, gt-server/src/entry.rs, gt-server/src/version_check.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-035: Waive 4 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 4 obligations: `env:CHROME_BIN`, `env:PATH`, `env:npm_new_version`, `env:npm_old_version`
Decision: waived, because Maintainer decision, an exception to ADR-001 (scripts/ is never waived for being tooling): release/image tooling env var read by scripts/, not by the server; no recorded case runs scripts/. Rust tests that name them (name match, not re-run here): gt-images/tests/rasterize_find.rs, gt-scripts/tests/js_semantics.rs, gt-scripts/tests/original_diff/harness.rs, gt-scripts/tests/original_diff/tree.rs, gt-scripts/tests/original_diff/main.rs, gt-scripts/tests/cli.rs (+4 more)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-036: Waive 13 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 13 obligations: `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error("Absolute paths not allowed");`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error("Drive letters not allowed");`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error("Path contains NUL byte");`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error("Path contains disallowed characters");`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error("Path is not a regular file");`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error("Path must be a non-empty string");`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error("UNC paths not allowed");`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error(`Cannot resolve path: ${err.message}`);`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error(`Path escapes allowed root: ${resolvedReal}``, `error:scripts/images/rasterize.mjs#findRenderer:throw new Error( "No PNG renderer found. Install Google Chro` and 3 more, listed in rust/obligations-decisions.toml
Decision: waived, because Maintainer decision, an exception to ADR-001 (scripts/ is never waived for being tooling): scripts/ failure path of the release/image tooling; no app case runs scripts/. Rust tests that name them (name match, not re-run here): gt-scripts/src/safe_path_tests.rs, gt-images/tests/rasterize_find.rs, gt-images/tests/render_args.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-037: Waive 21 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 21 obligations: `error:scripts/apply-enrichment.mjs#(module):process.exit(1)`, `error:scripts/apply-enrichment.mjs#(module):process.exit(1)~2`, `error:scripts/apply-enrichment.mjs#(module):process.exit(1)~3`, `error:scripts/apply-enrichment.mjs#(module):process.exit(1)~4`, `error:scripts/apply-enrichment.mjs#safeResolveInput:throw new Error(`Only ${allowedExt} files allowed`);`, `error:scripts/check-urls.mjs#(module):process.exit(1)`, `error:scripts/check-urls.mjs#main:process.exit(1)`, `error:scripts/check-urls.mjs#main:throw new Error(`No URLs found in ${URL_FILES.join(", ")}`);`, `error:scripts/images/data.mjs#loadBench:throw new Error(`${where}.${k} must be a positive number`);`, `error:scripts/images/data.mjs#loadBench:throw new Error(`${where}.better must be "lower" or "higher"` and 11 more, listed in rust/obligations-decisions.toml
Decision: waived, because Maintainer decision, an exception to ADR-001 (scripts/ is never waived for being tooling): scripts/ failure path of the release/image tooling; no app case runs scripts/. No Rust test file or inline test names these (grep by name); ports found in: gt-scripts/src/check_urls.rs, gt-images/src/bench.rs, gt-images/src/stats.rs
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-038: Waive 18 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 18 obligations: `export:scripts/images/data.mjs#loadBench`, `export:scripts/images/data.mjs#loadStats`, `export:scripts/images/rasterize.mjs#findRenderer`, `export:scripts/images/rasterize.mjs#rasterize`, `export:scripts/lib/fs-scan.mjs#countMatches`, `export:scripts/lib/fs-scan.mjs#findSourceFiles`, `export:scripts/lib/fs-scan.mjs#findTestFiles`, `export:scripts/lib/fs-scan.mjs#read`, `export:scripts/lib/fs-scan.mjs#root`, `export:scripts/lib/fs-scan.mjs#write` and 8 more, listed in rust/obligations-decisions.toml
Decision: waived, because Maintainer decision, an exception to ADR-001 (scripts/ is never waived for being tooling): scripts/ export kept in the original (fs walk, file write, spawn, or tooling constant); no app case runs scripts/. Rust tests that name them (name match, not re-run here): gt-images/tests/golden.rs, gt-images/tests/data.rs, gt-images/tests/render_run.rs, gt-images/tests/rasterize_find.rs, gt-images/tests/common/run.rs, gt-images/tests/rasterize_run.rs (+41 more)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-039: Waive 14 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 14 obligations: `export:src/services/circuit-breaker.ts#recordSuccess`, `export:src/services/circuit-breaker.ts#resetAllCircuits`, `export:src/services/circuit-breaker.ts#resetCircuit`, `export:src/services/disk-cache.ts#DiskCache.has`, `export:src/services/fetcher.ts#clearNegativeCache`, `export:src/services/http/negative-cache.ts#clearNegativeCache`, `export:src/services/http/negative-cache.ts#rememberBrokenNegotiation`, `export:src/services/http/negative-cache.ts#rememberMissing`, `export:src/services/http/negative-cache.ts#rememberOversize`, `export:src/services/lru-cache.ts#LRUCache.clear` and 4 more, listed in rust/obligations-decisions.toml
Decision: waived, because internal state helper (circuit breaker, negative cache, metrics, telemetry, cache has/clear) that no CLI or stdio case calls: the frozen cache serves every recorded fetch with the network off, so these run only on live network outcomes. Rust tests that name them (name match, not re-run here): gt-net/src/circuit_tests.rs, gt-net/tests/http_flow.rs, gt-net/tests/http_jina.rs, gt-net/tests/http_try_fetch.rs, gt-docs/tests/fixture_cache.rs, gt-docs/tests/sitemap.rs (+49 more)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again

## ADR-040: Waive 6 obligations
Status: accepted (2026-12-10)
Context: no recorded case exercises 6 obligations: `export:src/services/circuit-breaker.ts#getCircuitState`, `export:src/services/doc-fetch-cache.ts#cacheDocs`, `export:src/services/http/request.ts#cacheDoc`, `export:src/services/metrics.ts#resetMetrics`, `export:src/services/telemetry-outcomes.ts#resetTelemetry`, `export:src/services/telemetry.ts#resetTelemetry`
Decision: waived, because internal state helper (circuit breaker, negative cache, metrics, telemetry, cache has/clear) that no CLI or stdio case calls: the frozen cache serves every recorded fetch with the network off, so these run only on live network outcomes. No Rust test file or inline test names these (grep by name); ports found in: gt-net/src/circuit_breaker/global.rs, gt-docs/src/doc_fetch.rs, gt-docs/src/doc_fetch_cache.rs, gt-docs/src/github.rs (+11 more)
Consequences: `app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again
