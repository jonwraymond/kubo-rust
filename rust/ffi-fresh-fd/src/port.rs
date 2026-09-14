//! The Rust port of `core/node/libp2p/fd/sys_unix.go`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `GetNumFDs` (`core/node/libp2p/fd/sys_unix.go:10`).
pub fn get_num_f_ds() -> Result<i64, String> {
    unimplemented!("port `GetNumFDs` from core/node/libp2p/fd/sys_unix.go")
}
