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
		{name: "sub-kilobyte", args: "[0]", want: "0 B"},
		{name: "exact-kilobyte", args: "[1024]", want: "1024 B"},
		{name: "kilobyte-threshold", args: "[1025]", want: "1 KB"},
		{name: "exact-megabyte", args: "[1048576]", want: "1024 KB"},
		{name: "negative", args: "[-1]", want: "-1 B"},
		{name: "min-int64", args: "[-9223372036854775808]", want: "-9223372036854775808 B"},
		{name: "max-int64", args: "[9223372036854775807]", want: "7 EB"},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got, err := call("Format", tc.args)
			if err != nil {
				t.Fatalf("call(%s): %v", tc.args, err)
			}
			var actual string
			if err := json.Unmarshal(got, &actual); err != nil {
				t.Fatalf("decode result %s: %v", got, err)
			}
			if actual != tc.want {
				t.Fatalf("Format(%s) = %q, want %q", tc.args, actual, tc.want)
			}
		})
	}
}
