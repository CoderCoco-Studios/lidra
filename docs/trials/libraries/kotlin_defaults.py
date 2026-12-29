import zipfile,sys,struct,re
# count f$default methods in public classes (method_info names)
def methods(b):
    p=8;n=struct.unpack('>H',b[p:p+2])[0];p+=2;cp=[None]*n;i=1
    while i<n:
        t=b[p]
        if t==1:
            l=struct.unpack('>H',b[p+1:p+3])[0];cp[i]=b[p+3:p+3+l].decode('utf8','replace');p+=3+l
        elif t in(7,8,16,19,20):p+=3
        elif t==15:p+=4
        elif t in(5,6):p+=9;i+=1
        else:p+=5
        i+=1
    acc=struct.unpack('>H',b[p:p+2])[0];p+=6
    k=struct.unpack('>H',b[p:p+2])[0];p+=2+2*k
    out=[]
    for r in range(2):
        c=struct.unpack('>H',b[p:p+2])[0];p+=2
        for _ in range(c):
            a,nm,ds,at=struct.unpack('>HHHH',b[p:p+8]);p+=8
            for _ in range(at):
                l=struct.unpack('>I',b[p+2:p+6])[0];p+=6+l
            if r:out.append((a,cp[nm],cp[ds]))
    return acc,out
for f in sys.argv[1:]:
    pub=dfl=ctor=susp=0
    for n in zipfile.ZipFile(f).namelist():
        if not n.endswith('.class') or n.startswith('META-INF'):continue
        acc,ms=methods(zipfile.ZipFile(f).read(n)) if 0 else methods(Z.read(n)) if (Z:=zipfile.ZipFile(f)) else 0
        if not acc&1:continue
        for a,m,d in ms:
            if a&1 and not a&0x1000:pub+=1;susp+='Lkotlin/coroutines/Continuation;)' in d
            if a&0x1000 and m.endswith('$default'):dfl+=1
            if a&0x1000 and m=='<init>' and 'DefaultConstructorMarker' in d and re.search(r'I+Lkotlin/jvm/internal/DefaultConstructorMarker;\)',d):ctor+=1
    print(f,'public',pub,'with defaults',dfl,'constructors',ctor,'suspend',susp)
