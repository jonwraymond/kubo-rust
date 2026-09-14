//! The Rust port of `core/commands/keyencode/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `KeyEncoderFromString` (`core/commands/keyencode/keyencode.go:17`).
pub fn key_encoder_from_string(format_label: String) -> Result<serde_json::Value, String> {
    let _ = &format_label;
    unimplemented!("port `KeyEncoderFromString` from core/commands/keyencode/keyencode.go")
}
