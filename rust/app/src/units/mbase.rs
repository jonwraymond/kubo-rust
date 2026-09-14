//! Glue from the front door to `mbase-rs` (multibase encode/decode/transcode/list).
//! Cases the port does not cover yet go back with `crate::original::run`.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::process::ExitCode;

use clap::ArgMatches;

/// The 21 base names in the exact order `ipfs multibase list` prints them.
const BASES: [&str; 21] = [
    "identity",
    "base2",
    "base32",
    "base32upper",
    "base32pad",
    "base32padupper",
    "base16",
    "base16upper",
    "base36",
    "base36upper",
    "base64",
    "base64pad",
    "base32hexpad",
    "base32hexpadupper",
    "base64url",
    "base64urlpad",
    "base32hex",
    "base32hexupper",
    "base58btc",
    "base58flickr",
    "base256emoji",
];

pub fn run(command: &str, matches: &ArgMatches) -> ExitCode {
    let args: Vec<OsString> = matches
        .get_many::<OsString>("args")
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    // argv after `multibase`: [subcommand, flags…, file?]
    if args.is_empty() {
        return fallback_full(command, &args);
    }
    let sub = args[0].to_string_lossy().to_string();
    let rest = &args[1..];
    match sub.as_str() {
        "list" if rest.is_empty() => {
            for name in BASES {
                println!("{name}");
            }
            ExitCode::SUCCESS
        }
        "encode" => do_encode(command, "encode", rest, false),
        "transcode" => do_encode(command, "transcode", rest, true),
        "decode" => do_decode(command, "decode", rest),
        _ => fallback_full(command, &args),
    }
}

/// Reads the input for encode/decode/transcode: `-` or no file arg reads stdin.
/// Returns `None` when the shape is not covered and the caller should fall back.
fn read_input(
    command: &str,
    sub: &str,
    file: Option<&OsString>,
    rest: &[OsString],
) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    match file {
        None => {
            std::io::stdin().read_to_end(&mut data).ok()?;
        }
        Some(f) if f == "-" => {
            std::io::stdin().read_to_end(&mut data).ok()?;
        }
        Some(f) => {
            let path = std::path::Path::new(f);
            if !path.is_file() {
                // Missing/odd file: the original prints its own lstat error + usage.
                fallback_silent(command, sub, rest);
                return None;
            }
            data = std::fs::read(path).ok()?;
        }
    }
    Some(data)
}

/// `multibase encode` and `multibase transcode`: output is written with NO trailing newline.
fn do_encode(command: &str, sub: &str, rest: &[OsString], transcode: bool) -> ExitCode {
    // Parse -b/--b <name>; anything else falls back.
    let mut base = String::from("base64url");
    let mut file: Option<&OsString> = None;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].to_string_lossy().to_string();
        if arg == "-b" || arg == "--b" {
            if i + 1 >= rest.len() {
                return fallback(command, sub, rest);
            }
            base = rest[i + 1].to_string_lossy().to_string();
            i += 2;
        } else if arg.starts_with("--b=") {
            base = arg[4..].to_string();
            i += 1;
        } else if arg.starts_with('-') && arg != "-" {
            return fallback(command, sub, rest);
        } else {
            if file.is_some() {
                return fallback(command, sub, rest);
            }
            file = Some(&rest[i]);
            i += 1;
        }
    }
    let Some(data) = read_input(command, sub, file, rest) else {
        return ExitCode::FAILURE;
    };
    let encoded_in = if transcode {
        // Transcode: the input is a multibase string; decode first.
        let raw = match mbase_rs::port::decode(String::from_utf8_lossy(&data).to_string()) {
            Ok(raw) => raw,
            Err(e) => {
                eprintln!("Error: failed to decode multibase: {e}");
                return ExitCode::FAILURE;
            }
        };
        raw
    } else {
        data.iter().map(|&b| b as i64).collect()
    };
    match mbase_rs::port::encode(base, encoded_in) {
        Ok(out) => {
            print!("{out}");
            let _ = std::io::stdout().flush();
            ExitCode::SUCCESS
        }
        Err(e) => {
            // The port error already reads "unsupported multibase encoding: <name>".
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `multibase decode`: output is the raw bytes with NO trailing newline.
fn do_decode(command: &str, sub: &str, rest: &[OsString]) -> ExitCode {
    let mut file: Option<&OsString> = None;
    for arg in rest {
        let a = arg.to_string_lossy().to_string();
        if a.starts_with('-') && a != "-" {
            return fallback(command, sub, rest);
        }
        if file.is_some() {
            return fallback(command, sub, rest);
        }
        file = Some(arg);
    }
    let Some(data) = read_input(command, sub, file, rest) else {
        return ExitCode::FAILURE;
    };
    match mbase_rs::port::decode(String::from_utf8_lossy(&data).to_string()) {
        Ok(raw) => {
            let bytes: Vec<u8> = raw.iter().map(|&b| b as u8).collect();
            let _ = std::io::stdout().write_all(&bytes);
            let _ = std::io::stdout().flush();
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Error: failed to decode multibase: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Fallback where the tail already contains the subcommand.
fn fallback_full(command: &str, tail: &[OsString]) -> ExitCode {
    let mut argv: Vec<OsString> = Vec::with_capacity(tail.len() + 1);
    argv.push(OsString::from(command));
    argv.extend(tail.iter().cloned());
    crate::original::run(&argv)
}

/// Fallback where the subcommand is separate from the remaining args.
fn fallback(command: &str, sub: &str, rest: &[OsString]) -> ExitCode {
    let mut argv: Vec<OsString> = Vec::with_capacity(rest.len() + 2);
    argv.push(OsString::from(command));
    argv.push(OsString::from(sub));
    argv.extend(rest.iter().cloned());
    crate::original::run(&argv)
}

/// Fallback after stdin was already consumed: the argv must include the subcommand.
fn fallback_silent(command: &str, sub: &str, rest: &[OsString]) {
    let mut argv: Vec<OsString> = Vec::with_capacity(rest.len() + 2);
    argv.push(OsString::from(command));
    argv.push(OsString::from(sub));
    argv.extend(rest.iter().cloned());
    let _ = crate::original::run(&argv);
}
