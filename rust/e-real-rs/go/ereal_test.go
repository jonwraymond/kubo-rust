package ereal

import (
	"strings"
	"testing"
)

func TestCoreCommandsEThroughCgo(t *testing.T) {
	checks := []struct {
		name string
		got  string
		want string
	}{
		{"nil and string", TypeErrFlat("nil", "string"), "expected type <nil>, got string"},
		{"aliases", TypeErrFlat("rune", "byte"), "expected type int32, got uint8"},
		{"pointer and func", TypeErrFlat("pointer", "func"), "expected type *ereal.namedPointer, got ereal.namedFunc"},
		{"channel", TypeErrFlat("chan", "named-error"), "expected type ereal.namedChan, got ereal.namedError"},
		{"unknown fallback", TypeErrUnknown("unsupported", "other"), "expected type ereal.namedValue, got ereal.namedValue"},
		{"handler", HandlerErrorFlat("boom", "stack line 1\nstack line 2"), "boom in:\nstack line 1\nstack line 2"},
		{"new", NewFlat("日本語 👍🏽", "captured stack\n"), "日本語 👍🏽 in:\ncaptured stack\n"},
	}
	for _, tc := range checks {
		t.Run(tc.name, func(t *testing.T) {
			if tc.got != tc.want {
				t.Fatalf("got %q, want %q", tc.got, tc.want)
			}
		})
	}
}

func TestCoreCommandsENilFailureThroughCgo(t *testing.T) {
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
