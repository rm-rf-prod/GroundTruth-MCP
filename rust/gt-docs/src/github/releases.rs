//! The release notes of `src/services/github.ts`: recent stable releases of a repo as markdown.

use super::{GitHubApi, refs};
use gt_core::json_js::parse;
use gt_core::jsval::{prop, template, truthy};
use gt_core::s16::{self, U, u};
use gt_net::http::request::github_auth_headers;
use gt_net::logger::{LogEntry, log};
use serde_json::Value;

/// What a thrown TypeError says, without its class prefix (`err.message`).
fn message_of(error: String) -> String {
    error
        .strip_prefix("TypeError: ")
        .map_or_else(|| error.clone(), str::to_string)
}

fn nullish(value: Option<&Value>) -> bool {
    matches!(value, None | Some(Value::Null))
}

/// `value.slice(0, n)` of a string or an array; anything else has no `slice`.
fn slice(value: &Value, n: usize, source: &str) -> Result<U, String> {
    match value {
        Value::String(text) => Ok(s16::head(&u(text), n).to_vec()),
        Value::Array(items) => Ok(template(Some(&Value::Array(
            items.iter().take(n).cloned().collect(),
        )))),
        _ => Err(format!("{source}.slice is not a function")),
    }
}

/// Prereleases and drafts are left out, three stable releases kept; with no stable one, three non-draft ones
/// (some libs ship canary-only between major releases).
fn render(releases: &[Value]) -> Result<Option<String>, String> {
    let mut stable: Vec<&Value> = Vec::new();
    for release in releases {
        if !truthy(prop(release, "prerelease").map_err(message_of)?)
            && !truthy(prop(release, "draft").map_err(message_of)?)
        {
            stable.push(release);
        }
    }
    stable.truncate(3);
    if stable.is_empty() {
        for release in releases {
            if !truthy(prop(release, "draft").map_err(message_of)?) {
                stable.push(release);
            }
        }
        stable.truncate(3);
    }
    if stable.is_empty() {
        return Ok(None);
    }
    let mut lines: Vec<U> = vec![u("## Recent Releases\n")];
    for release in stable {
        let field = |key: &str| prop(release, key).map_err(message_of);
        let label = [field("tag_name")?, field("name")?]
            .into_iter()
            .find(|v| !nullish(*v))
            .flatten();
        let mut tag = label.map_or_else(|| u("Release"), |v| template(Some(v)));
        if truthy(field("prerelease")?) {
            tag.extend(u(" _(prerelease)_"));
        }
        lines.push([u("### "), tag].concat());
        if let Some(published) = field("published_at")?.filter(|v| truthy(Some(v))) {
            lines.push(
                [
                    u("_Published: "),
                    slice(published, 10, "r.published_at")?,
                    u("_"),
                ]
                .concat(),
            );
        }
        if let Some(body) = field("body")?.filter(|v| truthy(Some(v))) {
            lines.push(slice(body, 2000, "r.body")?);
        }
        lines.push(Vec::new());
    }
    let refs: Vec<&[u16]> = lines.iter().map(Vec::as_slice).collect();
    Ok(Some(s16::string(&s16::join(&refs, "\n"))))
}

impl GitHubApi {
    /// The recent releases of `repo_path`; any failure is logged at debug level and answers `None`.
    pub(super) async fn release_notes(&self, repo_path: &str) -> Option<String> {
        match self.release_notes_or_error(repo_path).await {
            Ok(notes) => notes,
            Err(error) => {
                log(LogEntry::debug("fetchGitHubReleases.error")
                    .field("repo", repo_path)
                    .field("error", error));
                None
            }
        }
    }

    async fn release_notes_or_error(&self, repo_path: &str) -> Result<Option<String>, String> {
        // The API has no server-side prerelease filter: a window is fetched and filtered here. Canary-heavy
        // projects (Next.js, etc.) can have the top 3 entries all be prereleases, so fetch 30 (the API default).
        let url = format!("{}/repos/{repo_path}/releases?per_page=30", self.api);
        let auth = github_auth_headers();
        let body = self
            .api_get(&url, &refs(&auth))
            .await
            .map_err(|e| e.message().to_string())?;
        let Some(body) = body.filter(|body| !body.is_empty()) else {
            return Ok(None);
        };
        let parsed = parse(&body).ok_or_else(|| "Unexpected token in JSON".to_string())?;
        match &*parsed {
            Value::Array(releases) if !releases.is_empty() => render(releases),
            _ => Ok(None),
        }
    }
}
