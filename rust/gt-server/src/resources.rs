//! Port of `src/server/resources.ts`: the registry listing and `gt://docs/{+libraryId}`.

use serde_json::{Value, json};
use url::Url;

use crate::host::Host;
use crate::jsonrpc::{INVALID_PARAMS, RpcError};

const REGISTRY_URI: &str = "gt://registry";
const DOCS_PREFIX: &str = "gt://docs/";

fn registry_text() -> String {
    let rows: Vec<Value> =
        gt_registry::entries().iter().map(|e| json!({"id": e["id"], "name": e["name"], "docsUrl": e["docsUrl"]})).collect();
    // INFALLIBLE: a Value always serializes.
    serde_json::to_string_pretty(&rows).unwrap_or_default()
}

/// What a read will do once the URI is known to be valid.
pub enum Read {
    Done(Value),
    Doc { href: String, library_id: String },
}

/// Resolve a `resources/read` URI. A docs read needs the Host, so it is returned for the caller to await.
pub fn resolve(uri: &str) -> Result<Read, RpcError> {
    let Ok(url) = Url::parse(uri) else {
        return Err(
            RpcError::new(INVALID_PARAMS, format!("Resource URI {uri} is invalid")).with_data(json!({"uri": uri, "reason": "invalid_uri"}))
        );
    };
    let href = url.as_str();
    if href == REGISTRY_URI {
        return Ok(Read::Done(json!({"contents": [{"uri": REGISTRY_URI, "mimeType": "application/json", "text": registry_text()}]})));
    }
    // The template's reserved expansion matches anything after the prefix, slashes included.
    match href.strip_prefix(DOCS_PREFIX).filter(|rest| !rest.is_empty()) {
        Some(rest) => Ok(Read::Doc { href: href.to_string(), library_id: rest.to_string() }),
        None => Err(RpcError::new(INVALID_PARAMS, format!("Resource not found: {uri}")).with_data(json!({"uri": uri}))),
    }
}

pub async fn read_doc(host: &dyn Host, href: &str, library_id: &str) -> Value {
    let doc = host.read_doc(library_id).await;
    json!({"contents": [{"uri": href, "mimeType": doc.mime_type, "text": doc.text}]})
}
