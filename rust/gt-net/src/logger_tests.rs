use crate::config::{LogFormat, LogLevel};
use crate::logger::*;
use serde_json::json;

const TEXT: LogSettings = LogSettings {
    level: LogLevel::Info,
    format: LogFormat::Text,
};
const JSON: LogSettings = LogSettings {
    level: LogLevel::Debug,
    format: LogFormat::Json,
};

#[test]
fn the_text_format_matches_the_recorded_cases() {
    let entry = LogEntry::warn("tryFetch.exhausted")
        .field("url", "https://react.dev/learn/hllo-wrld")
        .field("attempts", 1)
        .field("error", "fetch failed");
    assert_eq!(
        render(&entry, TEXT, "").unwrap(),
        "[warn] tryFetch.exhausted url=https://react.dev/learn/hllo-wrld attempts=1 error=fetch failed"
    );
    let end = LogEntry::info("tool.end")
        .field("tool", "gt_get_docs")
        .field("requestId", "ab12cd34")
        .field("durationMs", 12)
        .field("cacheHit", false)
        .field("resolved", false);
    assert_eq!(
        render(&end, TEXT, "").unwrap(),
        "[info] tool.end tool=gt_get_docs req=ab12cd34 12ms cache=miss resolved=false"
    );
}

#[test]
fn known_fields_keep_their_place_whatever_the_insertion_order() {
    let entry = LogEntry::info("m")
        .field("cacheHit", true)
        .field("x", json!({"a": [1, 2.5, null]}))
        .field("durationMs", 3.5)
        .field("tool", "t");
    assert_eq!(
        render(&entry, TEXT, "").unwrap(),
        "[info] m tool=t 3.5ms cache=hit x={\"a\":[1,2.5,null]}"
    );
}

#[test]
fn falsy_tool_and_request_id_are_left_out_and_line_breaks_collapse() {
    let entry = LogEntry::warn("a\r\nb")
        .field("tool", "")
        .field("requestId", 0)
        .field("error", "x\n\n\ny\rz");
    assert_eq!(render(&entry, TEXT, "").unwrap(), "[warn] a b error=x y z");
}

#[test]
fn the_level_filter_drops_lower_entries() {
    assert!(render(&LogEntry::debug("x"), TEXT, "").is_none());
    assert!(render(&LogEntry::info("x"), TEXT, "").is_some());
    let errors = LogSettings {
        level: LogLevel::Error,
        format: LogFormat::Text,
    };
    assert!(render(&LogEntry::warn("x"), errors, "").is_none());
    assert!(render(&LogEntry::error("x"), errors, "").is_some());
}

#[test]
fn the_json_format_puts_ts_level_msg_first_then_fields_in_order() {
    let entry = LogEntry::error("tool.error")
        .field("tool", "gt_x")
        .field("durationMs", 7)
        .field("cacheHit", true)
        .field("error", "bad \"q\"");
    let line = render(&entry, JSON, "2026-12-09T10:00:00.000Z").unwrap();
    assert_eq!(
        line,
        "{\"ts\":\"2026-12-09T10:00:00.000Z\",\"level\":\"error\",\"msg\":\"tool.error\",\"tool\":\"gt_x\",\"durationMs\":7,\"cacheHit\":true,\"error\":\"bad \\\"q\\\"\"}"
    );
}

#[test]
fn iso_time_has_millisecond_precision() {
    let ts = iso_now();
    assert_eq!(ts.len(), 24);
    assert!(ts.ends_with('Z') && ts.as_bytes()[10] == b'T' && ts.as_bytes()[19] == b'.');
}
