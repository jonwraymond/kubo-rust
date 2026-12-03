package main

import (
	"encoding/hex"
	"encoding/json"
	"strings"
	"testing"
)

const expectedUsage = "Usage: go-sleep <duration>\nValid time units are \"ns\", \"us\" (or \"µs\"), \"ms\", \"s\", \"m\", \"h\".\nSee https://godoc.org/time#ParseDuration for more.\n"

func TestStaticRustFFIBoundaries(t *testing.T) {
	cases := []struct {
		name string
		args string
		want string
	}{
		{name: "one-second", args: `["go-sleep","1s",2]`, want: "exit=0\nsleep_ns=1000000000\nstdout_hex=\nstderr_hex="},
		{name: "fraction-millis", args: `["go-sleep","1.5ms",2]`, want: "exit=0\nsleep_ns=1500000\nstdout_hex=\nstderr_hex="},
		{name: "invalid-unit", args: `["go-sleep","5s",3]`, want: "exit=255\nsleep_ns=0\nstdout_hex=\nstderr_hex="},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got, err := call("Run", tc.args)
			if err != nil {
				t.Fatalf("call(%s): %v", tc.args, err)
			}
			var actual string
			if err := json.Unmarshal(got, &actual); err != nil {
				t.Fatalf("decode result %s: %v", got, err)
			}
			if tc.name == "invalid-unit" {
				parts := strings.SplitN(actual, "stderr_hex=", 2)
				wantPrefix := strings.TrimSuffix(tc.want, "stderr_hex=")
				if len(parts) != 2 || parts[0] != wantPrefix {
					t.Fatalf("Run(%s) prefix = %q, want %q", tc.args, parts[0], wantPrefix)
				}
				stderr, err := hex.DecodeString(strings.TrimSuffix(parts[1], "\n"))
				if err != nil {
					t.Fatalf("decode stderr_hex %q: %v", parts[1], err)
				}
				if string(stderr) != expectedUsage {
					t.Fatalf("decoded stderr = %q, want usage text %q", stderr, expectedUsage)
				}
				return
			}
			if actual != tc.want {
				t.Fatalf("Run(%s) = %q, want %q", tc.args, actual, tc.want)
			}
		})
	}
}
