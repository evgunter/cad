import sys,re,collections
sys.path.insert(0,'/root/.local/share/cad-work/boxfinish-m4')
from m20 import load,kind,drive
import os
H=os.environ.get('HALVES','0.0125,0.025,0.05,0.1,0.2,0.4').split(',')
for tag in sys.argv[1:]:
    R=load(tag); print(tag)
    drv={d[1]:d for d in R['drives']}
    for i,dr in enumerate(sorted(R['final'],key=lambda d:int(d.rsplit('|d',1)[1]))):
        c=collections.Counter(); n=collections.Counter()
        for f in R['final'][dr]:
            k=f['cls']+('(turned=0)' if f['cls']=='FlipCrossing' and f['detail'].startswith('turned=0 structure=0') else ''); c[k]+=f['vol']; n[k]+=1
        d=drv.get(dr.rsplit('|',1)[1],[]); sp=[x for x in d if x.startswith('splits=')]; me=[x for x in d if x.startswith('members_')]
        lv=[v for cx,v in R['leaf'].items() if kind(cx)=='leaf' and drive(cx)==dr]
        w=collections.Counter()
        for f in R['final'][dr]:
            lo,hi=map(float,re.findall(r'=\[([^,]+),([^\]]+)\]',f['spans'])[0])
            if f['cls']=='Certified': w[round(hi-lo,6)]+=1
        print('  half',H[i] if i<len(H) else '?','|',' '.join('%s %d %.4f'%(k,n[k],c[k]) for k in sorted(c)),'|',' '.join(sp+me),'| leaves replayed',len(lv),'| certified leaf widths',dict(sorted(w.items())))
    print('  parted',len(R['parted']),'zero',collections.Counter(v.split(' at ')[0] for v in R['zero'].values()))
