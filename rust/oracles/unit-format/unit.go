// Scalar-only test adapter; delegates behavior to the reference package.
package unitformat

import unit "github.com/ipfs/kubo/thirdparty/unit"

// Format renders a byte count exactly like unit.Information(v).String().
func Format(v int64) string {
	return unit.Information(v).String()
}
