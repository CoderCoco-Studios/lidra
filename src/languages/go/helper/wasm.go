//go:build wasip1

package main

import "unsafe"

// What the program was given room for, by where it is.
var rooms = map[uint32][]byte{}

//go:wasmexport malloc
func malloc(size uint32) uint32 {
	room := make([]byte, size+8)
	at := uint32(uintptr(unsafe.Pointer(&room[0])))
	rooms[at] = room
	return at
}

//go:wasmexport free
func free(at uint32) { delete(rooms, at) }

//go:wasmexport lidra_entry
func entry(message, to, size uint32) {
	out := answer(rooms[message])
	//glue: out = withEnded(out)
	at := malloc(uint32(len(out)))
	copy(rooms[at], out)
	*(*uint32)(unsafe.Pointer(uintptr(to))) = at
	*(*int64)(unsafe.Pointer(uintptr(size))) = int64(len(out))
}
