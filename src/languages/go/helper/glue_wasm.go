//go:build wasip1

package main

import "unsafe"

// Has the program run a function, and gives the size of its answer.
//
//go:wasmimport lidra call
func ask(message unsafe.Pointer, size uint32) uint32

//go:wasmimport lidra reply
func reply(to unsafe.Pointer)

func send(message []byte) []byte {
	made := make([]byte, ask(unsafe.Pointer(&message[0]), uint32(len(message))))
	reply(unsafe.Pointer(&made[0]))
	return made
}
