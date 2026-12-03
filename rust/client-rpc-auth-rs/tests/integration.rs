//! Integration tests for the `client-rpc-auth-rs` port.
//!
//! These exercise the Rust port of `github.com/ipfs/kubo/client/rpc/auth`
//! through the crate's public `port` API: the constructor, the round-trip
//! header replacement, the error pass-through, the nil-header panic edge, and
//! status-code delegation.

use client_rpc_auth_rs::port;

#[test]
fn constructor_always_ok() {
    assert_eq!(
        port::new_auth_flat("Bearer t".to_string(), false).unwrap(),
        "ok"
    );
    assert_eq!(port::new_auth_flat(String::new(), true).unwrap(), "ok");
}

#[test]
fn round_trip_sets_authorization_and_replaces_existing() {
    // The wrapper replaces any existing header with the configured value.
    let got = port::auth_round_trip_flat(
        "Bearer new".to_string(),
        "Bearer old".to_string(),
        "ok".to_string(),
    )
    .unwrap();
    assert_eq!(got, "Bearer new");
}

#[test]
fn round_trip_propagates_transport_error() {
    let err =
        port::auth_round_trip_flat("Bearer t".to_string(), String::new(), "error".to_string())
            .unwrap_err();
    assert_eq!(err, "round trip failed");
}

#[test]
fn round_trip_nil_header_returns_empty() {
    // Go: Header.Set on a nil map panics; the oracle recovers to "".
    assert_eq!(
        port::auth_round_trip_nil_header("x".to_string()).unwrap(),
        ""
    );
}

#[test]
fn status_code_is_delegated() {
    assert_eq!(
        port::auth_round_trip_status_code("a".to_string(), String::new(), 204).unwrap(),
        204
    );
    assert_eq!(
        port::auth_round_trip_status_code("a".to_string(), String::new(), 500).unwrap(),
        500
    );
}

#[test]
fn status_code_negative_is_error() {
    let err = port::auth_round_trip_status_code("a".to_string(), String::new(), -1).unwrap_err();
    assert_eq!(err, "recorder: negative status code");
}
