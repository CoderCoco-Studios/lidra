import subprocess,os,json,time
def run(wait,pre):
    r1,w1=os.pipe();r2,w2=os.pipe();t0=time.time();p=subprocess.Popen(['node','helper.mjs'],pass_fds=(r1,w2),preexec_fn=lambda:(os.dup2(r1,3),os.dup2(w2,4)) if 0 else None) if 0 else subprocess.Popen(['bash','-c',f'exec node helper2.mjs 3<&{r1} 4>&{w2}'],pass_fds=(r1,w2))
    spawn=(time.time()-t0)*1000;inp=os.fdopen(r2)
    if pre: os.write(w1,b'{"id":0,"lib":"slugify","args":["x"]}\n')
    time.sleep(wait);t=time.time();os.write(w1,b'{"id":1,"lib":"slugify","args":["Hi There"]}\n')
    while json.loads(inp.readline())['id']!=1: pass
    d=(time.time()-t)*1000;p.kill();p.wait();return round(d,2)
for w,pre in((0,0),(.1,0),(.1,1)): print('waited',w,'library loaded early' if pre else '','first call ms',sorted(run(w,pre) for _ in range(5))[2])
