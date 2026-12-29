import ast,sys,os,importlib,inspect,time,collections
sys.path.insert(0,'libs')
KN={'str','int','float','bool','bytes','None','list','dict','tuple','set','frozenset','List','Dict','Tuple','Set','Optional','Sequence','Iterable','Iterator','Mapping','Generator','date','datetime','timedelta','Decimal','Path','StrPath','Literal','bytearray','Final','ClassVar','Collection','MutableMapping','AnyStr','ReadableBuffer','Incomplete'}
def trees(name):
    base=os.path.join('libs',name.replace('.','/')); stub=os.path.join('libs',name.split('.')[0]+'-stubs',*name.split('.')[1:])
    for b in (stub,base):
        for f in (b+'/__init__.pyi',b+'.pyi',b+'/__init__.py',b+'.py'):
            if os.path.exists(f): return f
def kinds(a,classes):
    if a is None: return 'none'
    if isinstance(a,ast.Constant):
        if a.value is None: return ''
        if isinstance(a.value,str):
            try:return kinds(ast.parse(a.value,mode='eval').body,classes)
            except SyntaxError:return 'other'
        return ''
    if isinstance(a,ast.BinOp):
        parts=[]
        def fl(x):
            if isinstance(x,ast.BinOp): fl(x.left);fl(x.right)
            else: parts.append(x)
        fl(a); parts=[p for p in parts if not(isinstance(p,ast.Constant) and p.value is None)]
        if len(parts)>1:return 'several kinds'
        return kinds(parts[0],classes)
    if isinstance(a,ast.Subscript):
        h=ast.unparse(a.value).split('.')[-1]
        el=a.slice.elts if isinstance(a.slice,ast.Tuple) else [a.slice]
        if h=='Union':
            el=[e for e in el if not(isinstance(e,ast.Constant) and e.value is None)]
            if len(el)>1:return 'several kinds'
        if h=='Callable':return 'function'
        if h=='Literal':return ''
        if h in('list','dict','tuple','set','List','Dict','Tuple','Set','Optional','Sequence','Iterable','Iterator','Mapping','Generator','Union','frozenset','Collection','type'):
            for e in el:
                k=kinds(e,classes)
                if k:return k
            return ''
        return 'generic'
    n=ast.unparse(a).split('.')[-1]
    if n in('Any','object','Incomplete'):return 'any'
    if n=='Callable':return 'function'
    if n.startswith('_') or n.endswith('Like') or n in('_T','AnyStr'):return 'several kinds'
    return ''
def run(name):
    t=time.time();f=trees(name);tr=ast.parse(open(f).read())
    try: m=importlib.import_module(name)
    except Exception as e: print(name,e);return 0,0
    pub=getattr(m,'__all__',None) or [n for n in dir(m) if not n.startswith('_')]
    all_=ok=0;why=collections.Counter();cache={}
    def defs(tree,q):
        out=[];
        for n in ast.walk(tree):
            if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef,ast.ClassDef)) and n.name==q: out.append(n)
        return out
    def one(ds):
        nonlocal all_,ok
        all_+=1
        best=None
        for d in ds:
            ps=set();args=d.args.posonlyargs+d.args.args+d.args.kwonlyargs
            if args and args[0].arg in('self','cls'):args=args[1:]
            nreq=len(args)
            for a in args:
                k=kinds(a.annotation,())
                if k: ps.add(k)
            k=kinds(d.returns,())
            if k and d.name!='__init__':ps.add('result '+k)
            if best is None or len(ps)<len(best):best=ps
        if not best:ok+=1
        else:why.update(best)
    for q in pub:
        o=getattr(m,q,None)
        if inspect.ismodule(o) or not callable(o):continue
        mod=getattr(o,'__module__',name) or name
        g=trees(mod) if mod.split('.')[0]==name.split('.')[0] else None
        if not g: continue
        if g not in cache:cache[g]=ast.parse(open(g).read())
        ds=defs(cache[g],getattr(o,'__name__',q)) or defs(tr,q)
        fs=[d for d in ds if not isinstance(d,ast.ClassDef)]
        if fs and not inspect.isclass(o):one(fs);continue
        for d in ds:
            if isinstance(d,ast.ClassDef):
                by=collections.defaultdict(list)
                for x in d.body:
                    if isinstance(x,(ast.FunctionDef,ast.AsyncFunctionDef)) and (not x.name.startswith('_') or x.name=='__init__'):by[x.name].append(x)
                for v in by.values():one(v)
                break
        if not ds: all_+=1;why['not found']+=1
    print(f'{name:18}{ok:4} of {all_:4} {dict(why)}  {time.time()-t:.2f}s {f}')
    return ok,all_
a=b=0
for n in sys.argv[1:]:
    x,y=run(n);a+=x;b+=y
print(a,'of',b)
