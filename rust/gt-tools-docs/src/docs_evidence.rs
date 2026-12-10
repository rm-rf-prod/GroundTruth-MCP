//! The evidence gate of gt_get_docs (src/tools/docs.ts), the "never generic" guarantee: a topic'd request whose extracted
//! output lacks verifiable topic coverage, or that is a link index, gets ONE forced topic-targeted deep fetch; the
//! better of the two answers stays.

use crate::support::evidence_render::EvidenceSource;
use crate::support::pipeline::{extract, sanitize};
use gt_core::s16::{self, U};
use gt_docs::deep_fetch::deep_fetch_for_topic;
use gt_docs::doc_fetch_cache::source_type_name;
use gt_docs::fetcher::is_index_content;
use gt_net::clock::now_ms;
use gt_net::types::FetchResult;
use gt_utils::evidence_gate::{EvidenceCheck, check_evidence};

/// Elapsed guard: a slow initial pipeline must not stack a second deep fetch on top.
const ESCALATE_WITHIN_MS: f64 = 45_000.0;

/// One pass of the pipeline: the page, its sanitized and extracted text, and the evidence check of that text.
pub struct Pass {
    pub fetch_result: FetchResult,
    pub safe: U,
    pub text: U,
    pub truncated: bool,
    pub evidence: EvidenceCheck,
    pub escalated: bool,
    pub sources_tried: Vec<EvidenceSource>,
}

fn is_index(text: &[u16]) -> bool {
    is_index_content(&s16::string(text))
}

/// Run the forced deep fetch when the pass needs it (a topic, no evidence or an index page, still within the
/// time budget) and keep the deeper answer when it is better.
pub async fn escalate(
    mut pass: Pass,
    topic: &str,
    docs_url: &str,
    url_patterns: Option<&[String]>,
    tokens: f64,
    started_at: f64,
) -> Result<Pass, String> {
    let wants = !topic.is_empty() && (!pass.evidence.ok || is_index(&pass.text));
    if !wants || now_ms() - started_at >= ESCALATE_WITHIN_MS {
        return Ok(pass);
    }
    let was_index = is_index(&pass.text);
    let deeper = deep_fetch_for_topic(
        &pass.fetch_result,
        topic,
        docs_url,
        url_patterns,
        None,
        true,
    )
    .await?;
    pass.escalated = true;
    if deeper.url != pass.fetch_result.url {
        pass.sources_tried.push(EvidenceSource {
            url: deeper.url.clone(),
            source_type: Some(source_type_name(deeper.source_type).to_owned()),
            fetched_at: None,
        });
    }
    let deeper_safe = sanitize(&deeper.content)?;
    let (text, truncated) = extract(&deeper_safe, topic, tokens)?;
    let check = check_evidence(&text, topic)?;
    let better = if was_index {
        !is_index(&text) && check.match_ratio > 0.0
    } else {
        check.ok || check.occurrences > pass.evidence.occurrences
    };
    if better {
        pass.fetch_result = deeper;
        pass.safe = deeper_safe;
        pass.text = text;
        pass.truncated = truncated;
        pass.evidence = check;
    }
    Ok(pass)
}
