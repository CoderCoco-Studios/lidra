package main

import (
	"encoding/hex"
	"fmt"
	"os"
	"strings"
)

// main sends values through the package and back, for lidra export.
func main() {
	values, err := os.ReadFile(os.Args[1])
	if err != nil {
		panic(err)
	}
	count := 0
	for _, line := range strings.Split(strings.TrimSuffix(string(values), "\n"), "\n") {
		if line == "" {
			continue
		}
		var at int
		words, given, _ := strings.Cut(line, " ")
		fmt.Sscan(words, &at)
		bytes, err := hex.DecodeString(given)
		if err != nil {
			panic(err)
		}
		made, isKept := tried(at, bytes)
		// A value that breaks a rule of its type has no way through.
		if !isKept {
			continue
		}
		if hex.EncodeToString(made) != given {
			fmt.Printf("%s\n%x\n", line, made)
			os.Exit(1)
		}
		count++
	}
	fmt.Println(count)
}

// through sends one value.
func through[T any](what int, given []byte, put func(*out, T), take func(*in) T) ([]byte, bool) {
	var to, again out
	put(&to, take(&in{given}))
	from, err := run(what, &to)
	if err != nil {
		return nil, false
	}
	put(&again, take(from))
	return again.bytes, true
}
