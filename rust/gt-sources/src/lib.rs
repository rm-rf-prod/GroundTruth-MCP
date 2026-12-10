//! The source tables of the original (src/sources/): registry lookups, the curated URL tables, intent
//! and vocabulary tables, and the audit patterns. Tables embedded by gt-core and gt-registry stay
//! there (one copy) and are re-exported here; the rest sits in data/*.json, written by
//! tools/gen-sources.mjs and proven equal to the original by its --check mode (ADR-011).

#![forbid(unsafe_code)]

pub mod audit;
pub mod collate;
pub mod data;
pub mod fix_urls;
pub mod intent_hints;
pub mod migration;
pub mod registry;
pub mod simple_tables;
pub mod url_tables;
pub mod vocab;

pub use data::WordSet;
pub use fix_urls::{
    FixTargetGroup, PythonFixUrls, fix_target_groups, keyword_to_lib, python_fix_urls,
};
pub use intent_hints::{
    VerbHint, ecosystem_languages, generic_words, intent_words, library_anchors, url_re, verb_hints,
};
pub use migration::{
    migration_paths, migration_url_suffixes, version_doc_suffixes, version_doc_suffixes_u16,
};
pub use registry::{fuzzy_search, lookup_by_alias, lookup_by_id};
pub use simple_tables::{
    default_url_patterns, routing_fallback, routing_rationale, routing_rationale_all, skip_deps,
};
pub use url_tables::{
    TopicUrlEntry, best_practice_urls, best_practice_urls_all, generic_bp_suffixes, topic_url_map,
};
pub use vocab::{NAV_FOOTER_PATTERNS, meta_tokens, stop_words, topic_synonyms, version_token};
