//! `src/services/snippets/build-index.ts`: a snippet index for a library, from the best documentation source, with
//! the traversal fallbacks for docs that are a link index with no fenced code.

use crate::hosts::Hosts;
use crate::snippet_store::SnippetIndex;
use gt_core::js::string_units;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::{self, u};
use gt_docs::deep_fetch::{extract_internal_links, rank_links_for_topic};
use gt_docs::deep_fetch_pages::fetch_multiple_pages;
use gt_docs::doc_fetch::fetch_docs_with;
use gt_docs::links::Link;
use gt_docs::llms_index::{is_index_content, rank_index_links};
use gt_docs::sitemap::fetch_sitemap_urls;
use gt_net::http::markdown::fetch_as_markdown_race;
use gt_net::logger::iso_now;
use gt_net::types::{FetchResult, SourceType};
use gt_snippets::port::{extract_snippets, rank_snippets};
use gt_utils::port::sanitize_content;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::LazyLock;

static GITHUB_REPO: LazyLock<Rx> = LazyLock::new(|| fixed(r"github\.com\/([^/]+\/[^/]+)", ""));

/// What a source is indexed under: the library, its version and the snippets so far.
struct Build<'a> {
    library: &'a str,
    version: Option<&'a str>,
    snippets: Vec<Value>,
    seen: HashSet<String>,
}

fn snippet_id(snippet: &Value) -> String {
    snippet.get("id").and_then(Value::as_str).unwrap_or_default().to_string()
}

/// `extractSnippets(sanitizeContent(content), library, url, version)`.
fn extract(build: &Build, content: &str, url: &str) -> Result<Vec<Value>, String> {
    let safe = string_units(&sanitize_content(content.to_owned())?).ok_or("sanitizeContent did not return a string")?;
    extract_snippets(s16::string(&safe), build.library.to_string(), url.to_string(), build.version.map(str::to_string))
}

impl Build<'_> {
    /// Snippets that answer the topic; all snippets when no topic given.
    fn topic_matches(&self, topic: &str) -> Result<usize, String> {
        if s16::trim(&u(topic)).is_empty() {
            return Ok(self.snippets.len());
        }
        let ranked = rank_snippets(Value::Array(self.snippets.clone()), topic.to_string(), None, Some(3.0))?;
        Ok(ranked.len())
    }

    /// Adds the snippets of a page that the index does not hold yet.
    fn collect(&mut self, content: &str, url: &str) -> Result<(), String> {
        for snippet in extract(self, content, url)? {
            if self.seen.insert(snippet_id(&snippet)) {
                self.snippets.push(snippet);
            }
        }
        Ok(())
    }

    fn reseed(&mut self) {
        self.seen = self.snippets.iter().map(snippet_id).collect();
    }
}

/// The README at the version's tag, when the GitHub URL and the version are given and the page has content.
async fn tagged_readme(hosts: &Hosts, version: Option<&str>, github_url: Option<&str>) -> Option<FetchResult> {
    let (version, github_url) = (version.filter(|v| !v.is_empty())?, github_url.filter(|g| !g.is_empty())?);
    let units = u(github_url);
    let repo = s16::string(GITHUB_REPO.find(&units, 0)?.get(&units, 1).filter(|r| !r.is_empty())?);
    let tag = if version.starts_with('v') { version.to_string() } else { format!("v{version}") };
    let url = format!("{}/{repo}/{tag}/README.md", hosts.docs.github_raw);
    let raw = fetch_as_markdown_race(&url).await.filter(|r| r.encode_utf16().count() > 200)?;
    Some(FetchResult { content: raw, url, source_type: SourceType::GithubReadme, content_hash: None, fetched_at: None })
}

/// The docs of the library, else its GitHub README.
async fn first_source(hosts: &Hosts, args: &Args<'_>) -> Option<FetchResult> {
    if let Some(found) = tagged_readme(hosts, args.version, args.github_url).await {
        return Some(found);
    }
    match fetch_docs_with(&hosts.github, args.docs_url, args.llms_txt_url, args.llms_full_txt_url, None).await {
        Ok(found) => Some(found),
        Err(_) => match args.github_url.filter(|g| !g.is_empty()) {
            Some(github) => hosts.github.fetch_content(github, "README.md", true).await,
            None => None,
        },
    }
}

/// The arguments of `buildIndex` that name the sources.
pub struct Args<'a> {
    pub library: &'a str,
    pub version: Option<&'a str>,
    pub docs_url: &'a str,
    pub llms_txt_url: Option<&'a str>,
    pub llms_full_txt_url: Option<&'a str>,
    pub github_url: Option<&'a str>,
    pub topic: &'a str,
}

fn urls_of(links: &[gt_docs::links::ScoredLink]) -> Vec<String> {
    links.iter().map(|l| l.url.clone()).collect()
}

fn unique(urls: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    urls.into_iter().filter(|u| seen.insert(u.clone())).collect()
}

/// Hops 1 and 2: the most topic-relevant child pages of a link index, then the sub-guides of topic landing pages.
async fn follow_links(build: &mut Build<'_>, source: &FetchResult, args: &Args<'_>, seed: &str) -> Result<(), String> {
    let from_index = if is_index_content(&source.content) {
        let base = if source.url.is_empty() { args.docs_url } else { &source.url };
        rank_index_links(&source.content, seed, Some(base), None)?
    } else {
        Vec::new()
    };
    let from_links = urls_of(&rank_links_for_topic(&extract_internal_links(&source.content, args.docs_url), seed)?);
    let candidates: Vec<String> = unique(from_index.into_iter().chain(from_links)).into_iter().take(4).collect();
    if candidates.is_empty() {
        return Ok(());
    }
    build.reseed();
    let pages = fetch_multiple_pages(&candidates, 4.0).await;
    for page in &pages {
        build.collect(&page.content, &page.url)?;
    }
    // Hop 2: topic landing pages are often code-free overviews linking to the concrete sub-guides.
    if build.topic_matches(args.topic)? < 3 && !pages.is_empty() {
        let mut linked = Vec::new();
        for page in &pages {
            let ranked = rank_links_for_topic(&extract_internal_links(&page.content, &page.url), seed)?;
            linked.extend(ranked.into_iter().take(2).map(|l| l.url));
        }
        let secondary: Vec<String> = unique(linked).into_iter().filter(|u| !candidates.contains(u)).take(3).collect();
        for page in fetch_multiple_pages(&secondary, 3.0).await {
            build.collect(&page.content, &page.url)?;
        }
    }
    Ok(())
}

/// Hop 3: JS-rendered sidebars hide most doc links from converted pages; the sitemap lists every page.
async fn follow_sitemap(build: &mut Build<'_>, args: &Args<'_>, seed: &str) -> Result<(), String> {
    let links: Vec<Link> = fetch_sitemap_urls(args.docs_url).await.into_iter().map(|url| Link { text: url.clone(), url }).collect();
    let ranked: Vec<String> = urls_of(&rank_links_for_topic(&links, seed)?).into_iter().take(3).collect();
    if ranked.is_empty() {
        return Ok(());
    }
    build.reseed();
    for page in fetch_multiple_pages(&ranked, 3.0).await {
        build.collect(&page.content, &page.url)?;
    }
    Ok(())
}

/// `buildIndex`: `None` when no source answered. The error is a matcher failure the original throws.
pub async fn build_index(hosts: &Hosts, args: &Args<'_>) -> Result<Option<SnippetIndex>, String> {
    let Some(source) = first_source(hosts, args).await else {
        return Ok(None);
    };
    let mut build = Build { library: args.library, version: args.version, snippets: Vec::new(), seen: HashSet::new() };
    build.snippets = extract(&build, &source.content, &source.url)?;
    let mut source_url = source.url.clone();

    // Landing-page-only docs carry no fenced code; the GitHub README almost always has usage examples.
    if build.snippets.is_empty()
        && source.source_type != SourceType::GithubReadme
        && let Some(github) = args.github_url.filter(|g| !g.is_empty())
        && let Some(readme) = hosts.github.fetch_content(github, "README.md", true).await.filter(|r| !r.content.is_empty())
    {
        let found = extract(&build, &readme.content, &readme.url)?;
        if !found.is_empty() {
            build.snippets = found;
            source_url = readme.url;
        }
    }

    // Framework docs are often a link index with zero fenced code: the snippets live one level down.
    if build.topic_matches(args.topic)? < 3 {
        let seed = if s16::trim(&u(args.topic)).is_empty() { "example usage getting started" } else { args.topic };
        follow_links(&mut build, &source, args, seed).await?;
        if build.topic_matches(args.topic)? < 3 {
            follow_sitemap(&mut build, args, seed).await?;
        }
    }
    Ok(Some(SnippetIndex {
        library: args.library.to_string(),
        version: args.version.map(str::to_string),
        source_url,
        snippets: build.snippets,
        built_at: iso_now(),
    }))
}
