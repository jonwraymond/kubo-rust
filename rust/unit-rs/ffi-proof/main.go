// Static FFI proof harness: runs every recorded case against the Rust STATIC
// archive through the generated JSON cgo interface, proving static linkage.
package main

/*
#cgo LDFLAGS: -L${SRCDIR}/../target/release -Wl,-Bstatic -lunit_rs -Wl,-Bdynamic -lpthread -ldl -lm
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

type recordedCase struct {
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
	if out == nil {
		return nil, errors.New("rust_anything_call returned NULL")
	}
	var answer answer
	if err := json.Unmarshal([]byte(C.GoString(out)), &answer); err != nil {
		return nil, err
	}
	if answer.Panic != nil {
		return nil, errors.New(*answer.Panic)
	}
	if answer.Error != nil {
		return nil, errors.New(*answer.Error)
	}
	return answer.Ok, nil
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
		var c recordedCase
		if err := json.Unmarshal(line, &c); err != nil {
			panic(err)
		}
		args := make([][]byte, len(c.Args))
		for i := range c.Args {
			args[i] = c.Args[i]
		}
		argsJSON := append([]byte{'['}, bytes.Join(args, []byte{','})...)
		argsJSON = append(argsJSON, ']')
		got, callErr := call(c.Fn, string(argsJSON))
		total++
		if c.Error != nil {
			if callErr != nil && callErr.Error() == *c.Error {
				passed++
			} else {
				fmt.Printf("MISMATCH %s args=%s want error %q got err=%v ok=%s\n", c.Fn, c.Args, *c.Error, callErr, got)
			}
			continue
		}
		if callErr != nil {
			fmt.Printf("MISMATCH %s args=%s unexpected error %v\n", c.Fn, c.Args, callErr)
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
