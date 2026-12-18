import sys
sys.argv=[sys.argv[0]]+sys.argv[1:]
import importlib.util, io
spec=importlib.util.spec_from_file_location('o','oracle.py')
src=open('oracle.py').read().replace('\nmain()\n','\n')
ns={}; exec(src,ns)
judge=ns['judge']; K=10.0
def cls(fam,v):
    if fam=='ray': return v.split(':')[0]
    if v.startswith('refused'): return 'refused'
    return v[:5]+('T' if 'Touch' in v else '')
def load(fn):
    d={}
    for line in open(fn):
        r=line.rstrip('\n').split('\t')
        if r[0] in('ray','door'): d[tuple(r[:16])]=r
    return d
b=load(sys.argv[1]); h=load(sys.argv[2])
mv={}; bw={}
for k,rb in b.items():
    rh=h[k]; j=judge(rb); eps=j['eps']; out=abs(j['depth'])>K*eps
    cb,ch=cls(rb[0],rb[16]),cls(rh[0],rh[16])
    if out and cb!=ch:
        key=(rb[0],rb[1],cb,ch); mv[key]=mv.get(key,0)+1
        if ch=='refused' and len(sys.argv)>3: print('NEWREF',rb[:8],rb[13],float(j['depth']),rb[16][:50],'->',rh[16][:70])
for k in sorted(mv): print('MOVED outside band',k,mv[k])
