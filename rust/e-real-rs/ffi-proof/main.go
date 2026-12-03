package main

import (
	"fmt"
	"os"
	"strings"

	ereal "rust-anything.local/e_real_rs"
)

type proofCase struct {
	name string
	got  string
	want string
}

func main() {
	checks := []proofCase{
		{"type nil/string", ereal.TypeErrFlat("nil", "string"), "expected type <nil>, got string"},
		{"type rune/byte", ereal.TypeErrFlat("rune", "byte"), "expected type int32, got uint8"},
		{"unknown tags", ereal.TypeErrUnknown("unsupported", "int"), "expected type ereal.namedValue, got int"},
		{"handler", ereal.HandlerErrorFlat("boom", "goroutine 1 [running]:\nmain.main()\n"), "boom in:\ngoroutine 1 [running]:\nmain.main()\n"},
		{"new", ereal.NewFlat("new-error", "captured stack\n"), "new-error in:\ncaptured stack\n"},
	}
	failed := false
	for _, tc := range checks {
		if tc.got != tc.want {
			failed = true
			fmt.Fprintf(os.Stderr, "FAIL %s: got %q want %q\n", tc.name, tc.got, tc.want)
			continue
		}
		fmt.Printf("PASS %s\n", tc.name)
	}
	func() {
		defer func() {
			value := recover()
			if value == nil {
				failed = true
				fmt.Fprintln(os.Stderr, "FAIL nil failure: no panic")
				return
			}
			message := fmt.Sprint(value)
			if !strings.Contains(message, "nil pointer dereference") {
				failed = true
				fmt.Fprintf(os.Stderr, "FAIL nil failure: panic %q\n", message)
				return
			}
			fmt.Println("PASS nil failure")
		}()
		ereal.HandlerErrorNilFlat("deterministic stack")
	}()
	if failed {
		os.Exit(1)
	}
}
