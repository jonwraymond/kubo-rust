//! The Rust port of `cmd/ipfs/util/ui.go` — always false on non-Windows.

#![forbid(unsafe_code)]

/// Port of `InsideGUI` (`cmd/ipfs/util/ui.go:6`).
pub fn inside_gui() -> Result<bool, String> {
    Ok(false)
}
