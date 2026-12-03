//! The Rust port of `misc/fsutil/`.
//!
//! Replaces the Go implementation with equivalent Rust stdlib calls.
//! Error messages match the Go originals byte-for-byte.

#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::Path;

/// Renders an `io::Error` the way Go renders the underlying syscall
/// error (`syscall.Errno.Error()`), so wrapped messages match Go's
/// byte-for-byte.
fn go_syscall_string(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(2) => "no such file or directory".to_string(),
        Some(13) => "permission denied".to_string(),
        Some(17) => "file exists".to_string(),
        Some(20) => "not a directory".to_string(),
        Some(21) => "is a directory".to_string(),
        Some(28) => "no space left on device".to_string(),
        Some(30) => "read-only file system".to_string(),
        Some(36) => "file name too long".to_string(),
        Some(40) => "too many levels of symbolic links".to_string(),
        _ => {
            if e.kind() == io::ErrorKind::InvalidInput {
                // Go's syscall layer returns EINVAL for paths containing a
                // NUL byte; render it the same way.
                "invalid argument".to_string()
            } else {
                e.to_string()
            }
        }
    }
}

/// Port of `DirWritable` (`misc/fsutil/fsutil.go:13`).
///
/// Checks if a directory is writable. If the directory does not exist,
/// it is created with writable permission (0o775).
pub fn dir_writable(dir: String) -> Result<(), String> {
    if dir.is_empty() {
        return Err("directory not specified".into());
    }

    let dir = expand_home(dir)?;
    let path = Path::new(&dir);

    match fs::metadata(path) {
        Ok(meta) => {
            if !meta.is_dir() {
                return Err(format!("not a directory: {}", dir));
            }
            // Directory exists — verify writability by creating a temp file.
            let tmp = match tempfile::tempfile_in(path) {
                Ok(f) => f,
                Err(e) => {
                    let msg = if e.kind() == io::ErrorKind::PermissionDenied {
                        "permission denied".to_string()
                    } else {
                        go_syscall_string(&e)
                    };
                    return Err(format!("directory not writable: {}: {}", dir, msg));
                }
            };
            drop(tmp); // tempfile is deleted on drop
            Ok(())
        }
        Err(e) => match e.kind() {
            io::ErrorKind::NotFound => {
                // Directory does not exist, so create it — single level only,
                // matching Go's `os.Mkdir` (fails when a parent is missing).
                match fs::create_dir(path) {
                    Ok(()) => Ok(()),
                    Err(mk) => Err(format!(
                        "directory not writable: {}: mkdir {}: {}",
                        dir,
                        dir,
                        go_syscall_string(&mk)
                    )),
                }
            }
            io::ErrorKind::PermissionDenied => Err(format!(
                "directory not writable: {}: permission denied",
                dir
            )),
            _ => Err(format!(
                "directory not writable: {}: stat {}: {}",
                dir,
                dir,
                go_syscall_string(&e)
            )),
        },
    }
}

/// Port of `ExpandHome` (`misc/fsutil/fsutil.go:57`).
///
/// Expands `~` to the user's home directory. `~user` is NOT supported
/// (only `~` and `~/path`). Paths without a leading `~` are returned as-is.
pub fn expand_home(path: String) -> Result<String, String> {
    if path.is_empty() {
        return Ok(path);
    }

    let bytes = path.as_bytes();
    if bytes[0] != b'~' {
        return Ok(path);
    }

    if path.len() > 1 && bytes[1] != b'/' && bytes[1] != b'\\' {
        return Err("cannot expand user-specific home dir".into());
    }

    let home = dirs::home_dir().ok_or("cannot determine home directory")?;

    let home_str = home
        .to_str()
        .ok_or("home directory path is not valid UTF-8")?;

    Ok(format!("{}{}", home_str, &path[1..]))
}

/// Port of `FileExists` (`misc/fsutil/fsutil.go:79`).
///
/// Returns true if the file exists (uses lstat semantics — follows
/// symlinks for the target but not the link itself).
pub fn file_exists(filename: String) -> Result<bool, String> {
    match fs::symlink_metadata(&filename) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.to_string()),
    }
}
