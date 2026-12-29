import subprocess,os,json,time
r1,w1=os.pipe();r2,w2=os.pipe();subprocess.Popen(['bash','-c',f'exec node helper.mjs 3<&{r1} 4>&{w2}'],pass_fds=(r1,w2));inp=os.fdopen(r2,'r')
n=[0];done={}
def send(**m): n[0]+=1;m['id']=n[0];os.write(w1,(json.dumps(m)+'\n').encode());return n[0]
def wait(i,fns={}):
    while i not in done:
        a=json.loads(inp.readline())
        if 'back' in a:
            try: r={'answer':a['id'],'value':fns[a['back']](*a['args'])}
            except Exception as e: r={'answer':a['id'],'bad':str(e)}
            os.write(w1,(json.dumps(r)+'\n').encode())
        else: done[a['id']]=a
    return done.pop(i)
f={'fn':'f','count':1}
print(wait(send(lib='slugify',args=['Hi There'])))
t=time.time();ids=[send(lib='node:timers/promises',name='setTimeout',args=[200,i]) for i in range(20)];print([wait(i)['ok'] for i in ids][-3:],'20 waits of 200 ms took',round((time.time()-t)*1000),'ms')
a=send(lib='node:timers/promises',name='setTimeout',args=[30,'slow one']);b=send(lib='lodash',name='sortBy',args=[[3,1,2],f]);c=send(lib='slugify',args=['Mid Callback'])
print(wait(b,{'f':lambda x:-x}),wait(c),wait(a))
def boom(x): raise Exception('Lidra says no')
print(wait(send(lib='lodash',name='sortBy',args=[[3,1],f]),{'f':boom}))
t=time.time();N=3000
for i in range(N): wait(send(lib='slugify',args=['Hello']))
print('call',round((time.time()-t)/N*1e6),'us')
t=time.time();wait(send(lib='lodash',name='sortBy',args=[list(range(5000)),f]),{'f':lambda x:-x});print('callback',round((time.time()-t)/5000*1e6),'us')
t=time.time()
ids=[send(lib='slugify',args=['Hello']) for i in range(N)]
[wait(i) for i in ids];print('sent together',round((time.time()-t)/N*1e6),'us')
