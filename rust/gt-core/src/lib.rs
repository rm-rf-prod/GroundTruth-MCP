//! Code the unit crates (snippets-rs, utils-rs, evidence-rs, html-rs) share, and the app lifted
//! from them: the regex layer (ADR-009, ADR-012), JS value helpers, tokenize, html, tables and
//! their data in `data/` (written by utils-rs/tools/gen-data.mjs).

#![forbid(unsafe_code)]

pub mod entities;
pub mod evidence;
#[cfg(any(test, feature = "test-support"))]
pub mod hardening_inputs;
pub mod html_clean;
pub mod html_links;
pub mod html_main;
pub mod html_noise;
pub mod intent_tables;
pub mod js;
pub mod jsnum;
pub mod json_js;
pub mod json_masked;
pub mod jsval;
pub mod notebook;
pub mod re_assert;
pub mod re_astral;
pub mod re_check;
pub mod re_class;
#[cfg(test)]
mod re_corpus;
pub mod re_find;
pub mod re_first;
pub mod re_group;
pub mod re_memo;
pub mod re_parse;
pub mod re_prog;
pub mod re_repeat;
pub mod re_run;
pub mod re_scan;
pub mod re_set;
pub mod re_state;
pub mod re_straight;
#[cfg(test)]
mod re_tests;
pub mod rx;
pub mod rx_cache;
pub mod rx_ops;
pub mod s16;
mod s16_conv;
pub mod scan16;
pub mod scan16_lines;
pub mod tables;
pub mod tokenize;
pub mod utf16;
pub mod version_text;
pub mod vocab;

/// `SERVER_VERSION` of `src/constants.ts`: the `version` of package.json, read by build.rs.
pub const SERVER_VERSION: &str = env!("GT_SERVER_VERSION");
