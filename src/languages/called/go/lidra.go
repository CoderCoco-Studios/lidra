package LIDRA_PACKAGE

// What stands between Go's values and the bytes that a Lidra library works with. The
// design is in docs/intent/called/called-design.md of Lidra.

// #include "lidra.h"
import "C"

import (
	"encoding/binary"
	"errors"
	"math"
	"runtime/cgo"
	"unsafe"
)

// out is a value as the library reads it.
type out struct {
	bytes []byte
}

// in is a value as the library gives it.
type in struct {
	bytes []byte
}

func (to *out) flag(it bool) {
	if it {
		to.bytes = append(to.bytes, 1)
	} else {
		to.bytes = append(to.bytes, 0)
	}
}

func (to *out) count(it int) {
	if uint64(it) > math.MaxUint32 {
		panic("the library takes no more than 4,294,967,295 of a kind")
	}
	to.bytes = binary.LittleEndian.AppendUint32(to.bytes, uint32(it))
}

func (from *in) part(size int) []byte {
	part := from.bytes[:size]
	from.bytes = from.bytes[size:]
	return part
}

func (from *in) flag() bool {
	return from.part(1)[0] == 1
}

func (from *in) count() int {
	return int(binary.LittleEndian.Uint32(from.part(4)))
}

// Kinds of values.

func putBool(to *out, it bool) {
	to.flag(it)
}

func takeBool(from *in) bool {
	return from.flag()
}

func putWhole[T int | int8 | int16 | int32 | uint8 | uint16 | uint32 | uint64](to *out, it T) {
	to.bytes = binary.LittleEndian.AppendUint64(to.bytes, uint64(it))
}

func takeWhole[T int | int8 | int16 | int32 | uint8 | uint16 | uint32 | uint64](from *in) T {
	return T(binary.LittleEndian.Uint64(from.part(8)))
}

func putFloat[T float32 | float64](to *out, it T) {
	to.bytes = binary.LittleEndian.AppendUint64(to.bytes, math.Float64bits(float64(it)))
}

func takeFloat[T float32 | float64](from *in) T {
	return T(math.Float64frombits(binary.LittleEndian.Uint64(from.part(8))))
}

func putText(to *out, it string) {
	to.count(len(it))
	to.bytes = append(to.bytes, it...)
}

func takeText(from *in) string {
	return string(from.part(from.count()))
}

func putBytes(to *out, it []byte) {
	to.count(len(it))
	to.bytes = append(to.bytes, it...)
}

func takeBytes(from *in) []byte {
	return append([]byte{}, from.part(from.count())...)
}

func putOption[T any](to *out, it *T, put func(*out, T)) {
	to.flag(it != nil)
	if it != nil {
		put(to, *it)
	}
}

func takeOption[T any](from *in, take func(*in) T) *T {
	if !from.flag() {
		return nil
	}
	it := take(from)
	return &it
}

// putCases writes one of several cases, which is nil where there is none.
func putCases[T any](to *out, it T, put func(*out, T)) {
	to.flag(any(it) != nil)
	if any(it) != nil {
		put(to, it)
	}
}

func takeCases[T any](from *in, take func(*in) T) (it T) {
	if from.flag() {
		it = take(from)
	}
	return it
}

func putList[T any](to *out, it []T, put func(*out, T)) {
	to.count(len(it))
	for _, one := range it {
		put(to, one)
	}
}

func takeList[T any](from *in, take func(*in) T) []T {
	it := make([]T, from.count())
	for at := range it {
		it[at] = take(from)
	}
	return it
}

// Calls.

// ask runs a function of the caller's.
type ask func(from *in, to *out) error

// asked is what the library can ask for during one call.
type asked struct {
	asks []ask
	// What one of them failed with, which the library does not know.
	failed error
	// What one of them panicked with.
	panicked any
	isPanic  bool
}

// errListed says that the library knows the error, and that it is written.
var errListed = errors.New("the library knows this error")

// LIDRA_ASK runs a function of the caller's, on the thread that made the call.
//
//export LIDRA_ASK
func LIDRA_ASK(with C.uintptr_t, which C.int, given *C.uint8_t, size C.int64_t, made **C.uint8_t, madeSize *C.int64_t) (how C.int) {
	asked := cgo.Handle(with).Value().(*asked)
	defer func() {
		if why := recover(); why != nil {
			asked.panicked, asked.isPanic = why, true
			how = 3
		}
	}()
	var to out
	switch err := asked.asks[which](&in{copied(given, size)}, &to); err {
	case nil:
	case errListed:
		how = 1
	default:
		asked.failed = err
		return 3
	}
	room := C.malloc(C.size_t(len(to.bytes) + 1))
	copy(unsafe.Slice((*byte)(room), len(to.bytes)), to.bytes)
	*made, *madeSize = (*C.uint8_t)(room), C.int64_t(len(to.bytes))
	return how
}

func copied(at *C.uint8_t, size C.int64_t) []byte {
	return append([]byte{}, unsafe.Slice((*byte)(at), size)...)
}

// run calls the library. It gives the result, or the error that the call fails with.
func run(what int, given *out, asks ...ask) (*in, error) {
	var asked asked
	var with cgo.Handle
	if len(asks) > 0 {
		asked.asks = asks
		with = cgo.NewHandle(&asked)
		defer with.Delete()
	}
	made := C.LIDRA_GO(C.int(what), (*C.uint8_t)(unsafe.SliceData(given.bytes)), C.int64_t(len(given.bytes)), C.uintptr_t(with))
	bytes := copied(made.bytes, made.size)
	C.free(unsafe.Pointer(made.bytes))
	switch {
	case made.how == 0:
		return &in{bytes}, nil
	case made.how == 1:
		return nil, takeError(&in{bytes})
	case asked.isPanic:
		panic(asked.panicked)
	case asked.failed != nil:
		return nil, asked.failed
	case made.how == 4:
		panic("what it was given is not " + string(bytes))
	default:
		panic(string(bytes))
	}
}

// sure calls a function of the library that lists no errors.
func sure(what int, given *out, asks ...ask) *in {
	from, err := run(what, given, asks...)
	if err != nil {
		panic(err)
	}
	return from
}
