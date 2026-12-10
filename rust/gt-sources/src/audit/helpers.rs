//! What src/sources/audit-patterns.ts builds above the table: the security-pattern names joined at
//! runtime (S), and the four regexes made from them. Their sources come from data/audit_patterns.json
//! (written by tools/gen-sources.mjs, which evaluates the original's lines for them).

use crate::data::{load, rx, text};
use gt_core::rx::Rx;
use serde_json::Value;
use std::sync::LazyLock;

pub(super) static DATA: LazyLock<Value> = LazyLock::new(|| {
    load(
        "audit_patterns",
        include_str!("../../data/audit_patterns.json"),
    )
});

/// `S`: the identifiers built at runtime so static scanners do not flag this table.
pub struct SecurityNames {
    pub dsi_h: String,
    pub dyn_exec: String,
    pub dyn_exec_fn: String,
    pub cmd_run: String,
    pub cmd_fork: String,
}

static NAMES: LazyLock<SecurityNames> = LazyLock::new(|| {
    let s = &DATA["s"];
    let get = |k: &str| text("audit_patterns", &s[k]);
    SecurityNames {
        dsi_h: get("dsiH"),
        dyn_exec: get("dynExec"),
        dyn_exec_fn: get("dynExecFn"),
        cmd_run: get("cmdRun"),
        cmd_fork: get("cmdFork"),
    }
});

fn regex(key: &str) -> Rx {
    rx("audit_patterns", &DATA["regexes"][key])
}

static DYNAMIC_CODE: LazyLock<Rx> = LazyLock::new(|| regex("dynamicCode"));
static DSIN: LazyLock<Rx> = LazyLock::new(|| regex("dsin"));
static CMD_INJECT: LazyLock<Rx> = LazyLock::new(|| regex("cmdInject"));
static FS_USER_INPUT: LazyLock<Rx> = LazyLock::new(|| regex("fsUserInput"));

/// `S`.
pub fn security_names() -> &'static SecurityNames {
    &NAMES
}

/// DYNAMIC_CODE_RE.
pub fn dynamic_code() -> &'static Rx {
    &DYNAMIC_CODE
}

/// DSIN_RE.
pub fn dsin() -> &'static Rx {
    &DSIN
}

/// CMD_INJECT_RE.
pub fn cmd_inject() -> &'static Rx {
    &CMD_INJECT
}

/// FS_USER_INPUT_RE (not exported by the original).
pub fn fs_user_input() -> &'static Rx {
    &FS_USER_INPUT
}
