//! Port of `src/cli/commands.ts`: the command table and the routing decision. Plain data.

pub struct Command {
    pub name: &'static str,
    pub tool: &'static str,
    pub aliases: &'static [&'static str],
    /// Input keys filled from bare words, in order. A leading "..." takes all remaining words.
    pub positionals: &'static [&'static str],
}

const fn c(name: &'static str, tool: &'static str, aliases: &'static [&'static str], positionals: &'static [&'static str]) -> Command {
    Command { name, tool, aliases, positionals }
}

pub static COMMANDS: [Command; 14] = [
    c("dispatch", "gt_dispatch", &["ask"], &["...query"]),
    c("resolve", "gt_resolve_library", &[], &["libraryName", "...query"]),
    c("docs", "gt_get_docs", &["get-docs"], &["libraryId", "...topic"]),
    c("best-practices", "gt_best_practices", &["bp"], &["libraryId", "...topic"]),
    c("scan", "gt_auto_scan", &["auto-scan"], &["projectPath"]),
    c("search", "gt_search", &[], &["...query"]),
    c("audit", "gt_audit", &[], &["projectPath"]),
    c("changelog", "gt_changelog", &[], &["libraryId", "version"]),
    c("compat", "gt_compat", &[], &["...feature"]),
    c("compare", "gt_compare", &[], &["...libraries"]),
    c("examples", "gt_examples", &[], &["library", "...pattern"]),
    c("migrate", "gt_migration", &["migration"], &["libraryId", "fromVersion", "toVersion"]),
    c("batch", "gt_batch_resolve", &["batch-resolve"], &["...libraryNames"]),
    c("snippets", "gt_snippets", &[], &["libraryId", "...topic"]),
];

/// Commands that are not a single tool.
pub const META: [&str; 3] = ["tools", "call", "help"];

pub fn is_meta(word: &str) -> bool {
    META.contains(&word)
}

/// Look a command up by name, alias or tool name.
pub fn find_command(word: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == word || c.tool == word || c.aliases.contains(&word))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Cli,
    Server,
}

/// No arguments or a leading flag keeps the server path. An unknown bare word goes to the CLI only at a
/// terminal (so a typo fails fast); MCP clients pipe stdin and keep the server.
pub fn route(args: &[String], stdin_is_tty: bool) -> Route {
    let Some(first) = args.first() else {
        return Route::Server;
    };
    if first.starts_with('-') {
        return Route::Server;
    }
    if find_command(first).is_some() || is_meta(first) || stdin_is_tty { Route::Cli } else { Route::Server }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(args: &[&str], tty: bool) -> Route {
        route(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>(), tty)
    }

    #[test]
    fn routing() {
        assert_eq!(r(&[], true), Route::Server);
        assert_eq!(r(&["--version"], true), Route::Server);
        assert_eq!(r(&["docs", "x"], false), Route::Cli);
        assert_eq!(r(&["gt_search"], false), Route::Cli);
        assert_eq!(r(&["help"], false), Route::Cli);
        assert_eq!(r(&["nope"], false), Route::Server);
        assert_eq!(r(&["nope"], true), Route::Cli);
    }
}
