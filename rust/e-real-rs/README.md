# e-real-rs

Rust port of the Kubo v0.43.1 `core/commands/e` package, using `rust/oracles/e-real/` only as a deterministic FFI flattening oracle. The crate is bridged with cgo and contains no Go fallback.

## Enumerated source surface

The complete source unit is `core/commands/e/error.go` (the only Go file, 30 lines). Its exported surface is `TypeErr(expected, actual any) error`, `HandlerError{Err error, Stack []byte}` with `Error() string`, and `New(err error) HandlerError`. The oracle adds only boundary shims: dynamic values become explicit type tags, `debug.Stack()` becomes supplied stack bytes, and the nil `Err` panic is recorded as a failure.

## Functions

- `TypeErrFlat` (`rust/oracles/e-real/e.go:90`)
- `TypeErrUnknown` (`rust/oracles/e-real/e.go:96`)
- `HandlerErrorFlat` (`rust/oracles/e-real/e.go:101`)
- `NewFlat` (`rust/oracles/e-real/e.go:108`)
- `HandlerErrorNilFlat` (`rust/oracles/e-real/e.go:116`)

## Loop

```sh
rust-anything record . --count 0 --inputs ../e-real-inputs.jsonl
rust-anything build .
rust-anything diff .
rust-anything gate .
```
