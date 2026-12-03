package ereal

import (
	"strings"
	"testing"
)

func TestRustWrapperCoreCommandsE(t *testing.T) {
	checks := []struct {
		name string
		got  string
		want string
	}{
		{"type nil/string", TypeErrFlat("nil", "string"), "expected type <nil>, got string"},
		{"type map/named", TypeErrFlat("map", "named"), "expected type map[string]interface {}, got ereal.namedValue"},
		{"type pointer/func", TypeErrFlat("pointer", "func"), "expected type *ereal.namedPointer, got func()"},
		{"unknown fallback", TypeErrUnknown("unsupported", "other"), "expected type ereal.namedValue, got ereal.namedValue"},
		{"handler stack", HandlerErrorFlat("boom", "stack line 1\nstack line 2\n"), "boom in:\nstack line 1\nstack line 2\n"},
		{"new flattened stack", NewFlat("boom", "captured stack\n"), "boom in:\ncaptured stack\n"},
	}
	for _, tc := range checks {
		t.Run(tc.name, func(t *testing.T) {
			if tc.got != tc.want {
				t.Fatalf("got %q, want %q", tc.got, tc.want)
			}
		})
	}
}

func TestRustWrapperNilErrorFailure(t *testing.T) {
	defer func() {
		message := ""
		switch value := recover().(type) {
		case error:
			message = value.Error()
		case string:
			message = value
		default:
			message = "<unknown>"
		}
		if !strings.Contains(message, "nil pointer dereference") {
			t.Fatalf("panic = %v, want nil pointer dereference", message)
		}
	}()
	HandlerErrorNilFlat("deterministic stack")
}
