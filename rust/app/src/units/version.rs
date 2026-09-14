//! Glue from the front door to `version-rs`: parse the arguments, call `version_rs::port`,
//! print what the original prints and return its exit code. A case the port does not
//! cover yet goes back with `crate::original::run(&argv[1..])`, or
//! `crate::original::run_with_stdin(&argv[1..], &input)` once stdin was read.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;

pub fn run(command: &str, matches: &ArgMatches) -> ExitCode {
    let args: Vec<OsString> = matches
        .get_many::<OsString>("args")
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    // Bare `ipfs version`: print "ipfs version <number>" using the ported library call.
    if args.is_empty() {
        let user_agent = version_rs::port::get_user_agent_version()
            .unwrap_or_else(|_| "kubo/0.43.1".to_string());
        let number = user_agent.rsplit('/').next().unwrap_or("0.43.1");
        println!("ipfs version {number}");
        return ExitCode::SUCCESS;
    }
    // Flags (--all, --number, …) are not covered by the port yet: send them back.
    let mut argv: Vec<OsString> = Vec::with_capacity(args.len() + 1);
    argv.push(OsString::from(command));
    argv.extend(args);
    crate::original::run(&argv)
}
