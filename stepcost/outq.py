"""outermost questions of a log dir by weight: outq.py dir [n]; splits first reading from the rest"""
import sys,glob
from collections import defaultdict
R=[];agg=defaultdict(lambda:[0,0,0])
for f in glob.glob(sys.argv[1]+'/*.tsv'):
    t='?'
    for l in open(f,errors='replace'):
        p=l.rstrip('\n').split('\t')
        if p[0]=='T': t=p[3].split('::',1)[-1]; continue
        if p[0] not in 'QU' or len(p)<35 or not p[34].startswith('outer=1'): continue
        w=int(p[26]); k=(p[0],p[4]); a=agg[k]; a[0]+=int(p[12]); a[1]+=w*int(p[12]); a[2]=max(a[2],w)
        if w>2e7: R.append((w,p[0],p[4],p[8],p[7]+'/'+p[6],t[:80],(p[35] if len(p)>35 else '')[:110]))
n=int(sys.argv[2]) if len(sys.argv)>2 else 25
print('by name: n, sum, most'); 
for k,a in sorted(agg.items(),key=lambda x:-x[1][2])[:22]: print('  ',k[0],k[1],a[0],f'{a[1]:.3g} {a[2]:.3g}')
seen=set()
for r in sorted(R,reverse=True):
    k=(r[1],r[2],r[5])
    if k in seen: continue
    seen.add(k); print(f'{r[0]:.3g}',*r[1:])
    if len(seen)>=n: break
