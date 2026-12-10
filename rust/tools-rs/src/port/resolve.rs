//! `src/tools/docs-resolve.ts` and `snippets-resolve.ts`: libraryIds to registry entries and fetch targets.

use super::jsv::{read, truthy, undef};
use gt_core::js;
use gt_sources::lookup_by_id;
use gt_tools_audit::support::entry::Entry;
use gt_tools_docs::docs_resolve::{self, Resolved};
use gt_tools_docs::snippets_resolve::{self, SnippetResolved};
use serde_json::{Map, Value};

/// The registry's own JSON of an entry the logic crate found.
pub(super) fn entry_value(entry: Entry) -> Value {
    // INFALLIBLE: the entry came out of the registry, whose ids are unique.
    lookup_by_id(entry.id()).cloned().unwrap_or_else(undef)
}

fn optional(url: Option<String>) -> Value {
    url.map_or_else(undef, Value::String)
}

fn object(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect::<Map<_, _>>(),
    )
}

/// Port of `resolveLibraryFromId` (`src/tools/docs-resolve.ts:13`).
pub fn resolve_library_from_id(library_id: String) -> Result<Option<Value>, String> {
    Ok(docs_resolve::resolve_library_from_id(&library_id).map(entry_value))
}

/// Port of `isValidPackageName` (`src/tools/docs-resolve.ts:24`).
pub fn is_valid_package_name(pkg: String) -> Result<bool, String> {
    Ok(docs_resolve::is_valid_package_name(&pkg))
}

/// Port of `resolveDocsTarget` (`src/tools/docs-resolve.ts:35`).
pub async fn resolve_docs_target(
    library_id: String,
    entry: Option<Value>,
) -> Result<Value, String> {
    if let Some(entry) = entry.filter(|e| !js::is_undefined(e) && truthy(Some(e))) {
        return Ok(object(vec![
            ("docsUrl", read(&entry, "docsUrl")?),
            ("llmsTxtUrl", read(&entry, "llmsTxtUrl")?),
            ("llmsFullTxtUrl", read(&entry, "llmsFullTxtUrl")?),
            ("githubUrl", read(&entry, "githubUrl")?),
            ("displayName", read(&entry, "name")?),
        ]));
    }
    Ok(match docs_resolve::resolve_docs_target(&library_id, None) {
        Resolved::Message(message) => Value::String(message),
        Resolved::Target(t) => object(vec![
            ("llmsTxtUrl", undef()),
            ("llmsFullTxtUrl", undef()),
            ("githubUrl", undef()),
            ("docsUrl", Value::String(t.docs_url)),
            ("displayName", Value::String(t.display_name)),
        ]),
    })
}

/// Port of `resolveLibraryEntry` (`src/tools/snippets-resolve.ts:14`).
pub fn resolve_library_entry(library_id: String) -> Result<Value, String> {
    Ok(snippets_resolve::resolve_library_entry(&library_id).map_or_else(undef, entry_value))
}

/// Port of `resolveSnippetTarget` (`src/tools/snippets-resolve.ts:22`).
pub fn resolve_snippet_target(library_id: String) -> Result<Value, String> {
    let from_registry = snippets_resolve::resolve_library_entry(&library_id).is_some();
    Ok(
        match snippets_resolve::resolve_snippet_target(&library_id) {
            SnippetResolved::Message(message) => Value::String(message),
            SnippetResolved::Target(t) if from_registry => object(vec![
                ("library", Value::String(t.library)),
                ("displayName", Value::String(t.display_name)),
                ("docsUrl", Value::String(t.docs_url)),
                ("llmsTxtUrl", optional(t.llms_txt_url)),
                ("llmsFullTxtUrl", optional(t.llms_full_txt_url)),
                ("githubUrl", optional(t.github_url)),
            ]),
            SnippetResolved::Target(t) => object(vec![
                ("llmsTxtUrl", undef()),
                ("llmsFullTxtUrl", undef()),
                ("githubUrl", undef()),
                ("library", Value::String(t.library)),
                ("docsUrl", Value::String(t.docs_url)),
                ("displayName", Value::String(t.display_name)),
            ]),
        },
    )
}
