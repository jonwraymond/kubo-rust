package unitformat

import "testing"

func TestFormatGeneratedTypedWrapperBoundaries(t *testing.T) {
	cases := []struct {
		name  string
		input int64
		want  string
	}{
		{name: "sub-kilobyte", input: 0, want: "0 B"},
		{name: "exact-kilobyte", input: 1024, want: "1024 B"},
		{name: "kilobyte-threshold", input: 1025, want: "1 KB"},
		{name: "exact-megabyte", input: 1 << 20, want: "1024 KB"},
		{name: "negative", input: -1, want: "-1 B"},
		{name: "min-int64", input: -1 << 63, want: "-9223372036854775808 B"},
		{name: "max-int64", input: 1<<63 - 1, want: "7 EB"},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if got := Format(tc.input); got != tc.want {
				t.Fatalf("Format(%d) = %q, want %q", tc.input, got, tc.want)
			}
		})
	}
}
