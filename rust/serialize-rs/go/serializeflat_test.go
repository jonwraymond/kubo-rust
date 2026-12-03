package serializeflat

import (
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

// TestRoundTrip proves the cgo wrapper links and calls the Rust library:
// write a config through Rust, read it back through Rust, compare semantics.
func TestRoundTrip(t *testing.T) {
	dir := t.TempDir()
	filename := filepath.Join(dir, "sub", "config")

	in := `{"Identity":{"PeerID":"12D3KooWTest"},"Addresses":{"API":"/ip4/127.0.0.1/tcp/5001"},"n":3,"html":"<b>&</b>"}`
	if err := SerializeWriteFlat(in, filename); err != nil {
		t.Fatalf("SerializeWriteFlat: %v", err)
	}

	// atomicfile semantics: 0600, no temp files left behind.
	st, err := os.Stat(filename)
	if err != nil {
		t.Fatalf("stat: %v", err)
	}
	if runtime.GOOS != "windows" {
		if perm := st.Mode().Perm(); perm != 0o600 {
			t.Fatalf("mode = %o, want 600", perm)
		}
	}
	entries, err := os.ReadDir(filepath.Dir(filename))
	if err != nil {
		t.Fatalf("readdir: %v", err)
	}
	for _, e := range entries {
		if e.Name() != "config" {
			t.Fatalf("stray temp file: %s", e.Name())
		}
	}

	// Go's MarshalIndent HTML-escapes <, >, & and appends a newline.
	data, err := os.ReadFile(filename)
	if err != nil {
		t.Fatalf("readfile: %v", err)
	}
	if !strings.Contains(string(data), `"\u003cb\u003e\u0026\u003c/b\u003e"`) {
		t.Fatalf("written file is not Go-HTML-escaped JSON:\n%s", data)
	}
	if !strings.HasSuffix(string(data), "}\n") {
		t.Fatalf("written file lacks trailing newline: %q", data[len(data)-4:])
	}

	got, err := SerializeReadFlat(filename)
	if err != nil {
		t.Fatalf("SerializeReadFlat: %v", err)
	}
	if !strings.Contains(got, `"PeerID":"12D3KooWTest"`) {
		t.Fatalf("read lost data: %s", got)
	}

	loaded, err := SerializeLoadFlat(filename)
	if err != nil {
		t.Fatalf("SerializeLoadFlat: %v", err)
	}
	if loaded != got {
		t.Fatalf("load != read: %q vs %q", loaded, got)
	}
}

func TestMissingFile(t *testing.T) {
	_, err := SerializeReadFlat(filepath.Join(t.TempDir(), "nope"))
	if err == nil || err.Error() != "ipfs not initialized, please run 'ipfs init'" {
		t.Fatalf("err = %v, want ipfs-not-initialized", err)
	}
}

func TestDecodeError(t *testing.T) {
	dir := t.TempDir()
	bad := filepath.Join(dir, "config")
	if err := os.WriteFile(bad, []byte("{oops"), 0o600); err != nil {
		t.Fatal(err)
	}
	_, err := SerializeLoadFlat(bad)
	if err == nil || !strings.HasPrefix(err.Error(), "failure to decode config: ") {
		t.Fatalf("err = %v, want decode failure", err)
	}
}
