package main
import ("fmt";"go/types";"os";"golang.org/x/tools/go/packages")
func main(){
 ps,_:=packages.Load(&packages.Config{Mode:packages.NeedTypes|packages.NeedImports|packages.NeedDeps|packages.NeedName},os.Args[1:]...)
 for _,p:=range ps{ fs,gen,gt,ms:=0,0,0,0; why:=map[string]int{}
  s:=p.Types.Scope(); for _,n:=range s.Names(){o:=s.Lookup(n); if !o.Exported(){continue}
   switch o:=o.(type){case *types.Func: fs++; tp:=o.Type().(*types.Signature).TypeParams(); if tp.Len()>0{gen++; for i:=0;i<tp.Len();i++{why[types.TypeString(tp.At(i).Constraint(),func(*types.Package)string{return ""})]++}}
   case *types.TypeName: if nm,ok:=o.Type().(*types.Named);ok&&nm.TypeParams().Len()>0{gt++;ms+=nm.NumMethods()}}}
  fmt.Println(p.PkgPath,"funcs",fs,"generic",gen,"generic types",gt,"methods",ms,why)}
}
