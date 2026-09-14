//! The Rust port of `core/shutdown/state.go`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `MarkStarted` (`core/shutdown/state.go:19`).
pub fn mark_started() -> Result<bool, String> {
    unimplemented!("port `MarkStarted` from core/shutdown/state.go")
}

/// Port of `InProgress` (`core/shutdown/state.go:33`).
pub fn in_progress() -> Result<bool, String> {
    unimplemented!("port `InProgress` from core/shutdown/state.go")
}
