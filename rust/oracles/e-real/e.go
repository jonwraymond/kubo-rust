// Package ereal is the boundary-flattening oracle for core/commands/e.
// It invokes the real Kubo implementation while keeping only deterministic
// data at the FFI boundary: dynamic types are selected by tag, and the runtime
// stack that New captures (debug.Stack(), environment-specific) is replaced by
// explicit stack bytes so recorded cases are reproducible.
package ereal

import (
	"errors"
	"fmt"

	e "github.com/ipfs/kubo/core/commands/e"
)

type namedValue struct{}
type namedPointer struct{}
type namedError struct{}

func (namedError) Error() string { return "named" }

func valueForType(tag string) any {
	switch tag {
	case "nil":
		return nil
	case "bool":
		return false
	case "int":
		return int(0)
	case "int8":
		return int8(0)
	case "int16":
		return int16(0)
	case "int32":
		return int32(0)
	case "int64":
		return int64(0)
	case "uint":
		return uint(0)
	case "uint8":
		return uint8(0)
	case "uint16":
		return uint16(0)
	case "uint32":
		return uint32(0)
	case "uint64":
		return uint64(0)
	case "uintptr":
		return uintptr(0)
	case "float32":
		return float32(0)
	case "float64":
		return float64(0)
	case "complex64":
		return complex64(0)
	case "complex128":
		return complex128(0)
	case "string":
		return "value"
	case "[]byte":
		return []byte{}
	case "[]string":
		return []string{}
	case "map":
		return map[string]any{}
	case "struct":
		return struct{}{}
	case "named":
		return namedValue{}
	case "pointer":
		return &namedPointer{}
	case "func":
		return func() {}
	case "error":
		return errors.New("value")
	case "named-error":
		return namedError{}
	default:
		return namedValue{}
	}
}

// TypeErrFlat invokes TypeErr with the dynamic Go values selected by tags.
func TypeErrFlat(expectedType, actualType string) string {
	return e.TypeErr(valueForType(expectedType), valueForType(actualType)).Error()
}

// TypeErrUnknown exercises unsupported tags: %T prints the named fallback type.
func TypeErrUnknown(expectedType, actualType string) string {
	return fmt.Sprint(e.TypeErr(valueForType(expectedType), valueForType(actualType)))
}

// HandlerErrorFlat invokes HandlerError.Error with explicit error and stack bytes.
func HandlerErrorFlat(message, stack string) string {
	return (e.HandlerError{Err: errors.New(message), Stack: []byte(stack)}).Error()
}

// NewFlat invokes the real New (which captures a runtime stack via debug.Stack),
// then flattens the nondeterministic stack to the supplied bytes so the result
// is deterministic across machines. The construction and Error() formatting are
// the ported behavior; the runtime capture itself stays on the Go side.
func NewFlat(message, stack string) string {
	he := e.New(errors.New(message))
	he.Stack = []byte(stack)
	return he.Error()
}

// HandlerErrorNilFlat covers the reachable nil-error failure: Error dereferences
// Err and therefore panics when Err is nil. The shim keeps Stack deterministic.
func HandlerErrorNilFlat(stack string) string {
	return (e.HandlerError{Stack: []byte(stack)}).Error()
}
