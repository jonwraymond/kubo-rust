use std::ffi::OsString;

use clap::{Arg, ArgAction, Command, value_parser};

/// The command `units::dispatch` gets when argv names no subcommand.
pub const ROOT: &str = "kubo";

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
        .arg(rest())
        .subcommand(
            Command::new("add")
                .disable_help_flag(true)
                .arg(
                    Arg::new("cid-version")
                        .long("cid-version")
                        .action(ArgAction::Count),
                )
                .arg(Arg::new("short-q").short('q').action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(Command::new("block").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("bootstrap")
                .disable_help_flag(true)
                .arg(rest()),
        )
        .subcommand(Command::new("cat").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("cid")
                .disable_help_flag(true)
                .arg(Arg::new("short-b").short('b').action(ArgAction::Count))
                .arg(Arg::new("short-v").short('v').action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(
            Command::new("config")
                .disable_help_flag(true)
                .arg(Arg::new("bool").long("bool").action(ArgAction::Count))
                .arg(
                    Arg::new("expand-auto")
                        .long("expand-auto")
                        .action(ArgAction::Count),
                )
                .arg(Arg::new("json").long("json").action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(
            Command::new("diag")
                .disable_help_flag(true)
                .arg(
                    Arg::new("collectors")
                        .long("collectors")
                        .action(ArgAction::Count),
                )
                .arg(
                    Arg::new("profile-time")
                        .long("profile-time")
                        .num_args(1)
                        .action(ArgAction::Append)
                        .value_parser(value_parser!(OsString)),
                )
                .arg(Arg::new("short-o").short('o').action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(
            Command::new("files")
                .disable_help_flag(true)
                .arg(
                    Arg::new("cid-version")
                        .long("cid-version")
                        .action(ArgAction::Count),
                )
                .arg(Arg::new("force").long("force").action(ArgAction::Count))
                .arg(Arg::new("short-r").short('r').action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(Command::new("id").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("init")
                .disable_help_flag(true)
                .arg(
                    Arg::new("profile")
                        .long("profile")
                        .num_args(1)
                        .action(ArgAction::Append)
                        .value_parser(value_parser!(OsString)),
                )
                .arg(rest()),
        )
        .subcommand(Command::new("key").disable_help_flag(true).arg(rest()))
        .subcommand(
            Command::new("multibase")
                .disable_help_flag(true)
                .arg(Arg::new("short-b").short('b').action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(
            Command::new("name")
                .disable_help_flag(true)
                .arg(Arg::new("help").long("help").action(ArgAction::Count))
                .arg(rest()),
        )
        .subcommand(Command::new("repo").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("swarm").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("update").disable_help_flag(true).arg(rest()))
        .subcommand(Command::new("version").disable_help_flag(true).arg(rest()))
}
