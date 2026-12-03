package main

import (
	"encoding/json"
	"testing"
)

func TestStaticRustFFIBoundaries(t *testing.T) {
	cases := []struct {
		name string
		args string
		want string
	}{
		{name: "missing-directory", args: `["/definitely/missing/rust-anything-ipfswatch"]`, want: "error"},
		{name: "empty-hidden", args: `[""]`, want: "false"},
		{name: "dot-hidden", args: `["."]`, want: "false"},
		{name: "leading-hidden", args: `[".cache"]`, want: "true"},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got, err := call(map[string]string{
				"missing-directory": "IsDirectory",
				"empty-hidden":      "IsHidden",
				"dot-hidden":        "IsHidden",
				"leading-hidden":    "IsHidden",
			}[tc.name], tc.args)
			if tc.want == "error" {
				if err == nil {
					t.Fatalf("call(%s) expected an error, got %s", tc.args, got)
				}
				return
			}
			if err != nil {
				t.Fatalf("call(%s): %v", tc.args, err)
			}
			var actual bool
			if err := json.Unmarshal(got, &actual); err != nil {
				t.Fatalf("decode result %s: %v", got, err)
			}
			want := tc.want == "true"
			if actual != want {
				t.Fatalf("got %v, want %v", actual, want)
			}
		})
	}
}
