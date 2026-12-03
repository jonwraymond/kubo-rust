// Scalar-only test adapter for core/commands/e.
// TypeErr's any boundary is represented by a bounded scalar type tag; HandlerError
// is exercised with scalar error and stack text. New itself captures a runtime
// stack, so it is intentionally not exposed as a deterministic scalar result.
package escalar

import (
	"errors"
	"fmt"

	e "github.com/ipfs/kubo/core/commands/e"
)

func valueForType(name string) any {
	switch name {
	case "nil":
		return nil
	case "string":
		return "value"
	case "int":
		return int(0)
	case "int64":
		return int64(0)
	case "uint64":
		return uint64(0)
	case "bool":
		return false
	case "[]byte":
		return []byte{}
	case "error":
		return errors.New("value")
	default:
		return namedValue{}
	}
}

type namedValue struct{}

// TypeErrFlat invokes TypeErr using scalar-selected Go dynamic types.
func TypeErrFlat(expectedType, actualType string) string {
	return e.TypeErr(valueForType(expectedType), valueForType(actualType)).Error()
}

// HandlerErrorFlat invokes HandlerError.Error with scalar error and stack text.
func HandlerErrorFlat(message, stack string) string {
	err := e.HandlerError{Err: errors.New(message), Stack: []byte(stack)}
	return err.Error()
}

// TypeErrUnknown keeps the adapter's fallback type stable and documents the
// %T behavior for unsupported scalar tags.
func TypeErrUnknown(expectedType, actualType string) string {
	return fmt.Sprintf("%s", TypeErrFlat(expectedType, actualType))
}
