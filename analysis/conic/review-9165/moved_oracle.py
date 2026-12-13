import re, sys, os
from mpmath import mp, mpf, sin, cos, sqrt
mp.dps = 50
sys.path.insert(0, os.path.dirname(__file__))
from oracle import minimize
num = r'(-?[0-9.]+(?:e-?[0-9]+)?)'
def vec(s, name):
    m = re.search(name + r': (?:Point3|Vec3) \{ x: %s, y: %s, z: %s \}' % (num, num, num), s)
    return [mpf(m.group(i)) for i in (1, 2, 3)]
def cross(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def conic(s):
    o = vec(s, 'origin'); ax = vec(s, 'axis'); u = vec(s, 'u_ref'); v = cross(ax, u)
    if s.startswith('Circle'):
        r = mpf(re.search(r'radius: Size\(%s\)' % num, s).group(1)); a = b = r
    else:
        assert 'held: Centre' in s, s[:200]
        a = mpf(re.search(r'semi_u: Size\(%s\)' % num, s).group(1)); b = mpf(re.search(r'semi_v: Size\(%s\)' % num, s).group(1))
    return lambda t: [o[i] + a*u[i]*cos(t) + b*v[i]*sin(t) for i in range(3)]
def win(s):
    m = re.search(r'win \(%s, %s\)' % (num, num), s); return mpf(m.group(1)), mpf(m.group(2))
lines = open(sys.argv[1]).read().splitlines()
worst = 0
for i, l in enumerate(lines):
    if not l.startswith('GEO'): continue
    prev = lines[i-1]
    m = re.match(r'(\w+) old (\S+) new (\S+)', prev); kind, old, new = m.group(1), float(m.group(2)), mpf(float(m.group(3)))
    g = l[4:]
    if kind in ('OUTSIDE', 'DEPTH'):
        P = conic(g); t0, t1 = win(g)
        c = vec(g[g.index('center'):].replace('center Point3', 'center: Point3', 1), 'center')
        m2 = re.search(r'section \(%s, %s\) Vec3 \{ x: %s, y: %s, z: %s \} Vec3 \{ x: %s, y: %s, z: %s \}' % ((num,)*8), g)
        sa, sb = mpf(m2.group(1)), mpf(m2.group(2)); su = [mpf(m2.group(k)) for k in (3,4,5)]; sv = [mpf(m2.group(k)) for k in (6,7,8)]
        def r2(t):
            p = P(t); d = [p[k]-c[k] for k in range(3)]
            return (sum(d[k]*su[k] for k in range(3))/sa)**2 + (sum(d[k]*sv[k] for k in range(3))/sb)**2
        lo, hi = min(t0, t1), max(t0, t1); minor = min(sa, sb)
        truth = minor*(sqrt(minimize(r2, lo, hi)) - 1) if kind == 'OUTSIDE' else minor*(1 - sqrt(minimize(r2, lo, hi, True)))
    else:
        ma = re.match(r'A (.*?) win \((\S+), (\S+)\) B (.*?) win \((\S+), (\S+)\) @', g)
        A, a0, a1, B, b0, b1 = ma.groups()
        if A.startswith('Line'): L, (s0, s1), C, (t0, t1) = A, (mpf(a0), mpf(a1)), B, (mpf(b0), mpf(b1))
        else: L, (s0, s1), C, (t0, t1) = B, (mpf(b0), mpf(b1)), A, (mpf(a0), mpf(a1))
        o = vec(L, 'origin'); d = vec(L, 'dir'); P = conic(C)
        e0 = [o[k]+d[k]*s0 for k in range(3)]; e1 = [o[k]+d[k]*s1 for k in range(3)]
        def sd2(t):
            p = P(t); w = [p[k]-e0[k] for k in range(3)]; Lv = [e1[k]-e0[k] for k in range(3)]
            LL = sum(x*x for x in Lv); tt = max(mpf(0), min(mpf(1), sum(w[k]*Lv[k] for k in range(3))/LL))
            return sum((w[k]-tt*Lv[k])**2 for k in range(3))
        truth = sqrt(minimize(sd2, min(t0, t1), max(t0, t1)))
    err = new - truth; worst = max(worst, abs(err))
    print(f'{kind:8s} old {old:+.6e} new {float(new):+.9e} truth {mp.nstr(truth, 12)} new-truth {mp.nstr(err, 3)}  {l.split("@")[-1][:60]}')
print('worst |new-truth|', mp.nstr(worst, 3))
