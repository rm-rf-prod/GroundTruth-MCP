use std::ffi::OsString;

use clap::{Arg, ArgAction, Command, value_parser};

/// The command `units::dispatch` gets when argv names no subcommand.
pub const ROOT: &str = "gt-mcp";

fn rest() -> Arg {
    Arg::new("args")
        .num_args(0..)
        .trailing_var_arg(true)
        .allow_hyphen_values(true)
        .value_parser(value_parser!(OsString))
}

/// Routes argv to a command. Anything this parser rejects runs the original, so it never
/// has to match every way the original accepts its arguments.
pub fn command() -> Command {
    Command::new(ROOT)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
        .args_conflicts_with_subcommands(true)
        .arg(Arg::new("bogus").long("bogus").action(ArgAction::Count))
        .arg(Arg::new("help").long("help").action(ArgAction::Count))
        .arg(
            Arg::new("routing-table")
                .long("routing-table")
                .action(ArgAction::Count),
        )
        .arg(Arg::new("short-h").short('h').action(ArgAction::Count))
        .arg(Arg::new("short-v").short('v').action(ArgAction::Count))
        .arg(Arg::new("version").long("version").action(ArgAction::Count))
        .arg(rest())
        .subcommand(Command::new("ask").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("audit").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("batch").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("best-practices")
                .disable_help_flag(true)
                .arg(rest()),
        )
        .subcommand(Command::new("bp").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("call")
                .disable_help_flag(true)
                .arg(Arg::new("json").long("json").action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(
            Command::new("changelog")
                .disable_help_flag(true)
                .arg(rest()),
        )
        .subcommand(Command::new("compare").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("compat").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("dispatch").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("docs")
                .disable_help_flag(true)
                .arg(Arg::new("help").long("help").action(ArgAction::Count))
                .arg(Arg::new("json").long("json").action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(Command::new("examples").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("get-docs").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("help").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("migrate").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("nope").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("resolve").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("scan").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("search").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("snippets").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("tools")
                .disable_help_flag(true)
                .arg(Arg::new("json").long("json").action(ArgAction::Count))
                .arg(rest()),
        )
}
