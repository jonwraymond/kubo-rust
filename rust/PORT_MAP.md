# Port map: kubo-upstream

24 of 111 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original |
| --- | --- | --- | --- | ---: | ---: | --- |
| `cmd/ipfs/util/ui.go` | `rust/ffi-fresh-ipfs-util-ui` | `InsideGUI` | - | 0 | not run | unchanged |
| `cmd/ipfs/util/ui.go` | `rust/ipfs-util-ui-rs` | `InsideGUI` | - | 1 | 1/1 | unchanged |
| `core/commands/keyencode-wrapper/format.go` | `rust/keyencode-rs` | `Format` | - | 1219 | 1219/1219 | unchanged |
| `core/commands/keyencode/` | `rust/core-commands-keyencode-` | `KeyEncoderFromString` | - | 0 | not run | unchanged |
| `core/commands/mbase-wrapper/mbase.go` | `rust/mbase-rs` | `Encode`, `Decode`, `Supported` | - | 313 | 313/313 | unchanged |
| `core/node/libp2p/fd/sys_unix.go` | `rust/fd-rs` | `GetNumFDs` | - | 1 | 1/1 | unchanged |
| `core/node/libp2p/fd/sys_unix.go` | `rust/ffi-fresh-fd` | `GetNumFDs` | - | 0 | not run | unchanged |
| `core/shutdown/state.go` | `rust/ffi-fresh-shutdown` | `MarkStarted`, `InProgress` | `StartedAt` | 0 | not run | unchanged |
| `core/shutdown/state.go` | `rust/shutdown-rs` | `MarkStarted`, `InProgress` | `StartedAt` | 2 | 2/2 | unchanged |
| `misc/fsutil/fsutil.go` | `rust/ffi-fresh-fsutil` | `DirWritable`, `ExpandHome`, `FileExists` | - | 0 | not run | unchanged |
| `misc/fsutil/fsutil.go` | `rust/fsutil-bridge-check` | `DirWritable`, `ExpandHome`, `FileExists` | - | 0 | not run | unchanged |
| `misc/fsutil/fsutil.go` | `rust/fsutil-bridge-check2` | `DirWritable`, `ExpandHome`, `FileExists` | - | 0 | not run | unchanged |
| `misc/fsutil/fsutil.go` | `rust/fsutil-rs` | `DirWritable`, `ExpandHome`, `FileExists` | - | 636 | 636/636 | unchanged |
| `rust/oracles/auth-scalar/auth.go` | `rust/auth-scalar-rs` | `AuthorizationHeaderFlat` | - | 236 | 236/236 | unchanged |
| `rust/oracles/blockstoreutil-flat/blockstoreutil.go` | `rust/blockstoreutil-rs` | `FilterPinnedFlat`, `RmBlocksFlat` | - | 539 | 539/539 | unchanged |
| `rust/oracles/cmdutils-scalar/cmdutils.go` | `rust/cmdutils-rs` | `CleanAndTrim`, `ValidatePinName`, `CheckBlockSizeFlat`, `PathOrCidPathFlat`, `CidFromArgFlat`, `CloneAddrInfoFlat` | - | 1102 | 1102/1102 | unchanged |
| `rust/oracles/common-json/common.go` | `rust/repair-repo-common` | `Apply` | - | 544 | 544/544 | unchanged |
| `rust/oracles/common-json/common.go` | `rust/repo-common-rs` | `Apply` | - | 544 | 544/544 | unchanged |
| `rust/oracles/e-scalar/e.go` | `rust/e-scalar-rs` | `TypeErrFlat`, `HandlerErrorFlat`, `TypeErrUnknown` | - | 706 | 706/706 | unchanged |
| `rust/oracles/go-sleep/go-sleep.go` | `rust/go-sleep-rs` | `Run` | - | 279 | 279/279 | unchanged |
| `rust/oracles/helpers-scalar/helpers.go` | `rust/helpers-scalar-rs` | `LifecycleCancelledFlat` | - | 1 | 1/1 | unchanged |
| `rust/oracles/ipfswatch-checks/checks.go` | `rust/ipfswatch-checks-rs` | `IsDirectory`, `IsHidden` | - | 422 | 422/422 | unchanged |
| `rust/oracles/unit-format/unit.go` | `rust/unit-rs` | `Format` | - | 45 | 45/45 | unchanged |
| `version.go` | `rust/version-rs` | `GetUserAgentVersion`, `SetUserAgentSuffix`, `ImplicitAgentSuffix` | `GetVersionInfo` | 213 | 213/213 | unchanged |

`rust/oracles/go-sleep/go-sleep.go` is a scalar-only adapter for the package-main
helper `test/dependencies/go-sleep`, which has no exported functions and no
corresponding Kubo CLI command; the oracle flattens the helper's observable
behavior (argv length, Go `time.ParseDuration` semantics, stderr text, exit
status, sleep duration) into a deterministic envelope instead of sleeping. The
real FFI boundary is proven separately by `rust/go-sleep-rs/ffi-proof/` through
the statically linked Rust archive and 279/279 recorded cases. The port is
therefore intentionally not wired into `rust/app`.

`rust/oracles/blockstoreutil-flat/blockstoreutil.go` is a test-only JSON adapter for
`blocks/blockstoreutil` and has no corresponding Kubo CLI command. The port is
therefore intentionally not wired into `rust/app`; exposing a synthetic
`blockstoreutil` subcommand would be an API invention, not feature parity.
Its real FFI boundary is proven separately by the cgo wrapper and 539/539
recorded cases. The whole-app replay remains 221/571 with 99.5% fallback,
unchanged for this library-only unit.
## Not ported yet

In the order `analyze` suggests.

| Unit | Lines | Exports | Readiness |
| --- | ---: | ---: | ---: |
| `cmd/ipfswatch/util.go` | 22 | 2 | 100 |
| `core/commands/cmdutils/` | 149 | 7 | 55 |
| `repo/common/` | 80 | 3 | 82 |
| `test/api-startup/` | 32 | 0 | 94 |
| `thirdparty/unit/` | 39 | 0 | 95 |
| `client/rpc/auth/` | 23 | 1 | 94 |
| `repo/fsrepo/migrations/fs-repo-16-to-17/` | 56 | 0 | 100 |
| `coverage/main/` | 71 | 0 | 79 |
| `repo/fsrepo/migrations/fs-repo-17-to-18/` | 53 | 0 | 100 |
| `assets/` | 48 | 1 | 81 |
| `doc.go` | 4 | 0 | 95 |
| `thirdparty/verifbs/` | 54 | 0 | 67 |
| `repo/fsrepo/migrations/fs-repo-16-to-17/migration/` | 182 | 1 | 82 |
| `internal/fusemount/` | 27 | 2 | 98 |
| `test/cli/testutils/pinningservice/` | 353 | 2 | 51 |
| `cmd/ipfs/` | 8 | 0 | 100 |
| `plugin/` | 97 | 0 | 68 |
| `repo/fsrepo/migrations/fs-repo-17-to-18/migration/` | 107 | 1 | 84 |
| `test/bench/offline_add/` | 72 | 0 | 74 |
| `core/commands/e/` | 24 | 2 | 95 |
| `probe-cmd/` | 24 | 0 | 95 |
| `test/cli/` | 7 | 1 | 100 |
| `repo/fsrepo/migrations/atomicfile/` | 68 | 1 | 77 |
| `test/bench/bench_cli_ipfs_add/` | 108 | 0 | 71 |
| `test/cli/testutils/httprouting/` | 129 | 0 | 45 |
| `test/sharness/t0280-plugin-data/` | 22 | 0 | 91 |
| `blocks/blockstoreutil/` | 86 | 2 | 55 |
| `core/node/helpers/` | 20 | 1 | 91 |
| `config/serialize/` | 61 | 3 | 77 |
| `fuse/mfs/` | 66 | 2 | 74 |
| `plugin/loader/` | 425 | 2 | 43 |
| `plugin/plugins/pebbleds/` | 171 | 0 | 54 |
| `test/cli/testutils/` | 300 | 20 | 28 |
| `test/dependencies/go-timeout/` | 52 | 0 | 82 |
| `core/mock/` | 90 | 4 | 51 |
| `fuse/node/` | 189 | 8 | 60 |
| `plugin/plugins/flatfs/` | 72 | 0 | 67 |
| `plugin/plugins/fxtest/` | 34 | 0 | 76 |
| `plugin/plugins/levelds/` | 70 | 0 | 66 |
| `plugin/plugins/nopfs/` | 70 | 2 | 65 |
| `cmd/ipfswatch/main.go` | 235 | 2 | 56 |
| `test/dependencies/pollEndpoint/` | 101 | 0 | 67 |
| `tracing/` | 123 | 2 | 54 |
| `plugin/plugins/dagjose/` | 27 | 0 | 71 |
| `plugin/plugins/badgerds/` | 132 | 0 | 54 |
| `plugin/plugins/git/` | 41 | 0 | 64 |
| `profile/` | 290 | 2 | 44 |
| `test/dependencies/iptb/` | 28 | 0 | 83 |
| `test/dependencies/ma-pipe-unidir/` | 89 | 0 | 68 |
| `docs/examples/kubo-as-a-library/main.go` | 285 | 0 | 46 |
| `repo/` | 168 | 0 | 34 |
| `repo/fsrepo/migrations/common/` | 745 | 33 | 30 |
| `core/commands/object/` | 327 | 0 | 43 |
| `plugin/plugins/peerlog/` | 189 | 0 | 36 |
| `commands/` | 212 | 0 | 38 |
| `core/corerepo/` | 276 | 10 | 33 |
| `repo/fsrepo/migrations/ipfsfetcher/` | 279 | 1 | 46 |
| `fuse/ipns/` | 345 | 3 | 12 |
| `fuse/mount/` | 403 | 12 | 18 |
| `gc/` | 322 | 3 | 13 |
| `test/dependencies/dependencies.go` | 13 | 0 | 68 |
| `core/coreiface/` | 507 | 3 | 17 |
| `test/cli/harness/` | 1857 | 15 | 0 |
| `core/` | 459 | 2 | 0 |
| `core/coreiface/options/` | 1257 | 23 | 0 |
| `core/node/libp2p/` | 2790 | 45 | 0 |
| `fuse/fusetest/` | 1109 | 12 | 0 |
| `repo/fsrepo/migrations/` | 1474 | 20 | 0 |
| `client/rpc/` | 2478 | 7 | 0 |
| `cmd/ipfs/kubo/` | 2343 | 4 | 0 |
| `core/commands/` | 15032 | 13 | 0 |
| `core/coreapi/` | 2262 | 1 | 0 |
| `core/coreiface/tests/` | 3160 | 1 | 0 |
| `config/` | 3623 | 29 | 0 |
| `core/node/` | 2900 | 36 | 0 |
| `plugin/plugins/telemetry/` | 709 | 0 | 10 |
| `core/commands/cmdenv/` | 415 | 12 | 0 |
| `core/commands/name/` | 935 | 0 | 0 |
| `fuse/writable/` | 1088 | 2 | 0 |
| `p2p/` | 406 | 1 | 0 |
| `repo/fsrepo/` | 933 | 13 | 0 |
| `routing/` | 470 | 4 | 0 |
| `core/commands/pin/` | 1506 | 0 | 0 |
| `core/corehttp/` | 1441 | 21 | 0 |
| `core/coreunix/` | 580 | 3 | 0 |
| `fuse/readonly/` | 456 | 2 | 0 |
| `core/commands/dag/` | 1213 | 0 | 0 |

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
