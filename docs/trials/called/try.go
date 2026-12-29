package main
/*
#cgo CFLAGS: -I${SRCDIR}/..
#cgo LDFLAGS: ${SRCDIR}/../libpricesa.a -lm
#include "prices.h"
extern int goAsk(void*,uint8_t*,int64_t);
static int go_call(int w,const uint8_t*i,int64_t n,uint8_t**o,int64_t*z,uintptr_t h){return prices_call(w,i,n,o,z,(void*)goAsk,(void*)h);}
*/
import "C"
import ("fmt";"runtime/cgo";"unsafe";"encoding/binary";"time";"sync")
type asker struct{f func([]byte)bool;held any}
//export goAsk
func goAsk(w unsafe.Pointer,a *C.uint8_t,n C.int64_t)(r C.int){q:=cgo.Handle(uintptr(w)).Value().(*asker);defer func(){if e:=recover();e!=nil{q.held=e;r= -1}}();if q.f(C.GoBytes(unsafe.Pointer(a),C.int(n))){return 1};return 0}
func call(w int,d []byte,f func([]byte)bool)([]byte,error){var o *C.uint8_t;var z C.int64_t;q:=&asker{f:f};var h cgo.Handle;if f!=nil{h=cgo.NewHandle(q);defer h.Delete()};st:=C.go_call(C.int(w),(*C.uint8_t)(&d[0]),C.int64_t(len(d)),&o,&z,C.uintptr_t(h));if st==3{panic(q.held)};r:=C.GoBytes(unsafe.Pointer(o),C.int(z));C.prices_free(unsafe.Pointer(o));if st==1{return nil,fmt.Errorf("NoSuchCode")};if st==2{panic(string(r))};return r,nil}
func i(n int64)[]byte{return binary.LittleEndian.AppendUint64(nil,uint64(n))}
func s(t string)[]byte{return append(i(int64(len(t))),t...)}
func tea()[]byte{o:=i(3);for k:=0;k<3;k++{o=append(append(append(o,s("Tea 👍🏽")...),s("2.50")...),i(3)...)};return o}
func total(c string)(string,error){r,e:=call(0,append(append(append(i(1),tea()...),i(1)...),s(c)...),nil);return string(r),e}
func main(){fmt.Println(total("TEN"));fmt.Println(total("x"))
for _,w:=range []struct{w int;d []byte}{{1,i(1<<62)},{3,tea()},{19,tea()},{18,i(10001)}}{func(){defer func(){fmt.Println("recovered",recover())}();call(w.w,w.d,func([]byte)bool{panic("mine")})}()}
t:=time.Now();for k:=0;k<100000;k++{total("TEN")};fmt.Println("go total us",time.Since(t).Seconds()*10)
var g sync.WaitGroup;for k:=0;k<50;k++{g.Add(1);go func(){defer g.Done();for j:=0;j<200;j++{if r,_:=call(18,i(int64(j)),nil);binary.LittleEndian.Uint64(r)!=uint64(j){panic("wrong")}}}()};g.Wait();fmt.Println("50 goroutines ok")}
