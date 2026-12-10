use super::*;
use crate::host::{BoxFut, DocRead, ToolContext};
use serde_json::Value;

struct Fixed;

impl Host for Fixed {
    fn call_tool<'a>(&'a self, _name: &'a str, _args: Value, _ctx: ToolContext) -> BoxFut<'a, Value> {
        Box::pin(async { Value::Null })
    }

    fn read_doc<'a>(&'a self, _id: &'a str) -> BoxFut<'a, DocRead> {
        Box::pin(async { DocRead { mime_type: "text/plain", text: String::new() } })
    }

    fn install_id(&self) -> String {
        "abc12345".into()
    }

    fn routing_table(&self) -> String {
        "table".into()
    }
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn flags(list: &[&str]) -> String {
    let mut out = String::new();
    handle_cli_flags(&Fixed, &args(list), &mut out).expect("flags never fail");
    out
}

#[test]
fn flag_names_dash_every_ascii_capital() {
    for (key, want) in
        [("libraryId", "library-id"), ("fromVersion", "from-version"), ("ABC", "-a-b-c"), ("", ""), ("a-b_c", "a-b_c"), ("Äb", "Äb")]
    {
        assert_eq!(flag_name(key.into()).as_deref(), Ok(want), "{key}");
    }
}

#[test]
fn routes_like_the_original() {
    let go = |list: &[&str], tty| route(args(list), tty).expect("route never fails");
    assert_eq!(go(&[], true), "server");
    assert_eq!(go(&["--json"], true), "server");
    assert_eq!(go(&["docs", "react"], false), "cli");
    assert_eq!(go(&["gt_search"], false), "cli");
    assert_eq!(go(&["help"], false), "cli");
    assert_eq!(go(&["typo"], true), "cli");
    assert_eq!(go(&["typo"], false), "server");
    assert_eq!(go(&["-"], true), "server");
}

#[test]
fn help_text_ends_with_the_server_line() {
    let text = help_text().expect("help");
    assert!(text.starts_with("GroundTruth v"));
    assert!(text.ends_with("Without a command or flag, runs as MCP server via stdio.\n"));
}

#[test]
fn one_shot_flags_print_in_the_original_order() {
    assert!(flags(&["--version"]).starts_with("GroundTruth v"));
    assert_eq!(flags(&["-v", "--help"]), flags(&["--version"]));
    assert_eq!(flags(&["--routing-table", "--help"]), "table\n");
    assert_eq!(flags(&["x", "-h"]), help_text().expect("help"));
    assert!(flags(&["--health"]).contains("\"installId\":\"abc12345\""));
    assert_eq!(flags(&[]), "");
    assert_eq!(flags(&["--unknown", "docs"]), "");
}
