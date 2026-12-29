import json,subprocess,sys,collections
"""Which questions a C header leaves open, function by function."""
def look(h,pre,skip=()):
    src=f'#include <stdio.h>\n#include <{h}>\n' if not h.startswith('/') else f'#include "{h}"\n'
    a=json.loads(subprocess.run(['clang','-x','c','-Xclang','-ast-dump=json','-fsyntax-only','-'],input=src,capture_output=True,text=True).stdout)
    fs={}
    for n in a['inner']:
        if n['kind']=='FunctionDecl' and n['name'].startswith(pre) and n['name'] not in skip: fs[n['name']]=n
    c=collections.Counter();ex=collections.defaultdict(list)
    num={'int','unsigned int','long','unsigned long','short','char','double','float','unsigned char','size_t','long long','unsigned long long','_Bool'}
    for n in fs.values():
        q=lambda t:(t.get('desugaredQualType') or t['qualType']).replace('const ','').strip()
        ps=[p['type'] for p in n.get('inner',[]) if p['kind']=='ParmVarDecl']
        ret=n['type']['qualType'].split('(')[0].strip()
        asks=set();no=False
        if n.get('variadic'): asks.add('any number of inputs')
        for p in ps:
            t=q(p);raw=p['qualType']
            if t in num or t in('void',): continue
            if '(*)' in t: asks.add('a function is given');continue
            if t.endswith('**') or t.endswith('* *'): asks.add('is it filled in, or read?');continue
            if raw.startswith('const char *'): continue
            if t in('char *','unsigned char *','void *') : asks.add('how long is it?');continue
            if t.rstrip('* ') in num: asks.add('is it filled in, or read?');continue
            if t.endswith('*'): continue
        r=ret
        if r in('char *','unsigned char *','const char *','const unsigned char *','void *','const void *'): asks.add('who frees the result?')
        if r=='int': asks.add('which results are errors?')
        k='sure' if not asks else 'one question' if len(asks)==1 else 'more questions'
        c[k]+=1
        for w in asks: ex[w].append(n['name'])
    if h=='stdio.h': return set(fs)
    print(h,len(fs),dict(c)); 
    for w,l in sorted(ex.items(),key=lambda x:-len(x[1])): print('   ',w,len(l),l[:3])
s=look('stdio.h','')
look('sqlite3.h','sqlite3_',s);look('zlib.h','',s);look('png.h','png_',s);look('math.h','',s)
