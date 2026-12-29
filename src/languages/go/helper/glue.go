// The part of a bridge that lets a package run functions of the program. Each is a
// number, and running one sends a message to the program and waits for its answer.
package main

import (
	"errors"
	"reflect"
	"runtime"
	"strings"
	"sync"
)

// lent is a function of the program, as long as something in Go has it.
type lent struct{ which int64 }

// ended are those that nothing has any more. The next answer tells the program.
var ended struct {
	sync.Mutex
	all []int64
}

// stopped is what a function of the program failed with, by the program's number for it.
type stopped struct {
	number int64
	said   string
}

func (s *stopped) Error() string { return s.said }

func (s *stopped) answer() []byte {
	c := &call{}
	c.put(-s.number)
	for _, part := range []string{"", "", s.said} {
		c.putBytes([]byte(strings.ToValidUTF8(part, "\uFFFD")))
	}
	return c.out
}

// stoppedBy finds a failure of the program in what ended a call.
func stoppedBy(why any) *stopped {
	switch why := why.(type) {
	case *stopped:
		return why
	case failed:
		var stops *stopped
		if errors.As(why.err, &stops) {
			return stops
		}
	}
	return nil
}

// withEnded adds the functions that Go has let go of to an answer.
func withEnded(out []byte) []byte {
	ended.Lock()
	defer ended.Unlock()
	c := &call{out: out}
	for _, which := range ended.all {
		c.put(which)
	}
	c.put(int64(len(ended.all)))
	ended.all = nil
	return c.out
}

// lend makes a function of Go's that runs one of the program's.
func lend(c *call, t reflect.Type) reflect.Value {
	it := &lent{c.number()}
	runtime.AddCleanup(it, func(which int64) {
		ended.Lock()
		defer ended.Unlock()
		ended.all = append(ended.all, which)
	}, it.which)
	count := t.NumOut()
	fails := count > 0 && t.Out(count-1) == errorType
	if fails {
		count--
	}
	return reflect.MakeFunc(t, func(given []reflect.Value) []reflect.Value {
		defer runtime.KeepAlive(it)
		results := make([]reflect.Value, t.NumOut())
		for i := range results {
			results[i] = reflect.Zero(t.Out(i))
		}
		ask := &call{}
		ask.put(it.which)
		if fails {
			ask.put(1)
		} else {
			ask.put(0)
		}
		for i, one := range given {
			// With an error beside it, nothing was promised.
			for _, other := range given {
				if !isAny(t.In(i)) && t.In(i) != errorType && isNil(one) && t.In(i).Kind() != reflect.Func && other.Type() == errorType && !other.IsNil() {
					why := other.Interface().(error)
					if fails {
						results[count] = reflect.ValueOf(&why).Elem()
						return results
					}
					panic(failed{why})
				}
			}
			ask.give(one)
		}
		back := &call{in: send(ask.out)}
		if how := back.number(); how != 0 {
			why := &stopped{number: back.number()}
			why.said = string(back.bytes())
			if fails && how == 1 {
				results[count] = reflect.ValueOf(why).Convert(errorType)
				return results
			}
			panic(why)
		}
		for i := range count {
			results[i] = back.take(t.Out(i))
		}
		return results
	})
}
