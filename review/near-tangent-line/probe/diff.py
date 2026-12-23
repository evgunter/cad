import sys
from collections import Counter
from check import load, truth, D, add, mul
eps,k,H = load(sys.argv[1]); _,_,B = load(sys.argv[2])
E=D(eps); K=D(k)*E
import re
def strip(s): return re.sub(r'Indeterminate\{[^}]*\}[^}]*\}', 'I', re.sub(r'-?\d+\.\d+(e-?\d+)?','#',s))
cnt=Counter(); shown=Counter()
for h,b in zip(H,B):
    pts = [add(h['q'], mul(h['d'], t)) for t in h['run']]
    if not (all(abs(x) <= 1000 for p in pts for x in p) and all(abs(x) <= 1000 for x in h['o']+h['q'])): continue
    dr,de,dm,free = truth(h)
    root_on = abs(dr) <= E
    for name, x, y in [('reading',h['out'][0],b['out'][0]),('on',h['out'][1],b['out'][1]),('between',h['out'][2],b['out'][2]),('cross',strip(h['cross'])[:90],strip(b['cross'])[:90])]:
        if x!=y:
            key=(name, 'root_on' if root_on else 'root_off', y,'->',x) if name!='cross' else (name,y,'->',x)
            cnt[key]+=1
            if shown[key]<2 and name=='cross':
                shown[key]+=1; print(h['i'], h['kind'], float(h['r']), h['meta'], [float(z/E) for z in (dr,de,dm)], '\n  base', b['cross'][:300], '\n  head', h['cross'][:300])
for kk,v in sorted(cnt.items(), key=lambda kv:-kv[1]): print(v, kk)
