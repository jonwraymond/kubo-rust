// Manual FFI proof harness: runs every recorded case through the Go wrapper
// that cgo-links the freshly built Rust shared library, and compares results.
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"

	pkg "rust-anything.local/client_rpc_auth_rs"
)

type rec struct {
	Fn    string            `json:"fn"`
	Args  []json.RawMessage `json:"args"`
	Ok    json.RawMessage   `json:"ok"`
	Error *string           `json:"error"`
}

func str(raw json.RawMessage) string {
	var s string
	if err := json.Unmarshal(raw, &s); err != nil {
		panic(err)
	}
	return s
}

func boolean(raw json.RawMessage) bool {
	var b bool
	if err := json.Unmarshal(raw, &b); err != nil {
		panic(err)
	}
	return b
}

func integer(raw json.RawMessage) int {
	var n int
	if err := json.Unmarshal(raw, &n); err != nil {
		panic(err)
	}
	return n
}

func main() {
	data, err := os.ReadFile("../cases.jsonl")
	if err != nil {
		panic(err)
	}
	total, passed := 0, 0
	for _, line := range bytes.Split(data, []byte("\n")) {
		if len(bytes.TrimSpace(line)) == 0 {
			continue
		}
		var c rec
		if err := json.Unmarshal(line, &c); err != nil {
			panic(err)
		}
		var got any
		var gerr error
		switch c.Fn {
		case "NewAuthFlat":
			got = pkg.NewAuthFlat(str(c.Args[0]), boolean(c.Args[1]))
		case "AuthRoundTripFlat":
			got, gerr = pkg.AuthRoundTripFlat(str(c.Args[0]), str(c.Args[1]), str(c.Args[2]))
		case "AuthRoundTripNilHeader":
			got = pkg.AuthRoundTripNilHeader(str(c.Args[0]))
		case "AuthRoundTripStatusCode":
			got, gerr = pkg.AuthRoundTripStatusCode(str(c.Args[0]), str(c.Args[1]), integer(c.Args[2]))
		default:
			panic("unknown fn " + c.Fn)
		}
		total++
		if c.Error != nil {
			if gerr != nil && gerr.Error() == *c.Error {
				passed++
			} else {
				fmt.Printf("MISMATCH %s args=%s want error %q got %v %v\n", c.Fn, c.Args, *c.Error, gerr, got)
			}
			continue
		}
		var want json.RawMessage = c.Ok
		var wantStr string
		var wantInt int
		isInt := c.Fn == "AuthRoundTripStatusCode"
		if isInt {
			if err := json.Unmarshal(want, &wantInt); err != nil {
				panic(err)
			}
		} else {
			if err := json.Unmarshal(want, &wantStr); err != nil {
				panic(err)
			}
		}
		match := false
		if isInt {
			if gerr == nil && got.(int) == wantInt {
				match = true
			}
		} else {
			if gerr == nil && got.(string) == wantStr {
				match = true
			}
		}
		if match {
			passed++
		} else {
			fmt.Printf("MISMATCH %s args=%s want %s got %v %v\n", c.Fn, c.Args, want, gerr, got)
		}
	}
	fmt.Printf("ffi-proof: %d/%d recorded cases match through the cgo-linked Rust library\n", passed, total)
	if passed != total {
		os.Exit(1)
	}
}
