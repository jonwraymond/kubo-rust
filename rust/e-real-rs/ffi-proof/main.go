package main

import (
	"fmt"
	ereal "rust-anything.local/e_real_rs"
)

func main() {
	cases := []string{
		ereal.TypeErrFlat("nil", "string"),
		ereal.TypeErrUnknown("unsupported", "int"),
		ereal.HandlerErrorFlat("boom", "goroutine 1 [running]:\nmain.main()\n"),
		ereal.NewFlat("new-error", "captured stack\n"),
	}
	for _, got := range cases {
		fmt.Println(got)
	}
}
