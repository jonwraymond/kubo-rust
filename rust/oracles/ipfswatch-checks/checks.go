// Scalar-only test adapter; behavior copied verbatim from
// cmd/ipfswatch/main.go (IsDirectory, IsHidden) so the oracle builds
// offline without the fsnotify/core dependency tree.
package ipfswatchchecks

import (
	"os"
	"path/filepath"
)

// IsDirectory mirrors cmd/ipfswatch/main.go IsDirectory.
func IsDirectory(path string) (bool, error) {
	fileInfo, err := os.Stat(path)
	if err != nil {
		return false, err
	}
	return fileInfo.IsDir(), nil
}

// IsHidden mirrors cmd/ipfswatch/main.go IsHidden.
func IsHidden(path string) bool {
	path = filepath.Base(path)
	if path == "." || path == "" {
		return false
	}
	if rune(path[0]) == rune('.') {
		return true
	}
	return false
}
