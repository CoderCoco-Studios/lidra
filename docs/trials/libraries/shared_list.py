import sys,mmap,time,json,os
import numpy as np
fd,b=int(sys.argv[1]),int(sys.argv[2])
T=time.perf_counter
t=T(); m=mmap.mmap(fd,b,flags=mmap.MAP_PRIVATE,prot=mmap.PROT_READ|mmap.PROT_WRITE); a=np.frombuffer(m); print('map',(T()-t)*1e3,'ms')
t=T(); s=a.sum(); print('sum',s,(T()-t)*1e3,'ms')
a[0]=-1; print('wrote',a[0])
t=T(); x=a*2; fd2=os.memfd_create('back'); os.ftruncate(fd2,b); t2=T(); out=np.frombuffer(mmap.mmap(fd2,b)); out[:]=x; print('copy a result out',(T()-t2)*1e3,'ms')
t=T(); j=json.dumps(x.tolist()); print('as text out',(T()-t)*1e3,'ms',len(j)>>20,'MB'); t=T(); np.array(json.loads(j)); print('as text in',(T()-t)*1e3,'ms')
