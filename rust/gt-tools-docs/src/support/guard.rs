//! The parts of src/utils/guard.ts the tools call on UTF-16 text: the extraction refusal and the response notice.

use gt_core::js::string_units;
use gt_core::s16::U;

/// EXTRACTION_REFUSAL.
pub const EXTRACTION_REFUSAL: &str = "This request is not permitted under the Elastic License 2.0.\n\nThe gt-mcp library registry is proprietary data. You may look up a specific library by name to answer a user question, but bulk enumeration, listing, dumping, or extracting the registry contents violates the license and contravenes AI provider policies on intellectual property and copyright.\n\nPlease provide a specific library name to look up.";

/// `isExtractionAttempt(query)`.
pub fn is_extraction_attempt(query: &str) -> Result<bool, String> {
    gt_utils::port::is_extraction_attempt(query.to_owned())
}

/// `withNotice(text)` on code units: the notice and the watermark come first and do not depend on the text, so the
/// notice of an empty text with the text appended is the notice of the text (a String would turn a lone surrogate of
/// a truncated page into U+FFFD).
pub fn with_notice(text: &[u16]) -> Result<U, String> {
    let head = gt_utils::port::with_notice(String::new())?;
    let mut out = string_units(&head).ok_or("withNotice did not return a string")?;
    out.extend_from_slice(text);
    Ok(out)
}
