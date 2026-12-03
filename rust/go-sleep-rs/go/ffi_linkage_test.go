package gosleep

// Runtime FFI linkage verification through the generated Go wrapper.
import "testing"

func TestFFILinkageRuntime(t *testing.T) {
	cases := []struct {
		argv0    string
		duration string
		argc     int64
		prefix   string
	}{
		{"go-sleep", "1s", 2, "exit=0\nsleep_ns=1000000000\n"},
		{"go-sleep", "1.5ms", 2, "exit=0\nsleep_ns=1500000\n"},
		{"go-sleep", "0", 2, "exit=0\nsleep_ns=0\n"},
		{"go-sleep", "bad", 2, "exit=255\nsleep_ns=0\n"},
		{"go-sleep", "", 1, "exit=255\nsleep_ns=0\n"},
	}
	for _, tc := range cases {
		got := Run(tc.argv0, tc.duration, tc.argc)
		if len(got) < len(tc.prefix) || got[:len(tc.prefix)] != tc.prefix {
			t.Fatalf("Run(%q,%q,%d) = %q, want prefix %q", tc.argv0, tc.duration, tc.argc, got, tc.prefix)
		}
	}
}
