// Scalar/JSON boundary adapter for config/serialize.
//
// The production package operates on *config.Config and any types, which cannot
// cross the Rust FFI boundary. This adapter flattens those to JSON string
// inputs/outputs while matching the real semantic contract:
//  - os.IsNotExist maps to the "ipfs not initialized" error
//  - JSON decode failures wrap as "failure to decode config: ..."
//  - WriteConfigFile creates directories (0755) and writes atomically (0600)
//  - config.Marshal = json.MarshalIndent with "  " indent
//
// Every exported function here mirrors the real serialize function semantics
// but with string parameters instead of any / *config.Config.
package serializeflat

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"

	"github.com/facebookgo/atomicfile"
)

// ErrNotInitialized is returned when the config file doesn't exist.
var ErrNotInitialized = fmt.Errorf("ipfs not initialized, please run 'ipfs init'")

// SerializeReadFlat reads a config file and returns its raw JSON content.
// It mirrors ReadConfigFile but returns the JSON payload as a string
// instead of decoding into an any target.
func SerializeReadFlat(filename string) (string, error) {
	f, err := os.Open(filename)
	if err != nil {
		if os.IsNotExist(err) {
			return "", ErrNotInitialized
		}
		return "", err
	}
	defer f.Close()

	var raw json.RawMessage
	if err := json.NewDecoder(f).Decode(&raw); err != nil {
		return "", fmt.Errorf("failure to decode config: %w", err)
	}
	// Return compact representation so both Go and Rust encode identically.
	buf, err := json.Marshal(raw)
	if err != nil {
		return "", fmt.Errorf("failure to decode config: %w", err)
	}
	return string(buf), nil
}

// SerializeWriteFlat writes JSON to a config file, matching WriteConfigFile.
// It validates the input as valid JSON, re-encodes with MarshalIndent to match
// config.Marshal, creates parent directories with 0o755, and writes atomically
// via atomicfile with mode 0o600.
func SerializeWriteFlat(rawJSON string, filename string) error {
	var val any
	if err := json.Unmarshal([]byte(rawJSON), &val); err != nil {
		return err
	}

	buf, err := json.MarshalIndent(val, "", "  ")
	if err != nil {
		return err
	}

	if err := os.MkdirAll(filepath.Dir(filename), 0o755); err != nil {
		return err
	}

	f, err := atomicfile.New(filename, 0o600)
	if err != nil {
		return err
	}
	defer f.Close()

	_, err = f.Write(buf)
	if err != nil {
		return err
	}
	return f.Close()
}

// SerializeLoadFlat reads a config file and returns the raw JSON, matching Load.
func SerializeLoadFlat(filename string) (string, error) {
	return SerializeReadFlat(filename)
}
