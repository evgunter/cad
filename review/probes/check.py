import sys, collections
sys.path.insert(0, __file__.rsplit('/',1)[0])
from oracle import *
EPS = mpf(2)**-52
path = sys.argv[1]
n = collections.Counter(); errs = collections.Counter(); worst = {}
def rec(key, val, line):
    if key not in worst or val > worst[key][0]: worst[key] = (val, line)
cache = {}
sample = 0
for line in open(path):
    k, v, r = parse(line)
    if r[0] == 'ERR':
        n[k+' refused'] += 1; errs[(k, ' '.join(r[1:])[:150])] += 1
        rec(k+' ERR a/c', v[0]/v[1], line[:260]); continue
    key = tuple(v[:11])
    if key not in cache:
        t = truth(v); cache[key] = (t, both(t))
        if sample < 40:   # the closed forms met by quadrature
            sample += 1
            a,c,o,th,ph,lo,hi,u0,du,full = t
            q = a*du*quad(lambda s: cos(s)*sqrt((a*sin(s))**2+(c*cos(s))**2), [lo]+([mpf(0)] if lo<0<hi else [])+[hi], maxdegree=10)
            assert abs(q/cache[key][1][1]-1) < mpf(10)**-20, (line, q)
    t, (fl, ar) = cache[key]
    a, c, o = t[0], t[1], t[2]
    big = max(a, c); reach = big + sqrt(sum(i*i for i in o)); ua, uf = EPS*reach*big, EPS*reach**2*big
    n[k] += 1
    if k == 'F':
        rec('F area miss/ulp', abs(mpf(r[1])-ar)/ua, line); rec('F flux miss/ulp', abs(mpf(r[0])-fl)/uf, line)
        rec('F area rel', abs(mpf(r[1])-ar)/ar, line)
    elif k in ('I','BI','BS','Is'):
        f0,f1,a0,a1 = [mpf(float(x)) for x in r[:4]]
        if not (f0 <= fl <= f1): n[k+' FLUX OUT'] += 1; rec(k+' flux out/ulp', max(f0-fl, fl-f1)/uf, line)
        if not (a0 <= ar <= a1): n[k+' AREA OUT'] += 1; rec(k+' area out/ulp', max(a0-ar, ar-a1)/ua, line)
        if k in ('I','Is'):
            rec(k+' flux width/ulp', (f1-f0)/uf, line); rec(k+' area width/ulp', (a1-a0)/ua, line)
            rec(k+' area width rel', (a1-a0)/ar, line)
        else:
            rel = v[11]
            # the true range of the measure over the box, from its corners
            du=t[8]
            cs = [both((a*(1+i*rel), c*(1+j*rel))+t[2:]) for i in (-1,1) for j in (-1,1)]
            for m,(lo_,hi_),nm in ((0,(f0,f1),'flux'),(1,(a0,a1),'area')):
                R = max(x[m] for x in cs)-min(x[m] for x in cs)
                if not (lo_ <= min(x[m] for x in cs) and max(x[m] for x in cs) <= hi_): n[k+' '+nm+' BOX NOT HELD'] += 1; rec(k+' '+nm+' box not held', mpf(1), line)
                if rel > 1e-8: rec(k+f' {nm} width/true range rel={float(rel):.0e}', (hi_-lo_)/R, line)
                rec(k+f' {nm} width/(rel*size) rel={float(rel):.0e}', (hi_-lo_)/(rel*(big**2 if m else big**3)), line)
    elif k in ('D0','D1'):
        a, c, oo, th, ph, lo, hi, u0, du, full = t
        h = mpf(10)**-18
        i = int(k[1])
        d = lambda s: both(((a*(1+s*h) if i==0 else a), (c*(1+s*h) if i==1 else c))+t[2:])
        p, m = d(1), d(-1); den = 2*h*(a if i==0 else c)
        tf, ta = (p[0]-m[0])/den, (p[1]-m[1])/den
        s = a if i==0 else c
        rec(k+' dflux miss/(ulp/r)', abs(mpf(r[0])-tf)*s/uf, line); rec(k+' darea miss/(ulp/r)', abs(mpf(r[1])-ta)*s/ua, line)
        rec(k+' darea rel', abs(mpf(r[1])-ta)/abs(ar/s), line)
print(dict(n))
for k in sorted(worst): print(f"{k:42s} {float(worst[k][0]):.3e}   {worst[k][1].strip()[:230]}")
print('refusals:')
for k, c in errs.most_common(25): print(c, k)
