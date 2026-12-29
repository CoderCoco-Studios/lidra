# Fetches Google's Material library and all it stands on, newest version of each.
import re,sys,urllib.request,xml.etree.ElementTree as X,os,concurrent.futures as F
R=["https://dl.google.com/dl/android/maven2/","https://repo1.maven.org/maven2/"]
def get(p):
    for r in R:
        try: return urllib.request.urlopen(r+p,timeout=30).read()
        except Exception as e: err=e
    return None
def ver(v): return [int(x) if x.isdigit() else -1 for x in re.split(r'[.\-]',v)]
have={};poms={}
def pom(g,a,v):
    k=(g,a,v)
    if k not in poms: poms[k]=X.fromstring(re.sub(rb' xmlns="[^"]*"',b'',get(f"{g.replace('.','/')}/{a}/{v}/{a}-{v}.pom"),count=1))
    return poms[k]
todo=[("com.google.android.material","material",sys.argv[1])]
while todo:
    g,a,v=todo.pop()
    if (g,a) in have and ver(have[g,a])>=ver(v): continue
    have[g,a]=v
    p=pom(g,a,v)
    for d in p.findall('./dependencies/dependency'):
        if (d.findtext('scope') or 'compile') in('test','provided') or d.findtext('optional')=='true': continue
        w=d.findtext('version')
        if not w or '$' in w: print('skip',d.findtext('artifactId'),w,'of',a); continue
        todo.append((d.findtext('groupId'),d.findtext('artifactId'),w.strip('[]').split(',')[0]))
def save(i):
    (g,a),v=i; t=poms[g,a,v].findtext('packaging') or 'jar'
    if t not in('aar','jar'): t='jar'
    b=get(f"{g.replace('.','/')}/{a}/{v}/{a}-{v}.{t}")
    if b: open(f"lib/{a}-{v}.{t}",'wb').write(b); return len(b)
    print('none',a,v,t); return 0
with F.ThreadPoolExecutor(8) as e: print(sum(e.map(save,have.items())),len(have))
