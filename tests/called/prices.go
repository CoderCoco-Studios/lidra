// A program that uses the module as a person would.
package main

import (
	"errors"
	"fmt"
	"os"
	"reflect"
	"runtime/debug"
	"strings"
	"sync"
	"sync/atomic"

	"prices"
)

func same(got, wanted any) {
	if !reflect.DeepEqual(got, wanted) {
		panic(fmt.Sprintf("got %#v, not %#v", got, wanted))
	}
}

func has(got, wanted string) {
	if !strings.Contains(got, wanted) {
		panic(fmt.Sprintf("%q is not in %q", wanted, got))
	}
}

func sure[T any](it T, err error) T {
	same(err, nil)
	return it
}

// panics gives what a call panics with.
func panics(call func()) (why any) {
	defer func() { why = recover() }()
	call()
	panic("it did not panic")
}

func memory() int {
	debug.FreeOSMemory()
	said, _ := os.ReadFile("/proc/self/statm")
	var all, held int
	fmt.Sscan(string(said), &all, &held)
	return held * os.Getpagesize()
}

type mine struct{ code int }

var errMine = errors.New("the shop is closed")

func main() {
	tea, milk := prices.Line{Name: "Tea 🍵", Price: "2.50", Count: 3}, prices.Line{Name: "Milk", Price: "1000.5", Count: 1}
	both := []prices.Line{tea, milk}
	one := func(line prices.Line) prices.Order { return prices.Order{Lines: []prices.Line{line}} }

	same(sure(prices.Total(prices.Order{Lines: []prices.Line{tea}, Code: prices.Some("TEN")})), "6.75")
	same(sure(prices.Total(one(tea))), "7.5")
	same(sure(prices.Total(prices.Order{})), "0")
	_, err := prices.Total(prices.Order{Code: prices.Some("🍵")})
	var unknown *prices.NoSuchCode
	same(errors.As(err, &unknown), true)
	same([]string{unknown.Code, err.Error()}, []string{"🍵", "No offer has the code 🍵."})
	same([]int{prices.Twice(21, nil), prices.Twice(21, prices.Some(3))}, []int{42, 63})
	tooBig := func() { prices.Twice(1<<62, prices.Some(5000)) }
	same(panics(tooBig), "prices.lid:42:50: n * times is too big for an Int\n  module Prices: Work out what an order costs.")
	has(panics(func() { prices.WaitForever() }).(string), "every task is waiting")
	same(panics(func() { prices.Total(one(prices.Line{Price: "2,50"})) }), "what it was given is not a Decimal such as 2.50, of at most 34 digits")
	has(panics(func() { prices.Total(one(prices.Line{Name: "\xff", Price: "1"})) }).(string), "what it was given is not")

	// Functions that the library is given.
	var seen []string
	kept := prices.KeepThose(both, func(line prices.Line) bool {
		seen = append(seen, line.Name)
		return len(sure(prices.Total(one(line)))) < 5
	})
	same(kept, []prices.Line{{Name: "Tea 🍵", Price: "2.5", Count: 3}})
	same(seen, []string{"Tea 🍵", "Milk"})
	same(panics(func() { prices.KeepThose(both, func(prices.Line) bool { panic(mine{7}) }) }), mine{7})
	has(panics(func() { prices.KeepThose(both, func(prices.Line) bool { tooBig(); return true }) }).(string), "too big")
	same(prices.CheckAll(both, func(prices.Line) error { return nil }), nil)
	err = prices.CheckAll(both, func(line prices.Line) error {
		if line.Name == "Milk" {
			return fmt.Errorf("looked: %w", &prices.Spoiled{Line: line, Days: 3})
		}
		return nil
	})
	var spoiled *prices.Spoiled
	same(errors.As(err, &spoiled), true)
	same([]any{spoiled.Line.Name, spoiled.Days, err.Error()}, []any{"Milk", 3, "It is 3 days too old."})
	same((&prices.Spoiled{Days: 4}).Error(), "It is 4 days too old.")
	same(prices.CheckAll(both, func(prices.Line) error { return errMine }) == errMine, true)
	asked := 0
	all := sure(prices.Beside([]prices.Line{tea, tea, tea, tea, tea, tea, tea, tea, tea, tea}, func(line prices.Line) (string, error) {
		asked++
		return line.Price, nil
	}))
	same([]any{len(all), all[9], asked}, []any{10, "7.5", 10})
	_, err = prices.Beside(both, func(prices.Line) (string, error) { return "", errMine })
	same(err == errMine, true)

	same(prices.Oldest(nil, nil) == nil, true)
	same(prices.Oldest(nil, &milk), &milk)
	same([]any{prices.MostLines, prices.Samples[0].Name}, []any{100, "Tea"})

	// Many at once, each as deep as calls can go.
	var sum atomic.Int64
	var threads sync.WaitGroup
	for range [8]int{} {
		threads.Add(1)
		go func() {
			defer threads.Done()
			for range [200]int{} {
				sum.Add(int64(prices.Deep(9999)))
			}
		}()
	}
	threads.Wait()
	same(sum.Load(), int64(8*200*9999))
	has(panics(func() { prices.Deep(10001) }).(string), "deep calls itself more than 10,000 calls deep")

	// Calls that were cut short leave nothing behind.
	cut := func(times int) {
		for at := 0; at < times; at++ {
			panics(func() { prices.KeepThose(both, func(prices.Line) bool { panic(mine{7}) }) })
			panics(tooBig)
		}
	}
	cut(1000)
	before := memory()
	cut(40000)
	if more := memory() - before; more > 2<<20 {
		panic(fmt.Sprintf("%d bytes stayed behind", more))
	}
	fmt.Println("all is well")
}
