exec(open('try.py').read().split('tea=')[0]); import resource
tea=[("Tea","2.50",3)]*3
def m(): return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
for name,f in (("works",lambda:call(0,i(1)+lines(tea)+i(1)+s("TEN"))),("error",lambda:call(0,i(1)+lines(tea)+i(1)+s("X"))),("thrown",lambda:call(3,lines(tea),lambda b:1/0))):
    a=m()
    for _ in range(100000):
        try: f()
        except Exception: pass
    print(name,"grew KB",m()-a)
