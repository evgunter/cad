# The newly refusing fit refusals whose designed fillet is decided: is the in-band candidate the one the ladder ranks first?
import sys, json
sys.path.insert(0,'.')
from allc2 import tab
K=10
for st,e in (('A','1e-6'),('R','1e-6'),('R','1e-9'),('R','1e-12')):
    eps=float(e); D=json.load(open('%s_%s.y.delta.json'%(st,e))); Bd=open('%s_%s.bodies'%(st,e)).read().split('\n'); J=[json.loads(l) for l in open('%s_%s.jsonl'%(st,e))]
    ids=[i for k,v in D.items() if 'UNEXPLAINED' in k for i in v]
    out=[]; 
    for i in ids:
        if not Bd[i].startswith('AA'): out.append((i,'line family')); continue
        rows=[r for r in tab(Bd[i],eps) if r.get('cornerside')]
        cand=[r for r in rows if not any(m<=-K for m in r['fit'])]          # read and not decided Negative
        first=min(cand,key=lambda r:r['setback_sum']) if cand else None
        und=[r for r in cand if any(1<abs(m)<K for m in r['fit'])]
        d=J[i]['d']
        out.append((i,'r=%g rho=(%.3g,%.3g) types %s%s'%(d['r'],d['vin'],d['vout'],d['tin'],d['tout']),'undecided ranked first' if first in und else 'undecided NOT first', 'in-band margins %s'%[tuple(round(m,2) for m in r['fit']) for r in und]))
    print(st,e,len(ids)); 
    for o in out[:20]: print('   ',o)
