//! The `library-docs` resource of src/server/resources.ts.

use gt_net::constants::default_token_limit;
use gt_server::host::DocRead;
use gt_sources::registry::{lookup_by_alias, lookup_by_id};
use gt_tools_audit::support::extract::relevant_text;
use gt_tools_docs::support::guard::with_notice;
use serde_json::Value;

fn plain(text: String) -> DocRead {
    DocRead {
        mime_type: "text/plain",
        text,
    }
}

async fn fetch(entry: &Value) -> Result<String, String> {
    let field = |key: &str| entry.get(key).and_then(Value::as_str);
    let result = gt_docs::doc_fetch::fetch_docs(
        field("docsUrl").unwrap_or_default(),
        field("llmsTxtUrl"),
        field("llmsFullTxtUrl"),
        None,
    )
    .await?;
    let text = relevant_text(&result.content, "", default_token_limit())?;
    Ok(String::from_utf16_lossy(&with_notice(&text)?))
}

/// An unknown id and a failed fetch are answers too, never errors (the original catches everything).
pub async fn read_doc(library_id: &str) -> DocRead {
    let Some(entry) = lookup_by_id(library_id).or_else(|| lookup_by_alias(library_id)) else {
        return plain(format!("Library not found: {library_id}"));
    };
    match fetch(entry).await {
        Ok(text) => DocRead {
            mime_type: "text/markdown",
            text,
        },
        Err(_) => {
            let name = entry
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            plain(format!("Failed to fetch docs for {name}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::read_doc;

    #[tokio::test]
    async fn unknown_library_is_a_plain_answer() {
        let doc = read_doc("no/such-library-xyz").await;
        assert_eq!(doc.mime_type, "text/plain");
        assert_eq!(doc.text, "Library not found: no/such-library-xyz");
    }
}
