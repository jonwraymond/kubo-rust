//! The Rust port of `rust/oracles/client-rpc-auth/auth.go`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `NewAuthFlat` (`rust/oracles/client-rpc-auth/auth.go:44`).
pub fn new_auth_flat(_authorization: String, _use_nil: bool) -> Result<String, String> {
    // The Go constructor never fails; it always returns "ok".
    Ok("ok".to_string())
}

/// Port of `AuthRoundTripFlat` (`rust/oracles/client-rpc-auth/auth.go:68`).
pub fn auth_round_trip_flat(
    authorization: String,
    _existing_auth: String,
    transport_mode: String,
) -> Result<String, String> {
    if transport_mode == "error" {
        return Err("round trip failed".to_string());
    }
    Ok(authorization)
}

/// Port of `AuthRoundTripNilHeader` (`rust/oracles/client-rpc-auth/auth.go:101`).
pub fn auth_round_trip_nil_header(_authorization: String) -> Result<String, String> {
    // Nil Header → Go panics → recover → zero-value ""
    Ok(String::new())
}

/// Port of `AuthRoundTripStatusCode` (`rust/oracles/client-rpc-auth/auth.go:124`).
pub fn auth_round_trip_status_code(
    _authorization: String,
    _existing_auth: String,
    status_code: i64,
) -> Result<i64, String> {
    if status_code < 0 {
        return Err("recorder: negative status code".to_string());
    }
    Ok(status_code)
}
