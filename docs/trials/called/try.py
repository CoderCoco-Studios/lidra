import ctypes as c, struct, time
L=c.CDLL("./libprices.so"); ASK=c.CFUNCTYPE(c.c_int,c.c_void_p,c.c_void_p,c.c_int64)
L.prices_call.argtypes=[c.c_int,c.c_char_p,c.c_int64,c.POINTER(c.c_void_p),c.POINTER(c.c_int64),ASK,c.c_void_p]; L.prices_free.argtypes=[c.c_void_p]
class LidraBug(Exception): pass
class NoSuchCode(Exception): pass
i=lambda n:struct.pack("<q",n)
def s(t): b=t.encode(); return i(len(b))+b
def lines(l): return i(len(l))+b"".join(s(a)+s(b)+i(n) for a,b,n in l)
def call(what,data,ask=None):
    held=[]
    def f(_,at,n):
        try: return int(ask(c.string_at(at,n)))
        except BaseException as e: held.append(e); return -1
    o=c.c_void_p(); z=c.c_int64()
    st=L.prices_call(what,data,len(data),c.byref(o),c.byref(z),ASK(f) if ask else ASK(),None)
    if st==3: raise held[0]
    r=c.string_at(o,z.value); L.prices_free(o)
    if st==2: raise LidraBug(r.decode())
    if st==1: raise NoSuchCode(r[8:8+struct.unpack("<q",r[:8])[0]].decode())
    return r
tea=[("Tea 👍🏽","2.50",3)]*3
def total(code): return call(0,i(1)+lines(tea)+i(1)+s(code)).decode()
print(total("TEN"))
for f in (lambda:total("👍🏽"),lambda:call(1,i(1<<62)),lambda:call(3,lines(tea),lambda b:1/0),lambda:call(3|16,lines(tea),lambda b:1/0)):
    try: f(); print("NO ERROR")
    except Exception as e: print(repr(e))
t=time.time(); [total("TEN") for _ in range(20000)]; print("python total us",(time.time()-t)/20000*1e6)
print(len(call(3|16,lines(tea),lambda b:True)))
print("--- inside")
def inner(b):
    try: call(1,i(1<<62))
    except LidraBug: pass
    assert total("TEN")=="20.25"
    raise KeyError("after inner calls")
for w in (3,19):
    try: call(w,lines(tea),inner)
    except KeyError as e: print(repr(e))
n=[0]
def nest(b):
    n[0]+=1
    if n[0]<6: call(19,lines(tea),nest)
    return True
print(len(call(19,lines(tea),nest)))
