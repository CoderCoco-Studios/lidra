package main
import ("fmt";"slices";"maps";"github.com/samber/lo";"time")
// A Lidra value that Go only carries: its bytes, so equal values are equal.
type value string
func main(){
 people:=[]value{"{ann,3}","{bo,1}","{ann,3}"}
 fmt.Println(lo.Uniq(people), lo.Chunk(people,2), lo.GroupBy(people,func(v value) string{return string(v[1:3])}))
 fmt.Println(slices.Sorted(maps.Keys(map[string]value{"b":"1","a":"2"})), slices.MaxFunc(people,func(a,b value)int{return len(a)-len(b)}))
 big:=make([]value,100000); for i:=range big{big[i]=value(fmt.Sprint(i%5000))}
 t:=time.Now(); u:=lo.Uniq(big); fmt.Println(len(u),time.Since(t))
}
