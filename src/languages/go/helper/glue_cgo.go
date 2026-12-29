//go:build !wasip1

package main

/*
#include <stdint.h>
#include <stdlib.h>
// The program has this, and Go looks for it before there is one.
extern __attribute__((weak)) void lidra_entry_ask(const char *message, int64_t size, char **answer, int64_t *answered);
*/
import "C"
import "unsafe"

func send(message []byte) []byte {
	var answer *C.char
	var size C.int64_t
	C.lidra_entry_ask((*C.char)(unsafe.Pointer(&message[0])), C.int64_t(len(message)), &answer, &size)
	made := C.GoBytes(unsafe.Pointer(answer), C.int(size))
	C.free(unsafe.Pointer(answer))
	return made
}
