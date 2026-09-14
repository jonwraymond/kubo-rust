# Architecture Decision Records

## ADR-001: Target repository layout
Status: accepted (2026-11-22)

Context: The port needs a home. Existing kubo-rs repo holds a clean-room 5-command
slice with its own parity suite against frozen vectors at kubo v0.43.1.

Decision: Port into `kubo-upstream/rust/` using rust-anything's `app_record` →
`app_front_door` → per-unit porting workflow. The existing kubo-rs repo stays as
a proven reference; its 5 commands (init/add/cat/get/ls) count as done units.
Merge downstream once `gate` passes on the ported units.

Consequences: Two Rust trees exist during the port (kubo-rs and kubo-upstream/rust/).
They converge after the lift. rust-anything tooling (`app_wire`, `app_lift`) works
against kubo-upstream.

## ADR-002: Shape — CLI binary
Status: accepted (2026-11-22)

Context: The upstream kubo exposes a CLI (`ipfs <command>`) and an HTTP RPC API.
The existing kubo-rs is CLI-only.

Decision: CLI binary, same shape as kubo-rs and upstream. `app_front_door` scaffolds
a clap CLI that falls back to the Go binary for unported commands. The HTTP RPC
API is out of scope for this port.

Consequences: Only CLI commands are ported. The daemon/RPC surface stays in Go
until separately planned.

## ADR-003: Equivalence bar — byte-for-byte
Status: accepted (2026-11-22)

Context: The existing kubo-rs uses byte-exact parity against frozen vectors
captured from kubo v0.43.1. The port must produce identical output.

Decision: Byte-for-byte output matching kubo v0.43.1 oracle. Use `app_record` to
capture the Go binary's stdout/stderr/exit code as trycmd cases. No normalization,
no float tolerance (IPFS has no float output).

Consequences: Every command's output must match exactly — same CID encoding, same
column padding, same error messages. Tests are frozen and hash-pinned.

## ADR-004: Port order — start_here units first
Status: accepted (2026-11-22)

Context: rust-anything analyze found 92 units, 32 ready. The `start_here` list
ranks by priority and readiness: misc/fsutil (71 lines, no deps), version.go
(107 lines), core/shutdown (57 lines), etc.

Decision: Port in `start_here` order: leaf units without dependencies first.
Self-contained units prove the workflow before tackling the big networking
subsystems (Bitswap, DHT, libp2p) which are saved for last.

Consequences: Early wins build confidence in the tooling. The first wave
(misc/fsutil, version.go, core/shutdown, core/commands/cmdutils) are all
under 150 lines each.

## ADR-005: Bridge type — cgo
Status: accepted (2026-11-22)

Context: rust-anything analyzed all Go units as bridge type `cgo`.

Decision: Use cgo FFI bridge for Go→Rust interop. Each unit crate links against
the Go library through cgo bindings during the port; the lift step removes the
cgo dependency when all units are pure Rust.

Consequences: Requires a C toolchain and Go build tools during the port phase.
The final pure-Rust binary has no cgo dependency.

## ADR-006: Symlink policy — refuse
Status: accepted (2026-11-22)

Context: The existing kubo-rs deliberately refuses symlinks rather than
dereferencing them, a measured divergence from Kubo v0.43.1 which follows
symlinks including absolute ones pointing outside the tree.

Decision: Carry forward the kubo-rs safety choice: refuse symlinked entries
and symlinked import roots.

Consequences: Not a parity claim — no frozen vector contains a symlink.
Kubo-rs's safety note carries forward into the ported units.

## ADR-007: Checkpoints — after each wave
Status: accepted (2026-11-22)

Context: The port spans 92 units. Checkpoints keep the work reviewable.

Decision: Stop after each wave for go-ahead. Wave boundaries follow the
analyze plan's package/wave structure. Update MAP.md and HANDOFF.md at each
checkpoint.

Consequences: Each checkpoint is a stable point that a new session can resume from.