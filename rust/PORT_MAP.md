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
| `fsutil` (file utils) | `fsutil-rs` | 636 | **gated, 636/636, 12/12** | FFI/cgo (cdylib) | Re-verified 2026-12-03 through the real cgo-linked harness. DirWritable now matches Go `os.Mkdir` (single-level) semantics and Go-exact `mkdir`/`stat` PathError + `syscall.Errno` rendering; recorded `~user` ExpandHome failure cases added (commit `33e9fc588`). |
| `shutdown` | `shutdown-rs` | 2 | **gated, 2/2, FFI-linked** | FFI/cgo (cdylib) | Re-verified 2026-12-03: `go/` wrapper carries `#cgo LDFLAGS: -lstate_rs` and calls `rust_anything_call` into the Rust library. Case count is inherently 2 (no-arg, stateful MarkStarted/InProgress). |
| `fd` | `fd-rs` | 1 | **gated, 1/1, FFI-linked** | FFI/cgo (cdylib) | Re-verified 2026-12-03: wrapper links `-lsys_unix_rs`. Case count inherently 1 (no-arg GetNumFDs, environment-dependent). |
| `ipfs-util-ui` | `ipfs-util-ui-rs` | 1 | **gated, 1/1, FFI-linked** | FFI/cgo (cdylib) | Re-verified 2026-12-03: wrapper links `-lui_rs`. Case count inherently 1 (no-arg InsideGUI). |
| `profile` | — | — | **pending shim port** | planned: Go flattening shim | `context.Context` + `io.Writer` + runtime `pprof`/`trace`. Per Jon's 2026-12-03 directive there are NO stays-in-Go exceptions: port via an explicit Go shim that flattens the boundary (Go side performs runtime capture, passes plain data across). Shim design in progress. |
| `repo/fsrepo` | — | — | **pending shim port** | planned: Go flattening shim | Pointer types (`*FSRepo`) — flatten to value/handle API in a Go shim, then port the behavior behind it. |
| `core/node` | — | — | **pending shim port** | planned: Go flattening shim | Pointer types (`*core.IpfsNode`), go.mod conflicts — same shim strategy. |

**Cumulative recorded cases: 2,929** across 8 units (636 fsutil replaces the vacuous 639).

## Harness integrity note (2026-11-23, resolved 2026-12-03)

Earlier gates for `fsutil`, `shutdown`, `fd`, and `ipfs-util-ui` ran through a harness whose
Go side never linked the Rust library. Those "N/N pass" results were **vacuous**.
Resolution: all four units were re-verified 2026-12-03 through regenerated `go/` wrappers
with real cgo linkage (`#cgo LDFLAGS: -l<crate>_rs` + `rust_anything_call`), with
`fsutil-rs` additionally fixed for true Go `os.Mkdir` parity (636/636, 12/12 gate).
`repo-common-rs` (544/544), `mbase` (313/313), `version` (213/213), and `keyencode`
(1219/1219) were already proven through real FFI linkage. No vacuous results remain.

## Front door (`rust/app`)

Routes `version` and `multibase` to Rust; everything else falls back to the original
`./kubo` binary. `key` deliberately has no Rust route (see above). Kill switch:
`RUST_ANYTHING_UNIT_<NAME>=original` per unit.

## Repair crates

`rust/repair-repo-common/` holds the regenerated bridge scaffold (go/ wrapper,
src/lib.rs, src/wire.rs, build.rs) used to restore real FFI linkage for
`repo-common-rs`. Keep it until the other four NAPI-era units are re-verified through
the same path, then delete.
