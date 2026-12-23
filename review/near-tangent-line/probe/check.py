import sys, struct
from decimal import Decimal as D, getcontext
from collections import Counter
getcontext().prec = 60
def f(h): return struct.unpack('>d', bytes.fromhex(h))[0]
def dv(s): return [D(f(h)) for h in s.split(',')]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def sub(a,b): return [x-y for x,y in zip(a,b)]
def add(a,b): return [x+y for x,y in zip(a,b)]
def mul(a,k): return [x*k for x in a]
def cross(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def norm(a): return dot(a,a).sqrt()
def load(path):
    rows=[]
    with open(path) as fh:
        head=fh.readline().split()
        eps, k = f(head[2]), f(head[4])
        for line in fh:
            left, mid, right = line.rstrip('\n').split(' | ')
            p = left.split()
            rows.append(dict(i=int(p[0]), kind=int(p[1]), o=dv(p[2]), n=dv(p[3]), r=dv(p[4])[0], q=dv(p[5]), d=dv(p[6]),
                             run=dv(p[7]), meta=[f(h) for h in p[8].split(',')], out=mid.split(), cross=right))
    return eps, k, rows
def truth(c):
    n = c['n']; nn = norm(n); n = mul(n, 1/nn)
    e0 = sub(c['q'], c['o'])
    if c['kind']==0:
        w0 = sub(e0, mul(n, dot(e0,n))); dp = sub(c['d'], mul(n, dot(c['d'],n)))
    else:
        w0 = e0; dp = c['d']
    a2 = dot(dp,dp)
    def dist(t): return norm(add(w0, mul(dp,t))) - c['r']
    root, end = c['run']
    lo, hi = min(root,end), max(root,end)
    if a2 == 0: tmin = lo; free=None
    else:
        free = -dot(w0,dp)/a2
        tmin = min(max(free, lo), hi)
    return dist(root), dist(end), dist(tmin), free
if __name__ == '__main__':
    eps, k, rows = load(sys.argv[1])
    E = D(eps); K = D(k)*E
    tol = D('5e-13')
    stats = Counter(); bad = []
    for c in rows:
        dr, de, dm, free = truth(c)
        reading, on, stays = c['out']
        mx = max(abs(dr), abs(de), abs(dm))
        root_on = abs(dr) <= E
        pts = [add(c['q'], mul(c['d'], t)) for t in c['run']]
        inbox = all(abs(x) <= 1000 for p in pts for x in p) and all(abs(x) <= 1000 for x in c['o']+c['q']) and c['r'] <= 1000
        stats['inbox'] += inbox
        if not inbox: continue
        def flag(what): bad.append((what, c['i'], c['kind'], float(dr/E), float(de/E), float(dm/E), c['meta'], c['out'], float(c['r'])))
        # soundness
        if on == 'true' and mx > E + tol: flag('run_on true but off')
        if reading == 'On' and root_on and mx > E + tol: flag('reading On (root on) but leaves zero')
        if reading == 'On' and not root_on: stats['On with root not on'] += 1; (abs(dr) > E + tol) and flag('C2: reading On, root off by >eps')
        if stays == 'Stays' and root_on and mx > E + tol: flag('between Stays (root on) but leaves zero')
        if stays == 'Stays' and abs(dr) > E + tol: flag('C2: between Stays, root off')
        if stays == 'Leaves' and mx < K - tol: flag('between Leaves but never past K eps')
        if reading == 'Off' and mx < E - tol: flag('reading Off but whole run within eps')
        if reading == 'Off' and mx < K - tol and abs(de) <= E - tol and root_on: flag('reading Off, end on, root on, nothing decided off')
        # completeness
        if mx < E - tol and on != 'true': flag('run_on false, run wholly on')
        if mx < E - tol and reading != 'On': flag('reading not On, run wholly on')
        if mx < E - tol and stays != 'Stays': flag('between not Stays, run wholly on')
        if abs(dm) > K + tol and min(dm, de) < -K - tol or (abs(de) > K + tol):
            if stays != 'Leaves': flag('between not Leaves, a read point decided off')
            if reading != 'Off': flag('reading not Off, a read point decided off')
        if reading == 'Uncertified' : stats['unc'] += 1
    for kk, v in sorted(stats.items(), key=lambda kv: str(kv[0])): print(kk, v)
    cnt = Counter(b[0] for b in bad)
    print('FLAGS', dict(cnt))
    seen = Counter()
    for b in bad:
        seen[b[0]] += 1
        if seen[b[0]] <= 6: print(b)
