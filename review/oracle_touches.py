"""Reads touches.txt: how far off the spheroid the ends of a touch's arc, its
reach and an undecided window stand, in eps (they owe 1, 10 and 10)."""
import sys, math
from mpmath import mp, mpf, sqrt, cos, sin, pi
mp.dps = 40
eps = mpf(sys.argv[2])
def dist(a, c, x, z):
    # foot t on (a cos t, c sin t), first quadrant: root of the derivative by bisection
    x, z = abs(x), abs(z)
    f = lambda t: (a*cos(t)-x)*(-a*sin(t))+(c*sin(t)-z)*c*cos(t)
    n, best = 64, None
    ts = [pi/2*mpf(i)/n for i in range(n+1)]
    vals = [f(t) for t in ts]
    cand = [ts[0], ts[-1]]
    for i in range(n):
        if vals[i]*vals[i+1] <= 0:
            lo, hi, s = ts[i], ts[i+1], vals[i]
            for _ in range(110):
                m = (lo+hi)/2; v = f(m)
                if (v < 0) == (s < 0): lo = m
                else: hi = m
            cand.append((lo+hi)/2)
    return min(sqrt((a*cos(t)-x)**2+(c*sin(t)-z)**2) for t in cand)
least = {}
fails = {}
cnt = {}
for line in open(sys.argv[1]):
    f = line.split(); what = f[0]; a, c, off = (mpf(float(x)) for x in f[1:4])
    p = [mpf(float(x)) for x in f[4:]]
    R = min(a, c)**2/max(a, c)
    owe = 1 if what == 'arc' else 10
    cnt[what] = cnt.get(what, 0)+1
    m = min(dist(a, c, sqrt(q[0]**2+q[1]**2), q[2]) for q in (p[:3], p[3:]))/eps
    if m < owe*(1-mpf(10)**-3): fails.setdefault(what, []).append((float(R/eps), float(m), float(a), float(c), float(off)))
    if m < least.get(what, (1e9,))[0]: least[what] = (float(m), float(a), float(c), float(off), float(R/eps))
print(cnt); print('least, a, c, off/eps, R/eps:', least)
for k, v in fails.items():
    v.sort(); print(k, len(v), 'short of', 1 if k == 'arc' else 10, 'eps; greatest R/eps of one', v[-1], 'worst', min(v, key=lambda x: x[1]))
