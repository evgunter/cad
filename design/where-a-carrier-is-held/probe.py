"""Numeric probes for round-1.md, f64 against 60 digits (needs mpmath)."""
import math, random
from mpmath import mp, mpf, matrix, sin, cos, tan, atan, sqrt, nstr
mp.dps = 60
random.seed(7)
E = lambda v: [mpf(x) for x in v]
dot = lambda a, b: sum(x*y for x, y in zip(a, b))
def cross(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def unit(v):
    n = math.sqrt(dot(v, v)); return [x/n for x in v]
def frame():
    w = unit([random.gauss(0, 1) for _ in range(3)])
    u = unit(cross(w, [random.gauss(0, 1) for _ in range(3)]))
    return u, cross(w, u), w

# 1. Two statements of one plane (one normal, origins some metres apart in
# it), each re-anchored at its exact point nearest the world's origin,
# correctly rounded: do they store equal bits?
same = 0; N = 20000
def foot(o, n):
    s = dot(E(o), E(n))/dot(E(n), E(n))
    return [float(s*x) for x in E(n)]
for _ in range(N):
    u, v, w = frame()
    o = [random.uniform(-10, 10) for _ in range(3)]
    a, b = random.uniform(-5, 5), random.uniform(-5, 5)
    o2 = [o[i]+u[i]*a+v[i]*b for i in range(3)]
    same += foot(o, w) == foot(o2, w)
print(f"1. equal bits after the nearest-point rule: {same} of {N}")

# 2. A point of a wall read against its cone, and a line's quadratic, from a
# stored apex and from a stored station (axis point at the wall's foot, its
# radius). Exact cone: through the f64 radii r, r-taper at heights 0, h.
def cone_case(r, taper, h, trials=400):
    wa = ws = ax = 0; qa = qs = 0
    for _ in range(trials):
        u, v, w = frame()
        c = [random.uniform(-500, 500) for _ in range(3)]
        t = (r-(r-taper))/h                 # f64 slope; the cone narrows along +w
        al = math.atan(t); L = r/math.tan(al)
        apexp = [c[i]+w[i]*L for i in range(3)]
        T = tan(mpf(al)); W = E(w); nW = sqrt(dot(W, W)); W = [x/nW for x in W]
        # a point of the wall, the stored numbers' own cone being the exact one
        th, z = random.uniform(0, 6.28), random.uniform(0, h)
        p = [c[i]+w[i]*z+(u[i]*math.cos(th)+v[i]*math.sin(th))*(r-t*z) for i in range(3)]
        def truth(p):
            q = [mpf(x)-mpf(y) for x, y in zip(p, c)]; z_ = dot(q, W)
            rho = sqrt(dot(q, q)-z_*z_); return (rho-(mpf(r)-T*z_))*cos(mpf(al))
        def by(o, r0):
            q = [x-y for x, y in zip(p, o)]; z_ = dot(q, w)
            pr = [q[i]-w[i]*z_ for i in range(3)]
            return (math.sqrt(dot(pr, pr))-(r0-math.tan(al)*z_))*math.cos(al)
        tr = truth(p)
        wa = max(wa, abs(float(by(apexp, 0.0)-tr))); ws = max(ws, abs(float(by(c, r)-tr)))
        # distance of the stored apex from the exact axis line
        q = [mpf(x)-mpf(y) for x, y in zip(apexp, c)]; z_ = dot(q, W)
        ax = max(ax, float(sqrt(abs(dot(q, q)-z_*z_))))
        # line through p-ish, at a definite crossing angle: residual C as a length
        d = unit([random.gauss(0, 1) for _ in range(3)])
        s0 = random.uniform(-1, 1); pp = [p[i]+d[i]*s0*r for i in range(3)]
        qx = [mpf(x)-mpf(y) for x, y in zip(pp, c)]; zx = dot(qx, W)
        Cx = ((mpf(r)-T*zx)**2-(dot(qx, qx)-zx*zx))*cos(mpf(al))**2
        q = [pp[i]-apexp[i] for i in range(3)]; za = dot(q, w)
        Ca = za*za-dot(q, q)*math.cos(al)**2
        q = [pp[i]-c[i] for i in range(3)]; zs = dot(q, w)
        pr = [q[i]-w[i]*zs for i in range(3)]
        Cs = ((r-math.tan(al)*zs)**2-dot(pr, pr))*math.cos(al)**2
        qa = max(qa, abs(float((Ca-Cx)/(2*r)))); qs = max(qs, abs(float((Cs-Cx)/(2*r))))
    print(f"2. r={r} taper={taper} h={h} apex {r*h/taper:.2e} m: point off the wall, by apex {wa:.1e} by station {ws:.1e}; "
          f"stored apex off the axis {ax:.1e}; line's C/2r, by apex {qa:.1e} by station {qs:.1e}")
for c in [(1.0, 0.5, 1.0), (0.5, 2e-3, 5.0), (1.0, 1e-3, 2.0), (10.0, 1e-4, 10.0), (100.0, 3e-4, 10.0), (1.0, 1e-7, 1.0)]:
    cone_case(*c)

# 3. An apex the box holds, derived from a station: largest miss.
worst = 0
for _ in range(20000):
    u, v, w = frame(); c = [random.uniform(-900, 900) for _ in range(3)]
    al = 10**random.uniform(-3, 0.15); L = 10**random.uniform(-3, 3.2); r = L*math.tan(al)
    got = [c[i]+w[i]*(r/math.tan(al)) for i in range(3)]
    ex = [mpf(c[i])+mpf(w[i])*mpf(r)/tan(mpf(al)) for i in range(3)]
    if max(abs(x) for x in got) > 1000: continue
    worst = max(worst, float(sqrt(sum((mpf(a)-b)**2 for a, b in zip(got, ex)))))
print(f"3. derived in-box apex, worst miss {worst:.1e} m (floor 32uD = {32*2**-53*3464.1:.1e})")

# 4. The import's slide of a far-stated plane to its foot nearest a point of
# the piece: plain f64, and correctly rounded.
for far in (5e3, 1e6, 1e8):
    pl = cr = 0
    for _ in range(2000):
        u, v, w = frame(); q = [random.uniform(-900, 900) for _ in range(3)]
        o = [q[i]+u[i]*far*.8+v[i]*far*.6 for i in range(3)]
        s = dot([o[i]-q[i] for i in range(3)], w); f = [q[i]+w[i]*s for i in range(3)]
        S = dot([mpf(o[i])-mpf(q[i]) for i in range(3)], E(w))/dot(E(w), E(w))
        g = [float(mpf(q[i])+mpf(w[i])*S) for i in range(3)]
        h = lambda a: abs(float(dot([mpf(a[i])-mpf(o[i]) for i in range(3)], E(w))))
        pl = max(pl, h(f)); cr = max(cr, h(g))
    print(f"4. plane stated {far:.0e} m off, slid: plane moves by {pl:.1e} (plain), {cr:.1e} (correctly rounded)")
