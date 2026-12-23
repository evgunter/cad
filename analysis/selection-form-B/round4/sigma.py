# true least translation of a LINE partner that makes the pair tangent, at 40 digits
import pickle, math, sys, collections
from mpmath import mp, mpf, sqrt, cos, sin, findroot
mp.dps = 40
def setup(p):
    V = lambda x: [mpf(t) for t in x]
    c, a, u, o, d = V(p.c), V(p.a), V(p.u), V(p.o), V(p.d)
    dot = lambda x, y: sum(s*t for s, t in zip(x, y))
    nz = lambda x: [t/sqrt(dot(x, x)) for t in x]
    a = nz(a); k = dot(u, a); u = nz([s - k*t for s, t in zip(u, a)])
    v = [a[1]*u[2]-a[2]*u[1], a[2]*u[0]-a[0]*u[2], a[0]*u[1]-a[1]*u[0]]; d = nz(d)
    e = [s - t for s, t in zip(c, o)]; R = mpf(p.R)
    proj = lambda x: [s - dot(x, d)*t for s, t in zip(x, d)]
    e, U, W = proj(e), proj(u), proj(v)
    Ls = [mpf(p.ra) + mpf(p.rb), abs(mpf(p.ra) - mpf(p.rb))]
    def f(phi):
        cs, sn = cos(phi), sin(phi)
        w = [e[i] + R*(cs*U[i] + sn*W[i]) for i in range(3)]
        q = [R*(-sn*U[i] + cs*W[i]) for i in range(3)]
        D2 = dot(w, w); q2 = dot(q, q)
        if q2 == 0: return min(abs(sqrt(D2) - L) for L in Ls)
        a2 = dot(w, q)**2 / q2; b = sqrt(max(D2 - a2, 0))
        return min(sqrt(a2 + (b - L)**2) for L in Ls)
    return f
def fgrid(p, N):
    import gapform as g
    c = g.Ctx(p, g.FA); out = []
    Ls = c.levels
    for k in range(N):
        r = c.read(False, 2*math.pi*k/N); D2 = r['G']; pm = r['pm']
        if pm == 0: out.append(min(abs(r['D']-L) for L in Ls)); continue
        a2 = (r['G1']/2/pm)**2; b = math.sqrt(max(D2-a2, 0)); out.append(min(math.sqrt(a2+(b-L)**2) for L in Ls))
    return out
def sigma(p, N=20000):
    f = setup(p); best = None
    import mpmath
    vals = fgrid(p, N)
    idx = sorted(range(N), key=lambda k: vals[k])[:4]
    for k in idx:
        lo, hi = 2*mp.pi*(k-1)/N, 2*mp.pi*(k+1)/N; g = mpf('0.6180339887498949')
        for _ in range(110):
            x, y = hi - g*(hi-lo), lo + g*(hi-lo)
            if f(x) < f(y): hi = y
            else: lo = x
        v = f((lo+hi)/2)
        if best is None or v < best: best = v
    return best
if __name__ == '__main__':
    eps = sys.argv[1]; src = sys.argv[2]
    rows = pickle.load(open('%s_%s.pkl' % (src, eps), 'rb')); A = [l.split() for l in open('%s_%s.A' % (src, eps))]
    import random; random.seed(1)
    pick = [i for i, r in enumerate(rows) if r['p'].kind == 'LINE' and not r.get('tag', '').startswith('merging') and 'far1e+06' not in r.get('tag', '')]
    random.shuffle(pick); pick = pick[:int(sys.argv[3])]
    out = []
    for i in pick:
        p = rows[i]['p']; s = sigma(p); out.append((i, A[i][1], rows[i]['v'], float(s/p.zero), float(rows[i]['gap'])/p.zero))
    pickle.dump(out, open('sig_%s_%s.pkl' % (src, eps), 'wb'))
