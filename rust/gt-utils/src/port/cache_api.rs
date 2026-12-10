//! Sections as the JS objects parseSections returns.

use super::sections::Section;
use serde_json::Value;

pub fn parse(content: &str) -> Vec<Value> {
    let units: Vec<u16> = content.encode_utf16().collect();
    super::sections::parse_sections(&units)
        .iter()
        .map(Section::to_value)
        .collect()
}
