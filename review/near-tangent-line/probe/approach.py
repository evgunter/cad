import sys
from check import load, truth, D, add, mul, f
eps,k,rows = load(sys.argv[1]); E=D(eps)
worst = {}
def upd(key, err, c): 
    if key not in worst or err > worst[key][0]: worst[key] = (err, c['i'], c['kind'], float(c['r']), c['meta'])
n=0
import math
for c in rows:
    pts = [add(c['q'], mul(c['d'], t)) for t in c['run']]
    inbox = all(abs(x) <= 1000 for p in pts for x in p) and all(abs(x) <= 1000 for x in c['o']+c['q'])
    dr,de,dm,free = truth(c)
    least = f(c['out'][0]); fr = f(c['out'][1]); gr, ge = [f(h) for h in c['out'][2].split(',')]
    if not math.isfinite(least): upd('nonfinite', 1, c); continue
    tag = 'in' if inbox else 'out'
    s = c['meta'][0]
    sl = 'cyl s<1e-3' if (c['kind']==0 and s < 1e-3) else ('cyl' if c['kind']==0 else 'sph')
    n += inbox
    upd((tag, sl, 'least'), abs(D(least)-dm), c)
    upd((tag, sl, 'dist end'), abs(D(ge)-de), c)
    upd((tag, sl, 'dist root'), abs(D(gr)-dr), c)
print('in box', n)
for kk in sorted(worst, key=str): print(kk, '%.3e'%worst[kk][0], worst[kk][1:])
