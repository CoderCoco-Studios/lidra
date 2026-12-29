import sys,os
sys.path.insert(0,'libs')
import slugify,PIL.Image,requests,numpy,encodings.idna
ok=tuple(os.path.realpath(p) for p in sys.path if p)+(sys.prefix,)
def hook(e,a):
    if e=='open' and isinstance(a[0],(str,bytes)) and not os.path.realpath(os.fsdecode(a[0])).startswith(ok):raise PermissionError('files: '+str(a[0]))
    if e in('subprocess.Popen','os.system','os.exec','os.posix_spawn','os.fork'):raise PermissionError('programs')
    if e in('socket.connect','socket.getaddrinfo'):raise PermissionError('network')
sys.addaudithook(hook)
import subprocess,time,io
for n,f in {'pillow opens /etc/passwd':lambda:PIL.Image.open('/etc/passwd'),'requests':lambda:requests.get('http://localhost:1'),'subprocess':lambda:subprocess.run(['ls']),'numpy load':lambda:numpy.fromfile('/etc/passwd',dtype='u1',count=3),'numpy save':lambda:numpy.ones(3).tofile('/tmp/outside.bin'),'native pillow save':lambda:PIL.Image.new('RGB',(2,2)).save('/tmp/outside.png')}.items():
    try:print(n,'ran',f())
    except Exception as e:print(n,'refused:',type(e).__name__,e)
t=time.perf_counter()
for _ in range(20000):slugify.slugify('Hello World')
print((time.perf_counter()-t)/20000*1e6,'us')
