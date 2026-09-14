// JSON-only test adapter; delegates behavior to the reference package.
package commonjson

import (
    "encoding/json"
    "fmt"
    "strings"
    common "github.com/ipfs/kubo/repo/common"
)

// Apply invokes a map operation through a JSON boundary.
func Apply(operation string, document string, key string, value string) (string, error) {
    var object map[string]any
    if err := json.Unmarshal([]byte(document), &object); err != nil { return "", err }
    var result any
    switch operation {
    case "get":
        var err error
        result, err = common.MapGetKV(object, key)
        if err != nil { return "", err }
    case "set":
        var input any
        if err := json.Unmarshal([]byte(value), &input); err != nil { return "", err }
        if err := common.MapSetKV(object, key, input); err != nil { return "", err }
        result = object
    case "merge":
        var right map[string]any
        if err := json.Unmarshal([]byte(value), &right); err != nil { return "", err }
        result = common.MapMergeDeep(object, right)
    default:
        return "", fmt.Errorf("unsupported operation: %s", operation)
    }
    var out strings.Builder
    encoder := json.NewEncoder(&out)
    encoder.SetEscapeHTML(false)
    if err := encoder.Encode(result); err != nil { return "", err }
    return strings.TrimSuffix(out.String(), "\n"), nil
}
