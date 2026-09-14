//! The Rust port of `misc/fsutil/fsutil.go`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `DirWritable` (`misc/fsutil/fsutil.go:13`).
pub fn dir_writable(dir: String) -> Result<(), String> {
    let _ = &dir;
    unimplemented!("port `DirWritable` from misc/fsutil/fsutil.go")
}

/// Port of `ExpandHome` (`misc/fsutil/fsutil.go:57`).
pub fn expand_home(path: String) -> Result<String, String> {
    let _ = &path;
    unimplemented!("port `ExpandHome` from misc/fsutil/fsutil.go")
}

/// Port of `FileExists` (`misc/fsutil/fsutil.go:79`).
pub fn file_exists(filename: String) -> Result<bool, String> {
    let _ = &filename;
    unimplemented!("port `FileExists` from misc/fsutil/fsutil.go")
}
