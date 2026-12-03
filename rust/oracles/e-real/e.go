// Package ereal is the boundary-flattening oracle for core/commands/e.
// It calls the real Kubo implementation and exposes every reachable exported
// behavior through deterministic, data-only arguments at the FFI boundary.
package ereal

import (
	"errors"
	"fmt"

	e "github.com/ipfs/kubo/core/commands/e"
)

type namedValue struct{}
type namedPointer struct{}
type namedError struct{}

type namedChan chan int

type namedFunc func()

func (namedError) Error() string { return "named" }

// valueForType turns an explicit tag into a real Go dynamic value. The tag
// list deliberately covers the complete built-in kind surface used by %T,
// plus named, pointer, function, channel, error, and unknown values.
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
	case "int32", "rune":
		return int32(0)
	case "int64":
		return int64(0)
	case "uint":
		return uint(0)
	case "uint8", "byte":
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
		return namedFunc(func() {})
	case "chan":
		return namedChan(make(chan int))
	case "error":
		return errors.New("value")
	case "named-error":
		return namedError{}
	default:
		return namedValue{}
	}
}

// TypeErrFlat invokes TypeErr with dynamic values selected by tags.
func TypeErrFlat(expectedType, actualType string) string {
	return e.TypeErr(valueForType(expectedType), valueForType(actualType)).Error()
}

// TypeErrUnknown is the same operation with unknown tags retained as the
// named fallback type, making the fallback behavior an explicit oracle case.
func TypeErrUnknown(expectedType, actualType string) string {
	return fmt.Sprint(e.TypeErr(valueForType(expectedType), valueForType(actualType)))
}

// HandlerErrorFlat invokes HandlerError.Error with an explicit error and stack.
func HandlerErrorFlat(message, stack string) string {
	return (e.HandlerError{Err: errors.New(message), Stack: []byte(stack)}).Error()
}

// NewFlat invokes the real New, then substitutes deterministic stack bytes.
// New's construction and HandlerError.Error formatting are thereby exercised
// without recording environment-specific debug.Stack frames.
func NewFlat(message, stack string) string {
	he := e.New(errors.New(message))
	he.Stack = []byte(stack)
	return he.Error()
}

// HandlerErrorNilFlat reaches the nil Err failure in HandlerError.Error. The
// stack argument keeps the boundary and the failure case deterministic.
func HandlerErrorNilFlat(stack string) string {
	return (e.HandlerError{Stack: []byte(stack)}).Error()
}
