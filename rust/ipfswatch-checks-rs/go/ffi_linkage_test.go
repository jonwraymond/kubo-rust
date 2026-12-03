package ipfswatchchecks

// Runtime FFI linkage verification through the generated Go wrapper.
// Test data only: a temp dir and a temp file created inside this test.
import (
	"os"
	"path/filepath"
	"testing"
)

func TestFFILinkageRuntime(t *testing.T) {
	base := t.TempDir()
	sub := filepath.Join(base, "d")
	if err := os.Mkdir(sub, 0o755); err != nil {
		t.Fatalf("mkdir: %v", err)
	}
	f := filepath.Join(base, "f")
	if err := os.WriteFile(f, []byte("x"), 0o644); err != nil {
		t.Fatalf("write: %v", err)
	}

	// IsDirectory over real paths.
	if got, err := IsDirectory(sub); err != nil || !got {
		t.Fatalf("IsDirectory(dir) = %v, %v", got, err)
	}
	if got, err := IsDirectory(f); err != nil || got {
		t.Fatalf("IsDirectory(file) = %v, %v", got, err)
	}
	if _, err := IsDirectory(filepath.Join(base, "nope")); err == nil {
		t.Fatal("IsDirectory(nonexistent) expected error")
	}

	// IsHidden edges.
	cases := []struct {
		in   string
		want bool
	}{
		{filepath.Join(base, ".git"), true},
		{filepath.Join(base, ".hidden"), true},
		{"." + string(os.PathSeparator), false}, // Base(".") == "." → false
		{string(os.PathSeparator) + "." + string(os.PathSeparator), false},
		{filepath.Join(base, "visible"), false},
		{"", false},
		{".", false},
	}
	for _, c := range cases {
		if got := IsHidden(c.in); got != c.want {
			t.Errorf("IsHidden(%q) = %v, want %v", c.in, got, c.want)
		}
	}
}