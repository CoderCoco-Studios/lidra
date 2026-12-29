import subprocess,struct,time,sys,os
def go(name,cmd,env=None):
    f=[]
    for _ in range(7):
        t=time.perf_counter();p=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env=env)
        def call(s):
            b=s.encode();p.stdin.write(struct.pack('<I',len(b))+b);p.stdin.flush();return p.stdout.read(struct.unpack('<I',p.stdout.read(4))[0])
        r=call('Hello World');f.append(time.perf_counter()-t)
    for _ in range(3000):call('Hello World')
    t=time.perf_counter()
    for _ in range(5000):call('Hello World')
    print(name,r,'first %.0f ms'%(sorted(f)[3]*1e3),'then %.0f us'%((time.perf_counter()-t)/5000*1e6))
cp=sys.argv[1];d='./'
go('go',[d+'go/hgo'])
go('python',['python3',d+'py/h.py'],{**os.environ,'PYTHONPATH':d+'py/libs'})
go('java',['java','-cp',cp,'H']);go('java cds',['java','-XX:SharedArchiveFile=h.jsa','-XX:TieredStopAtLevel=1','-cp',cp,'H']);go('java cds full',['java','-XX:SharedArchiveFile=h.jsa','-cp',cp,'H'])
