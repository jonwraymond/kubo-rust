# Kubo Go → Rust Port Map

Reference oracle: Kubo **v0.43.1** (commit `acc53c093810a8fe9a4bc2f023f0b1e0c1d629b5`,
binary sha256 `3f2bf974ab2a3ec6d997fac7d8cb46f59983a7cddd0b55ef998e6ce379155fb2`).
All parity numbers below were verified with `rust-anything diff` against a real Go
harness on 2026-11-23.

| Unit | Crate | Cases | Status | Bridge | Notes |
|------|-------|-------|--------|--------|-------|
| `repo/common` (MapGetKV, MapSetKV, MapMergeDeep) | `repo-common-rs` | 544 | **gated, 544/544** | FFI/cgo + JSON adapter | Verified in the canonical crate itself (kind: ffi metadata, staticlib + cgo driver) AND through the repair harness. JSON adapter replaces `any`/`interface{}` at the boundary. |
| `core/commands/keyencode` (KeyEncoderFromString, peer.ToCid, mbase) | `keyencode-rs` | 1219 | **gated, 1219/1219** | FFI/cgo | Verified via a standalone Go wrapper (pinned transitive deps). Test-only surface: `kubo key` has no `encode` subcommand in v0.43.1, so no front-door wiring. |
| `mbase` (multibase encode/decode/transcode) | `mbase-rs` | 313 | **gated, 313/313, wired live** | FFI/cgo | Wired into `rust/app` front door; `multibase` command routes to Rust. |
| `version` (Get UserAgent/Version) | `version-rs` | 213 | **gated, 213/213, wired live** | FFI/cgo | Wired into `rust/app` front door; `version` command routes to Rust. |
| `fsutil` (file utils) | `fsutil-rs` | 639 | gated* | napi→FFI (needs re-verify) | *Originally gated through the vacuous NAPI harness; needs the real FFI diff re-run like repo-common. |
| `shutdown` | `shutdown-rs` | 2 | gated* | napi→FFI (needs re-verify) | Same caveat as fsutil. |
| `fd` | `fd-rs` | 1 | gated* | napi→FFI (needs re- PORT) | Same caveat as fsutil. |
| `ipfs-util-ui` | `ipfs-util-ui-rs` | 1 | gated* | napi→FFI (needs re-verify) | Same caveat as fsutil. |
| `profile` | — | — | **blocked (permanent)** | — | Every function takes `context.Context` + `io.Writer`; the body is runtime `pprof.Lookup`/`trace.Start` — Go runtime introspection with no FFI boundary. Stays in Go. |
| `repo/fsrepo` | — | — | blocked | — | Pointer types (`*FSRepo`) across the boundary. |
| `core/node` | — | — | blocked | — | Pointer types (`*core.IpfsNode`), go.mod conflicts. |

**Cumulative recorded cases: 2,932** across 8 units.

## Harness integrity note (2026-11-23)

Earlier gates for `fsutil`, `shutdown`, `fd`, and `ipfs-util-ui` ran through a harness whose
Go side never linked the Rust staticlib (the generated `go/` wrapper was missing; the
NAPI `.node` path loaded only the JS adapter). Those "N/N pass" results were **vacuous**:
the Go oracle answered every case itself. Only `repo-common-rs` (544/544) and the units
re-verified through the regenerated FFI harness (`mbase` 313, `version` 213, `keyencode`
1219 — all verified via their standalone Go wrappers with real `staticlib` linkage) count
as proven parity. Re-run `rust-anything diff` for `fsutil-rs`, `shutdown-rs`, `fd-rs`, and
`ipfs-util-ui-rs` through the FFI harness before trusting their numbers.

## Front door (`rust/app`)

Routes `version` and `multibase` to Rust; everything else falls back to the original
`./kubo` binary. `key` deliberately has no Rust route (see above). Kill switch:
`RUST_ANYTHING_UNIT_<NAME>=original` per unit.

## Repair crates

`rust/repair-repo-common/` holds the regenerated bridge scaffold (go/ wrapper,
src/lib.rs, src/wire.rs, build.rs) used to restore real FFI linkage for
`repo-common-rs`. Keep it until the other four NAPI-era units are re-verified through
the same path, then delete.
