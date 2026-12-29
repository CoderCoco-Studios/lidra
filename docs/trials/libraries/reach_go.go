package main
import ("fmt";"go/importer";"go/token";"go/types";"os";"sort")
func main(){
 im:=importer.ForCompiler(token.NewFileSet(),"source",nil)
 ta,to:=0,0
 for _,p:=range os.Args[1:]{
  pk,err:=im.Import(p); if err!=nil{fmt.Println(p,err);continue}
  why:=map[string]int{}; ex:=map[string][]string{}; all,ok:=0,0
  var ty func(t types.Type,out bool,d int)string
  ty=func(t types.Type,out bool,d int)string{
   if d>6{return ""}
   t=types.Unalias(t)
   if n,k:=t.(*types.Named);k{
    if n.Obj().Name()=="error"{return ""}
    if n.TypeArgs().Len()>0||n.TypeParams().Len()>0{return "generic"}
    if n.Obj().Pkg()!=nil{ s:=n.Obj().Pkg().Path()+"."+n.Obj().Name()
     switch s{case "io.Reader","io.Writer","io.ReadCloser","io.WriteCloser","io.ReadSeeker":return "stream";case "context.Context":return ""}}
    if _,k:=n.Underlying().(*types.Interface);k{ if out{return ""};return "" }
    if _,k:=n.Underlying().(*types.Signature);k{return "function"}
    return ""
   }
   switch u:=t.(type){
   case *types.Basic: if u.Kind()==types.UnsafePointer||u.Info()&types.IsComplex!=0{return "other"};return ""
   case *types.Pointer: return ty(u.Elem(),out,d+1)
   case *types.Slice: return ty(u.Elem(),out,d+1)
   case *types.Array: return ty(u.Elem(),out,d+1)
   case *types.Map: if r:=ty(u.Key(),out,d+1);r!=""{return r};return ty(u.Elem(),out,d+1)
   case *types.Interface: return "any"
   case *types.Signature: return "function"
   case *types.Chan: return "channel"
   case *types.TypeParam: return "generic"
   case *types.Struct: return ""
   }
   return fmt.Sprintf("%T",t)}
  one:=func(name string,s *types.Signature){all++; bad:=map[string]bool{}
   if s.TypeParams().Len()>0{bad["generic"]=true}
   for i:=0;i<s.Params().Len();i++{if r:=ty(s.Params().At(i).Type(),false,0);r!=""{bad[r]=true}}
   for i:=0;i<s.Results().Len();i++{if r:=ty(s.Results().At(i).Type(),true,0);r!=""{bad[r]=true}}
   if len(bad)==0{ok++}else{for b:=range bad{why[b]++;ex[b]=append(ex[b],name)}}}
  for _,n:=range pk.Scope().Names(){ o:=pk.Scope().Lookup(n); if !o.Exported(){continue}
   switch o:=o.(type){case *types.Func: one(n,o.Type().(*types.Signature))
   case *types.TypeName: ms:=types.NewMethodSet(types.NewPointer(o.Type())); if _,k:=o.Type().Underlying().(*types.Interface);k{ms=types.NewMethodSet(o.Type())}
    for i:=0;i<ms.Len();i++{f:=ms.At(i).Obj(); if f.Exported(){one(n+"."+f.Name(),ms.At(i).Type().(*types.Signature))}}}}
  fmt.Printf("%-36s %d of %d %v\n",p,ok,all,why); ta+=all;to+=ok
  if os.Getenv("V")!=""{var k []string;for b:=range ex{k=append(k,b)};sort.Strings(k);for _,b:=range k{e:=ex[b];if len(e)>7{e=e[:7]};fmt.Println("   ",b,e)}}
 }
 fmt.Println(to,"of",ta)}
