//! The Rust port of `rust/oracles/unit-format/unit.go`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

const KB: i64 = 1 << 10;
const MB: i64 = 1 << 20;
const GB: i64 = 1 << 30;
const TB: i64 = 1 << 40;
const PB: i64 = 1 << 50;
const EB: i64 = 1 << 60;

/// Port of `Format` (`rust/oracles/unit-format/unit.go:7`).
///
/// Mirrors `unit.Information.String()`: strict-greater thresholds, truncating
/// integer division, and `"%d %s"` rendering. Negative and sub-KB values render
/// as bytes (`"N B"`); `v` exactly equal to a unit boundary also renders as the
/// smaller unit because the Go switch uses `>`, not `>=`.
pub fn format(v: i64) -> Result<String, String> {
    let (d, symbol) = if v > EB {
        (v / EB, "EB")
    } else if v > PB {
        (v / PB, "PB")
    } else if v > TB {
        (v / TB, "TB")
    } else if v > GB {
        (v / GB, "GB")
    } else if v > MB {
        (v / MB, "MB")
    } else if v > KB {
        (v / KB, "KB")
    } else {
        (v, "B")
    };
    Ok(format!("{} {}", d, symbol))
}
