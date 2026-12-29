package main
import ("unsafe";"github.com/gosimple/slug")
var keep=map[uint32][]byte{}
//go:wasmexport room
func room(n uint32) uint32 {b:=make([]byte,n+1);p:=uint32(uintptr(unsafe.Pointer(&b[0])));keep[p]=b;return p}
//go:wasmexport slug_of
func slugOf(p,n uint32) uint64 {s:=slug.Make(string(keep[p][:n]));b:=append([]byte(s),0);q:=uint32(uintptr(unsafe.Pointer(&b[0])));keep[q]=b;return uint64(q)<<32|uint64(len(s))}
func main(){}
