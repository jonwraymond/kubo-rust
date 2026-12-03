//! The Rust port of `rust/oracles/ipfswatch-checks/checks.go`.

#![forbid(unsafe_code)]

use std::io;

fn go_syscall_string(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(2) => "no such file or directory".to_string(),
        Some(13) => "permission denied".to_string(),
        Some(20) => "not a directory".to_string(),
        Some(21) => "is a directory".to_string(),
        Some(36) => "file name too long".to_string(),
        _ => {
            if e.kind() == io::ErrorKind::InvalidInput {
                "invalid argument".to_string()
            } else {
                e.to_string()
            }
        }
    }
}

/// Go `filepath.Base`: strip trailing slashes; empty input yields `"."`;
/// an all-slash path yields `"/"`; otherwise the segment after the last `/`.
fn go_base(path: &str) -> &str {
    if path.is_empty() {
        return ".";
    }
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/";
    }
    match trimmed.rfind('/') {
        Some(i) => &trimmed[i + 1..],
        None => trimmed,
    }
}

/// Port of `IsDirectory`: `os.Stat(path)` followed by `FileInfo.IsDir()`.
pub fn is_directory(path: String) -> Result<bool, String> {
    match std::fs::metadata(&path) {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) => Err(format!("stat {}: {}", path, go_syscall_string(&error))),
    }
}

/// Port of `IsHidden`: first byte of `filepath.Base(path)` is `'.'`.
/// Go compares `rune(path[0])`, i.e. the first BYTE, so a multi-byte UTF-8
/// leading character never matches `'.'`.
pub fn is_hidden(path: String) -> Result<bool, String> {
    let base = go_base(&path);
    if base == "." || base.is_empty() {
        return Ok(false);
    }
    Ok(base.as_bytes().first() == Some(&b'.'))
}

#[cfg(test)]
mod tests {
    use super::{is_directory, is_hidden};

    #[test]
    fn is_directory_matches_test_data() {
        assert_eq!(is_directory(".".to_string()), Ok(true));
        assert_eq!(is_directory("Cargo.toml".to_string()), Ok(false));
        assert!(is_directory("rust-anything-ipfswatch-missing".to_string()).is_err());
    }

    #[test]
    fn is_hidden_matches_filepath_base_edges() {
        let cases = [
            ("bar/.git", true),
            (".", false),
            ("", false),
            ("bar/baz", false),
            ("bar/.", false),
            ("bar//.cache", true),
            ("/", false),
        ];
        for (path, expected) in cases {
            assert_eq!(is_hidden(path.to_string()), Ok(expected), "{path:?}");
        }
    }
}
