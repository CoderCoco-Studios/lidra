package main
import "C"
import "sync"
var total int
//export Add
func Add(n C.int) { var w sync.WaitGroup; for k:=0;k<2;k++ { w.Add(1); go func(){ for i:=0;i<int(n);i++ { total++ }; w.Done() }() }; w.Wait() }
//export Bump
func Bump(n C.int) { for i:=0;i<int(n);i++ { total++ } }
func main(){}
