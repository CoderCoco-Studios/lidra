//go:build !wasip1

package main

/*
#include <stdint.h>
#include <stdlib.h>
*/
import "C"
import "unsafe"

// Works on one message, whose end only its parts say. The answer is the program's to free.
//
//export lidra_entry
func lidra_entry(message *C.char, to **C.char, size *C.int64_t) {
	out := answer(unsafe.Slice((*byte)(unsafe.Pointer(message)), 1<<40))
	//glue: out = withEnded(out)
	*to = (*C.char)(C.CBytes(out))
	*size = C.int64_t(len(out))
}
