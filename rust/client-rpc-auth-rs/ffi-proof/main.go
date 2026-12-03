// Static FFI proof harness: runs every recorded case against the Rust STATIC
// archive through the generated JSON cgo interface, proving static linkage.
package main

/*
#cgo LDFLAGS: -L${SRCDIR}/../target/release -Wl,-Bstatic -lclient_rpc_auth_rs -Wl,-Bdynamic -lpthread -ldl -lm
#include <stdlib.h>
char *rust_anything_call(const char *name, const char *args);
void rust_anything_free(char *ptr);
*/
import "C"

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"reflect"
	"unsafe"
)

type rec struct {
	Fn    string            `json:"fn"`
	Args  []json.RawMessage `json:"args"`
	Ok    json.RawMessage   `json:"ok"`
	Error *string           `json:"error"`
}

type answer struct {
	Ok    json.RawMessage `json:"ok"`
	Error *string         `json:"error"`
	Panic *string         `json:"panic"`
}

func call(name string, argsJSON string) (json.RawMessage, error) {
	cName := C.CString(name)
	defer C.free(unsafe.Pointer(cName))
	cArgs := C.CString(argsJSON)
	defer C.free(unsafe.Pointer(cArgs))
	out := C.rust_anything_call(cName, cArgs)
	defer C.rust_anything_free(out)
	var a answer
	if err := json.Unmarshal([]byte(C.GoString(out)), &a); err != nil {
		panic(err)
	}
	if a.Panic != nil {
		panic(*a.Panic)
	}
	if a.Error != nil {
		return nil, errors.New(*a.Error)
	}
	return a.Ok, nil
}

func main() {
	data, err := os.ReadFile("../cases.jsonl")
	if err != nil {
		panic(err)
	}
	total, passed := 0, 0
	for _, line := range bytes.Split(data, []byte("\n")) {
		if len(bytes.TrimSpace(line)) == 0 {
			continue
		}
		var c rec
		if err := json.Unmarshal(line, &c); err != nil {
			panic(err)
		}
		var argsJSON []byte
		argsJSON = append(argsJSON, '[')
		for i, raw := range c.Args {
			if i > 0 {
				argsJSON = append(argsJSON, ',')
			}
			argsJSON = append(argsJSON, raw...)
		}
		argsJSON = append(argsJSON, ']')
		got, gerr := call(c.Fn, string(argsJSON))
		total++
		if c.Error != nil {
			if gerr != nil && gerr.Error() == *c.Error {
				passed++
			} else {
				fmt.Printf("MISMATCH %s args=%s want error %q got err=%v ok=%s\n", c.Fn, c.Args, *c.Error, gerr, got)
			}
			continue
		}
		if gerr != nil {
			fmt.Printf("MISMATCH %s args=%s unexpected error %v\n", c.Fn, c.Args, gerr)
			continue
		}
		var want, actual any
		if err := json.Unmarshal(c.Ok, &want); err != nil {
			panic(err)
		}
		if err := json.Unmarshal(got, &actual); err != nil {
			panic(err)
		}
		if reflect.DeepEqual(want, actual) {
			passed++
		} else {
			fmt.Printf("MISMATCH %s args=%s want %s got %s\n", c.Fn, c.Args, c.Ok, got)
		}
	}
	fmt.Printf("ffi-proof: %d/%d recorded cases match through the statically-linked Rust archive\n", passed, total)
	if passed != total {
		os.Exit(1)
	}
}
