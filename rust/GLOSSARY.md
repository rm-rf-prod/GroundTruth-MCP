# Glossary

| Term (original) | Meaning | Rust name |
|---|---|---|
| tool | one of the 14 MCP tools (`gt_*`), registered in `src/server/register-tools.ts` | |
| registry / LibraryEntry | the 795-entry library table in `src/sources/registry.ts` | |
| evidence gate | `src/utils/evidence/match.ts`: refuses generic answers, renders the "## Evidence" footer | |
| frozen cache | a warmed `GT_CACHE_DIR` replayed offline with a huge TTL; the proof harness | |
| watermark | install id plus nonce as U+2061/U+2062 after the first newline (`src/utils/watermark.ts`) | |
| tokenize | `src/utils/tokenize.ts`: runs of ASCII [a-z0-9] after lowercasing, filtered | `tokenize_str` |
