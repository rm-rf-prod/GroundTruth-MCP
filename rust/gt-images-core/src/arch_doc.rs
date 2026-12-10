//! Marker definitions and the text description of the request-flow image (architecture.mjs).

use crate::arch_cards::{FETCH_STEPS, RESOLVE_STEPS};
use crate::svg::glow;
use crate::theme::{LINE3, TEAL};

fn marker(id: &str, color: &str) -> String {
    format!(
        "<marker id=\"{id}\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"9\" markerHeight=\"9\" orient=\"auto\"><path d=\"M0,1 L9,5 L0,9 Z\" fill=\"{color}\"/></marker>"
    )
}

pub fn defs() -> String {
    [
        marker("ah", LINE3),
        marker("aht", TEAL),
        glow("glow", 6.0, 0.8),
    ]
    .join("\n")
}

pub fn desc(tool_count: &str, libraries: &str) -> String {
    format!(
        "01 Client (any MCP client over stdio or HTTP, or the gt-mcp CLI) calls one of {tool_count} tools. \
         03 Resolve maps the name through the registry of {libraries} libraries, then {}. \
         04 Cache and fetch checks the memory LRU and disk cache, then tries {}; the first good hit wins. \
         05 Sanitize filters prompt injection, blocks SSRF and strips boilerplate. 06 BM25 ranks sections against the topic within a token budget. \
         07 The evidence gate requires the topic terms in the source text or reports a miss. 08 The answer returns to the client with ranked excerpts, sources, fetch date and topic coverage. \
         The server runs as a native Rust binary; platforms without a prebuilt binary, or GT_RUNTIME=node, use the Node.js implementation with the same flow and output.",
        RESOLVE_STEPS.join(", then "),
        FETCH_STEPS.join(", ")
    )
}
