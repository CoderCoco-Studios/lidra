// Hands access to a library, from Go.
package main

import (
	"errors"
	"fmt"
	"net"
	"net/http"
	"os"
	"reflect"
	"strings"
	"sync"
	"sync/atomic"
	"time"

	"orders"
)

func same(got, wanted any) {
	if !reflect.DeepEqual(got, wanted) {
		panic(fmt.Sprintf("got %#v, not %#v", got, wanted))
	}
}

func sure[T any](it T, err error) T {
	same(err, nil)
	return it
}

func main() {
	same(os.MkdirAll("shop", 0o755), nil)
	files := orders.AllFiles().Inside("shop")
	same(orders.Save("one.txt", []string{"Tea", "Milk"}, files), nil)
	same(string(sure(os.ReadFile("shop/one.txt"))), "Tea\nMilk")
	same(sure(orders.Load("shop/one.txt", orders.AllFiles())), []string{"Tea", "Milk"})
	same(sure(orders.Load("one.txt", orders.AllFiles().Inside(".").Inside("shop"))), []string{"Tea", "Milk"})
	_, err := orders.Load("two.txt", files)
	var missing *orders.Missing
	same(errors.As(err, &missing), true)
	same([]string{missing.Name, err.Error()}, []string{"two.txt", "There is no order two.txt."})
	_, err = orders.Load("../main.go", files)
	var refused *orders.FileError
	same(errors.As(err, &refused), true)
	same([]string{refused.Name, err.Error()}, []string{"../main.go", "../main.go could not be used: it is outside the folder shop."})

	// Access that nobody made gives none, nor does a part of it.
	for _, none := range []orders.Files{{}, orders.Files{}.Inside("shop")} {
		func() {
			defer func() {
				same(recover(), "it was given a Files that gives no access: start from AllFiles")
			}()
			orders.Load("one.txt", none)
			panic("it could read")
		}()
	}

	// Calls wait at the same time.
	var asked atomic.Int64
	var threads sync.WaitGroup
	start := time.Now()
	for at := 0; at < 20; at++ {
		threads.Add(1)
		go func() {
			defer threads.Done()
			same(orders.WaitFor("0.05", orders.AllClock(), func(done int) bool {
				asked.Add(1)
				return done < 4
			}), 4)
		}()
	}
	threads.Wait()
	same(asked.Load(), int64(100))
	if took := time.Since(start); took > 2*time.Second {
		panic(took)
	}

	// This program answers what the library asks for.
	listener := sure(net.Listen("tcp", "127.0.0.1:0"))
	go http.Serve(listener, http.HandlerFunc(func(to http.ResponseWriter, _ *http.Request) { fmt.Fprint(to, "hello") }))
	address := fmt.Sprintf("http://%s/", listener.Addr())
	same(sure(orders.Fetch(address, orders.AllNetwork().Only(address))), "hello")
	_, err = orders.Fetch(address, orders.AllNetwork().Only("http://127.0.0.2/"))
	same(err != nil, true)

	same(sure(orders.CountWords("a b c", orders.AllPrograms().Only("wc"))), "3")
	_, err = orders.CountWords("a", orders.AllPrograms().Only("ls"))
	same(err != nil, true)
	os.Setenv("SHOP", "corner")
	same(strings.HasPrefix(orders.Setting("SHOP", orders.AllSettings()), "corner "), true)
	same(orders.Dice(orders.AllRandom()), true)
	same(orders.Greet(orders.AllTerminal()), "Ann")
	fmt.Println("all is well")
}
