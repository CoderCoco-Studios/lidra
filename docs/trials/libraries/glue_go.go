package main

import (
	"errors"
	"fmt"
	"io/fs"
	"regexp"
	"slices"
	"testing/fstest"
	"unsafe"
)

//go:wasmimport lidra call
//go:noescape
func ask(which int32, at unsafe.Pointer, size int32) int64

type stopped struct{ which int32 }

func (stopped) Error() string { return "stopped" }

var room [4096]byte

//go:wasmexport roomfor
func roomfor() unsafe.Pointer { return unsafe.Pointer(&room) }

// Calls the program's function with a text, and gives back its text.
func text(which int32, it string) string {
	copy(room[:], it)
	size := ask(which, unsafe.Pointer(&room), int32(len(it)))
	if size < 0 {
		panic(stopped{which})
	}
	return string(room[:size])
}

func guard(do func() string) (out int32) {
	defer func() {
		if it := recover(); it != nil {
			if _, ok := it.(stopped); ok {
				out = -1
				return
			}
			fmt.Println("other panic", it)
			out = -2
		}
	}()
	return int32(copy(room[:], do()))
}

var held = regexp.MustCompile(`[a-z]+`)

//go:wasmexport replace
func replace(which int32) int32 {
	return guard(func() string {
		return held.ReplaceAllStringFunc("one two three", func(it string) string { return text(which, it) })
	})
}

//go:wasmexport sort
func sort(which int32) int32 {
	return guard(func() string {
		all := []string{"pear", "fig", "apple"}
		slices.SortFunc(all, func(a, b string) int { return len(text(which, a+"/"+b)) - 1 })
		return fmt.Sprint(all)
	})
}

//go:wasmexport walk
func walk(which int32) int32 {
	return guard(func() string {
		files := fstest.MapFS{"a.txt": {}, "b/c.txt": {}, "d.txt": {}}
		seen := 0
		err := fs.WalkDir(files, ".", func(path string, _ fs.DirEntry, _ error) error {
			copy(room[:], path)
			if ask(which, unsafe.Pointer(&room), int32(len(path))) < 0 {
				return stopped{which}
			}
			seen++
			return nil
		})
		var it stopped
		return fmt.Sprint(seen, " ", errors.As(err, &it))
	})
}

// From goroutines of the library's own.
//go:wasmexport many
func many(which int32) int32 {
	return guard(func() string {
		done := make(chan string)
		for n := range 3 {
			go func() { done <- text(which, fmt.Sprint("g", n)) }()
		}
		return <-done + <-done + <-done
	})
}

var kept func(string) string

//go:wasmexport keep
func keep(which int32) int32 {
	kept = func(it string) string { return text(which, it) }
	return 0
}

//go:wasmexport usekept
func usekept() int32 { return guard(func() string { return kept("later") }) }

//go:wasmexport tight
func tight(which, times int32) int32 {
	for range times {
		if ask(which, unsafe.Pointer(&room), 3) < 0 {
			return -1
		}
	}
	return 0
}

func main() {}
