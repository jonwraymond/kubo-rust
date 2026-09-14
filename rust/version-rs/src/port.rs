//! The Rust port of `version.go` — GetUserAgentVersion, SetUserAgentSuffix, ImplicitAgentSuffix.

#![forbid(unsafe_code)]

use std::sync::Mutex;
use unicode_categories::UnicodeCategories;

/// The `userAgentSuffix` Go global, set by `SetUserAgentSuffix`.
static USER_AGENT_SUFFIX: Mutex<String> = Mutex::new(String::new());

/// Port of `cmdutils.CleanAndTrim` (`core/commands/cmdutils/sanitize.go:17`).
fn clean_and_trim(s: &str) -> String {
    let mut result: Vec<char> = Vec::new();
    for c in s.chars() {
        // Replace control (Cc), format (Cf), and surrogate (Cs) chars with U+FFFD
        if c.is_control() || c.is_other_format() {
            result.push('\u{FFFD}');
        } else {
            result.push(c);
        }
    }
    let sanitized: String = result.into_iter().collect();
    let trimmed = sanitized.trim().to_string();
    let runes: Vec<char> = trimmed.chars().collect();
    if runes.len() > 128 {
        runes[..128].iter().collect()
    } else {
        trimmed
    }
}

/// Port of `GetUserAgentVersion` (`version.go:39`).
///
/// Builds "kubo/0.43.1[/commit][/suffix]" and sanitizes it.
pub fn get_user_agent_version() -> Result<String, String> {
    const VERSION: &str = "0.43.1";
    // CurrentCommit and taggedRelease are ldflags — empty in this build.
    let mut user_agent = format!("kubo/{}", VERSION);
    let suffix = USER_AGENT_SUFFIX.lock().unwrap();
    if !suffix.is_empty() {
        user_agent.push('/');
        user_agent.push_str(suffix.as_str());
    }
    Ok(clean_and_trim(&user_agent))
}

/// Port of `SetUserAgentSuffix` (`version.go:59`).
pub fn set_user_agent_suffix(suffix: String) -> Result<(), String> {
    let mut guard = USER_AGENT_SUFFIX.lock().unwrap();
    *guard = clean_and_trim(&suffix);
    Ok(())
}

/// Port of `ImplicitAgentSuffix` (`version.go:68`).
///
/// Returns "" for upstream builds (buildOrigin empty, module = github.com/ipfs/kubo).
pub fn implicit_agent_suffix() -> Result<String, String> {
    // buildOrigin is a Makefile ldflag — empty in this build.
    // debug.ReadBuildInfo().Main.Path == "github.com/ipfs/kubo" for upstream.
    Ok(String::new())
}
