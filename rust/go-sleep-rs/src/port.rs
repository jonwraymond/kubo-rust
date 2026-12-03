//! The Rust port of `rust/oracles/go-sleep/go-sleep.go`.
//!
//! The Go original is a package-main helper (`test/dependencies/go-sleep`) whose observable
//! behavior is argv length, a `time.ParseDuration` call, `time.Sleep`, stderr text and the
//! `os.Exit(-1)` status. The oracle flattens that to a deterministic envelope; the parser port
//! lives in [`duration`].

#![forbid(unsafe_code)]

mod duration;

fn usage(argv0: &str) -> String {
    format!(
        "Usage: {argv0} <duration>\nValid time units are \"ns\", \"us\" (or \"µs\"), \"ms\", \"s\", \"m\", \"h\".\nSee https://godoc.org/time#ParseDuration for more.\n"
    )
}

/// Port of `Run` (`rust/oracles/go-sleep/go-sleep.go:15`).
pub fn run(argv0: String, duration: String, argc: i64) -> Result<String, String> {
    let (exit, sleep, stderr) = if argc != 2 {
        (255, 0, usage(&argv0))
    } else {
        match duration::parse(&duration) {
            Ok(ns) => (0, ns, String::new()),
            Err(err) => (
                255,
                0,
                format!("Could not parse duration: {err}\n{}", usage(&argv0)),
            ),
        }
    };
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut hex = String::with_capacity(stderr.len() * 2);
    for &b in stderr.as_bytes() {
        hex.push(HEX[(b >> 4) as usize] as char);
        hex.push(HEX[(b & 15) as usize] as char);
    }
    Ok(format!(
        "exit={exit}\nsleep_ns={sleep}\nstdout_hex=\nstderr_hex={hex}"
    ))
}
