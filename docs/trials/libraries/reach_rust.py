import json,sys,collections
INT={'i8','i16','i32','i64','i128','u8','u16','u32','u64','u128','isize','usize'}
def run(f):
    d=json.load(open(f)); ix=d['index']; paths=d['paths']; root=d['root']
    res=collections.Counter(); why=collections.Counter(); why1=collections.Counter(); ex={}
    pub={}
    seen=set()
    funcs=[]
    def walk(i):
        i=str(i)
        if i in seen or i not in ix: return
        seen.add(i); it=ix[i]; k,v=next(iter(it['inner'].items()))
        if k=='module':
            for c in v['items']: walk(c)
        elif k=='use':
            if v.get('id') is not None and (it['visibility']=='public'): 
                t=ix.get(str(v['id']))
                if t and v.get('is_glob') and 'enum' in t['inner']: return
                walk(v['id'])
        elif it['visibility']!='public': return
        elif k=='function': funcs.append((it['name'],v,None))
        elif k in('struct','enum','union'):
            pub[i]=(it,v,k)
            for im in v['impls']:
                m=ix.get(str(im))
                if not m: continue
                m=m['inner']['impl']
                if m['trait'] is not None: 
                    continue
                for c in m['items']:
                    c=ix.get(str(c))
                    if c and c['visibility']=='public' and 'function' in c['inner']:
                        funcs.append((it['name']+'::'+c['name'],c['inner']['function'],(m,it)))
    walk(root)
    def lif(args):
        if not args: return False
        a=args.get('angle_bracketed')
        return bool(a) and any('lifetime' in x and x['lifetime']!="'static" for x in a['args'])
    def tys(args):
        a=(args or {}).get('angle_bracketed') or {'args':[]}
        return [x['type'] for x in a['args'] if 'type' in x]
    def ty(t,out,gens,self_):
        "-> list of problems"
        if t is None: return []
        if isinstance(t,str): return ['other '+t]
        k,v=next(iter(t.items()))
        if k=='primitive':
            if v in INT|{'f32','f64','bool','char','str'}: return []
            return ['other '+v]
        if k=='tuple': return [p for x in v for p in ty(x,out,gens,self_)]
        if k=='slice' or k=='array':
            return ty(v if k=='slice' else v['type'],out,gens,self_)
        if k=='borrowed_ref':
            if v['is_mutable']:
                b=v['type']
                if 'resolved_path' in b or b.get('generic')=='Self': return ty(b,False,gens,self_)
                return ['lent']
            r=ty(v['type'],out,gens,self_)
            if out and 'resolved_path' in v['type'] and not r:
                n=v['type']['resolved_path']; 
                if str(n['id']) in pub: return ['borrowed']
            return r
        if k=='generic':
            if v=='Self': return ['borrowed'] if out and self_ and self_[2] else []
            return gens.get(v,['generic'])
        if k=='impl_trait':
            return bounds(v,out,gens,self_)
        if k=='qualified_path':return ['generic']
        if k=='resolved_path':
            n=v['path'].split('::')[-1]; a=tys(v['args'])
            if n in('String','Duration','PathBuf','Path','SystemTime','Ordering'): return []
            if n in('Vec','Option','Box','Cow','HashMap','BTreeMap','HashSet','BTreeSet','Result','Arc','Rc'):
                return [p for x in a for p in ty(x,out,gens,self_)]
            if n=='Result': return []
            i=str(v['id'])
            if lif(v['args']): return ['borrowed']
            if i in pub or (i in ix and ix[i]['crate_id']==0):
                if i in ix:
                    kk,vv=next(iter(ix[i]['inner'].items()))
                    if kk=='type_alias': return ty(vv['type'],out,gens,self_)
                    if kk in('struct','enum') and any('lifetime' in p['kind'] for p in vv['generics']['params']) : return ['borrowed']
                    if kk in('struct','enum') and any('type' in p['kind'] for p in vv['generics']['params']) : return ['generic']
                return []
            if out: return []   # held: another crate's type
            return []
        if k=='function_pointer': return ['function']
        if k=='dyn_trait': return ['trait']
        if k=='raw_pointer': return ['pointer']
        return ['other '+k]
    def bounds(bs,out,gens,self_):
        ns=[]
        for b in bs:
            t=b.get('trait_bound')
            if not t: continue
            n=t['trait']['path'].split('::')[-1]; ns.append((n,t['trait']))
        for n,t in ns:
            if n in('AsRef','Into','ToString','Borrow'):
                a=tys(t['args']); return ty(a[0],out,gens,self_) if a else []
            if n in('Iterator','IntoIterator'):
                a=(t['args'] or {}).get('angle_bracketed',{}) ; 
                p=[]
                for c in a.get('constraints',[]):
                    e=c['binding'].get('equality') if 'binding' in c else None
                    if e and 'type' in e: p+=ty(e['type'],out,gens,self_)
                return p
            if n in('Fn','FnMut','FnOnce'): return ['function']
            if n in('Display','Debug'): return []
            if n in('Read','BufRead','Write','Seek'): return ['stream']
        return ['generic']
    for name,fn,im in funcs:
        gens={}
        gl=[fn['generics']]
        se=None
        if im:
            gl.append(im[0]['generics'])
            se=(im[1],im[0],lif(next(iter(im[0]['for'].values())).get('args')) if 'resolved_path' in im[0]['for'] else False)
        for g in gl:
            for p in g['params']:
                kd=p['kind']
                if 'type' in kd:
                    b=list(kd['type']['bounds'])
                    for w in g['where_predicates']:
                        bp=w.get('bound_predicate')
                        if bp and bp['type'].get('generic')==p['name']: b+=bp['bounds']
                    gens[p['name']]=bounds(b,False,gens,se)
        ps=[]
        if se and se[2] : ps+=['borrowed']
        sig=fn['sig']
        if fn['header']['is_async']: ps.append('async')
        if fn['header']['is_unsafe']: ps.append('unsafe')
        for n,t in sig['inputs']:
            ps+=ty(t,False,gens,se)
        ps+=ty(sig['output'],True,gens,se)
        s=set(ps)-{'borrowed','stream'}
        res['all']+=1
        if not s: res['ok']+=1
        else:
            why.update(s); 
            for q in s: ex.setdefault(q,[]).append(name)
    print(f"{f.split('/')[-1]:24}{res['ok']:4} of {res['all']:4}  {dict(why)}")
    if '-v' in sys.argv:
        for q in ex: print('   ',q,ex[q][:8])
    print('   format',d['format_version']) if 'slug' in f else None
    return res,why
T=collections.Counter();W=collections.Counter()
for f in [a for a in sys.argv[1:] if a!='-v']:
    a,b=run(f);T+=a;W+=b
print(T,W)
