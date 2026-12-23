# gap.py <pairs log>: for each refused pair of planes that share a vertex, the gap between the two faces at distance r from it
import re,sys,math
import numpy as np
V=lambda s,k:np.array([float(x) for x in re.search(k+r': (?:Point3|Vec3) \{ x: ([-\d.e+]+), y: ([-\d.e+]+), z: ([-\d.e+]+)',s).groups()])
def parse(p):
    cur=None; out=[]
    for l in open(p,errors='replace'):
        l=l.rstrip('\n')
        if l.startswith('REFUSAL'): cur['ref']=l
        elif l.startswith('FACE'): cur['f'].append({'k':l.split()[1],'s':l,'v':[],'c':[]})
        elif l.startswith('LOOPS'): cur['f'][-1]['loops']=[(a=='true',int(b)) for a,b in re.findall(r'\((true|false), (\d+)\)',l)]; 
        elif l.startswith('SLOT'):
            f=cur['f'][-1]; q=re.search(r'x: ([-\d.e+]+), y: ([-\d.e+]+), z: ([-\d.e+]+)',l) or re.search(r'x: Interval\(DInterval \{ lo: ([-\d.e+]+).*?y: Interval\(DInterval \{ lo: ([-\d.e+]+).*?z: Interval\(DInterval \{ lo: ([-\d.e+]+)',l); f['v'].append((re.search(r'VertexKey\((\w+)\)',l)[1],np.array([float(x) for x in q.groups()]) if q else np.full(3,np.nan))); m=re.search(r'Some\(EdgeKey\((\w+)\)\) (.*)',l); f['c'].append((m[1],m[2]) if m else ('',''))
        elif l:
            a=l.split('\t'); cur={'t':a[0],'body':a[1],'pair':a[3],'kinds':a[4],'f':[],'ok':a[-1]}; out.append(cur)
    return [c for c in out if c['ok']=='false']
def poly(f):
    # segments in the plane's coordinates about an origin set by the caller; curved edges by chords, None if a full turn
    L=[];i=0
    for _,n in f['loops']:
        P=[f['v'][i+j] for j in range(n)];C=[f['c'][i+j] for j in range(n)];i+=n
        for j in range(n):
            a,b=P[j][1],P[(j+1)%n][1]; c=C[j][1]
            if 'Line' in c[:12]: L.append((a,b))
            else: L.append((a,b,c))
    return L
def curved(f): return [c[1][:14] for c in f['c'] if 'Line' not in c[1][:12]]
if __name__=='__main__':
    for c in parse(sys.argv[1]):
        sh=[v for v,_ in c['f'][0]['v'] if v in {w for w,_ in c['f'][1]['v']}]
        print(c['t'].split('::')[-1][:40],c['body'][:6],c['pair'],re.search(r'(shared: \w+\(\w+\(\w+\)\)|stop: \w+)',c['ref'])[0],'both hold',sorted(set(sh)),'curved',[sorted(set(curved(f))) for f in c['f']],'slots',[len(f['v']) for f in c['f']])
