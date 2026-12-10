//! `src/services/best-practices/escalate.ts`: verify the extracted output covers the topic, and force one
//! topic-targeted deep fetch when it does not.

use super::extracted;
use gt_core::s16::{self, U};
use gt_docs::deep_fetch::deep_fetch_for_topic;
use gt_docs::doc_fetch_cache::source_type_name;
use gt_docs::fetcher::is_index_content;
use gt_net::types::{FetchResult, SourceType};
use gt_utils::evidence_gate::{EvidenceCheck, check_evidence};

/// `EscalationInput`.
pub struct EscalationInput<'a> {
    pub text: U,
    pub source_url: String,
    pub truncated: bool,
    pub source_type: String,
    pub topic: &'a str,
    pub docs_url: &'a str,
    pub tokens: f64,
    /// Registry `{slug}` URL patterns for the topic-URL guesses of the deep fetch.
    pub url_patterns: Option<&'a [String]>,
}

/// `EscalationResult`: `extra_source` is the URL and source type of the deeper page, when it differs.
#[derive(Debug)]
pub struct EscalationResult {
    pub text: U,
    pub source_url: String,
    pub truncated: bool,
    pub source_type: String,
    pub evidence: EvidenceCheck,
    pub escalated: bool,
    pub extra_source: Option<(String, String)>,
}

fn is_index(text: &[u16]) -> bool {
    is_index_content(&s16::string(text))
}

/// Verify the extracted output actually covers the topic, and force one topic-targeted deep fetch when it does not.
/// Escalation also fires when the "content" is still a link index: a directory page can pass token checks via link
/// text while answering nothing. The deeper result is only adopted when it is measurably better, so a failed
/// escalation never degrades the answer. The error is a failure the original throws.
pub async fn escalate_weak_evidence(input: EscalationInput<'_>) -> Result<EscalationResult, String> {
    let topic = input.topic;
    let evidence = check_evidence(&input.text, topic)?;
    let was_index = is_index(&input.text);
    let mut result = EscalationResult {
        text: input.text,
        source_url: input.source_url,
        truncated: input.truncated,
        source_type: input.source_type,
        evidence,
        escalated: false,
        extra_source: None,
    };
    if topic.is_empty() || (result.evidence.ok && !was_index) {
        return Ok(result);
    }
    let start = FetchResult {
        content: s16::string(&result.text),
        url: result.source_url.clone(),
        source_type: SourceType::DeepFetch,
        content_hash: None,
        fetched_at: None,
    };
    let deeper = deep_fetch_for_topic(&start, topic, input.docs_url, input.url_patterns, None, true).await?;
    result.escalated = true;
    if deeper.url != result.source_url {
        result.extra_source = Some((deeper.url.clone(), source_type_name(deeper.source_type).to_owned()));
    }
    let (text, truncated) = extracted(&deeper.content, topic, input.tokens)?;
    let check = check_evidence(&text, topic)?;
    let improved = check.ok || check.occurrences > result.evidence.occurrences || (was_index && !is_index(&text));
    let regressed_to_index = is_index(&text) && !was_index;
    if improved && !regressed_to_index {
        result.text = text;
        result.source_url = deeper.url;
        result.truncated = truncated;
        result.evidence = check;
        result.source_type = source_type_name(deeper.source_type).to_owned();
    }
    Ok(result)
}
