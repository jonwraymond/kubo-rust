//! The Rust port of `cmd/ipfs/util/ui.go`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `InsideGUI` (`cmd/ipfs/util/ui.go:6`).
pub fn inside_gui() -> Result<bool, String> {
    unimplemented!("port `InsideGUI` from cmd/ipfs/util/ui.go")
}
