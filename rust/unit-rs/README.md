# unit-rs

Rust port of `thirdparty/unit/`, via the scalar Go oracle `rust/oracles/unit-format/unit.go`, bridged with a generated cgo/C-ABI wrapper. The Rust crate exposes `Format` through the generated JSON dispatcher and typed C ABI.

## Functions

- `Format` (`rust/oracles/unit-format/unit.go:7`), equivalent to `unit.Information(v).String()`.

## Semantic traps covered

- Strict `>` thresholds: exact powers of 1024 remain in the smaller displayed unit (`1024` is `1024 B`, `1025` is `1 KB`).
- Integer truncation for positive values.
- Negative values never satisfy the positive thresholds and remain bytes, including `math.MinInt64`.
- Values above `EB` use integer division by `EB`, including `math.MaxInt64` (`7 EB`).

## Verification loop

```sh
rust-anything record rust/unit-rs --count 20 --inputs rust/unit-rs/extra-inputs.jsonl
rust-anything build rust/unit-rs
rust-anything diff rust/unit-rs --json
rust-anything gate rust/unit-rs --json
```

The `ffi-proof/` harness links the Rust static archive with `-Wl,-Bstatic -lunit_rs`, replays `cases.jsonl` through the generated cgo JSON entry point, and exits nonzero on any mismatch.

Reproduce the static FFI proof from this directory after building the release archive:

```sh
cargo build --manifest-path rust/unit-rs/Cargo.toml --release
(cd rust/unit-rs/ffi-proof && go vet . && go build -o unit_rs_ffi_proof . && ./unit_rs_ffi_proof)
```
