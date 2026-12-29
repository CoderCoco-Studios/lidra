import json,subprocess,sys,re
for h in ['sqlite3.h','expat.h','uv.h','archive.h','curl/curl.h','stdlib.h']:
    p=subprocess.run(['clang','-Xclang','-ast-dump=json','-fsyntax-only','-x','c','-'],input=f'#include <{h}>\n',capture_output=True,text=True)
    t=json.loads(p.stdout); types={}; fs=0; cbs=[]
    for n in t['inner']:
        if n['kind']=='TypedefDecl': types[n['name']]=n['type'].get('desugaredQualType',n['type']['qualType'])
    for n in t['inner']:
        if n['kind']!='FunctionDecl' : continue
        ps=[i for i in n.get('inner',[]) if i['kind']=='ParmVarDecl']; fs+=1
        fp=[]
        for i in ps:
            q=i['type'].get('desugaredQualType',i['type']['qualType'])
            for _ in range(4): q=types.get(q,q)
            if '(*)(' in q: fp.append(q)
        if fp: cbs.append((n['name'],fp,any(i['type']['qualType'].replace(' ','')=='void*' for i in ps)))
    noctx=[c[0] for c in cbs if not c[2]]
    print(h,'functions',fs,'take a function',len(cbs),'of these without void* beside it',len(noctx))
    if h in('sqlite3.h',): [print('  ',c[0],c[1]) for c in cbs]
