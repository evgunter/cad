"""A cylinder r = 1 about z, its face z in [-1, 0] ending at the rim z = 0, and a
spline wall S = ((1 + g) C(u), -L v), C an exact arc of half-angle A:
    g = z^2/2 - h * B(s/a) * B((z + d)/a)
so g = g_z = 0 on the rim (tangent there), and with h over a threshold the wall dips through
the cylinder in a closed loop about z = -d. B is the cubic B-spline of spacing a, peak 1.
`depth` is -min g near the bump: > 0 a real loop, < 0 the twin, clear by |depth|.
Everything is formed and checked at 60 digits; the net handed over is f64, and the CHECK
reads that rounded net."""
import sys
from mpmath import mp, mpf, matrix, lu_solve, cos, sin, tan, sqrt, pi
mp.dps = 60
A, L = mpf(1)/4, mpf(1)/2
Q = 4*tan(A/2)          # d theta/du at u = 1/2
def basis(K, p, t):     # all B-splines at t
    n = len(K)-p-1
    k = max(i for i in range(p, n) if K[i] <= t)
    N = [mpf(1)]
    for q in range(1, p+1):
        M = [mpf(0)]*(q+1)
        for r in range(q):
            i = k-q+1+r
            den = K[i+q]-K[i]
            c = N[r]/den
            M[r] += (K[i+q]-t)*c
            M[r+1] += (t-K[i])*c
        N = M
    return k-p, N
def coeffs(K, p, fs):   # interpolate functions in the span at Greville points
    n = len(K)-p-1
    g = [sum(K[i+1:i+p+1])/p for i in range(n)]
    M = matrix(n, n)
    for r, t in enumerate(g):
        j, N = basis(K, p, t)
        for c, x in enumerate(N): M[r, j+c] = x
    return [lu_solve(M, matrix([f(t) for t in g])) for f in fs]
def B(x):               # cubic B-spline, spacing 1, support [-2, 2], peak 1
    x = abs(x)
    if x >= 2: return mpf(0)
    return (4-6*x**2+3*x**3)/4 if x <= 1 else (2-x)**3/4
def build(d, a, depth, tilt=0):
    # tilt = 0: tangent along the rim; tilt > 0: the control, leaving the rim at that slope
    # u interior knots at the bump's (tripled: degree 5 = cubic * quadratic), v's simple
    ku = [mpf(1)/2 + i*a/Q for i in range(-2, 3)]; kv = [(d+i*a)/L for i in range(-2, 3)]
    KU = [mpf(0)]*6 + [k for k in ku for _ in range(3)] + [mpf(1)]*6
    kv = [k for k in kv if k > 0]
    KV = [mpf(0)]*4 + kv + [mpf(1)]*4
    c = cos(A)
    w = lambda u: (1-u)**2 + 2*u*(1-u)*c + u**2
    X = lambda u: ((1-u)**2 + u**2)*c + 2*u*(1-u)
    Y = lambda u: (u**2-(1-u)**2)*sin(A)
    b = lambda u: B(Q*(u-mpf(1)/2)/a)
    base = (lambda z: -tilt*z) if tilt else (lambda z: z*z/2)
    f = lambda z, h: base(z) - h*B((z+d)/a)
    # the depth wanted, in the bump's own neighbourhood (away from the rim's zero)
    lo, hi = min(mpf(0), 8*depth), (d+2*a)**2 + 4*abs(depth) + (d if tilt else 0)   # a twin may need the bump outward
    def near(h):
        zs = [-d + a*mpf(i)/100 for i in range(-100, 101)]
        return min(f(z, h) for z in zs)
    for _ in range(80):
        h = (lo+hi)/2
        if near(h) > -depth: lo = h
        else: hi = h
    h = (lo+hi)/2
    U = coeffs(KU, 5, [w, X, Y, lambda u: X(u)*b(u), lambda u: Y(u)*b(u)])
    V = coeffs(KV, 3, [lambda v: mpf(1), lambda v: -L*v, lambda v: 1+base(-L*v), lambda v: -h*B((d-L*v)/a)])
    nu, nv = len(KU)-6, len(KV)-4
    P, W = [], []
    for i in range(nu):
        for j in range(nv):
            ww = U[0][i]*V[0][j]
            q = [U[1][i]*V[2][j]+U[3][i]*V[3][j], U[2][i]*V[2][j]+U[4][i]*V[3][j], U[0][i]*V[1][j]]
            W.append(float(ww)); P.append([float(x/ww) for x in q])
    KU, KV = [float(k) for k in KU], [float(k) for k in KV]
    return KU, KV, P, W
def surf(net):
    KU, KV, P, W = net
    ku, kv, nv = [mpf(k) for k in KU], [mpf(k) for k in KV], len(KV)-4
    def S(u, v):
        i, Nu = basis(ku, 5, u); j, Nv = basis(kv, 3, v)
        s = [mpf(0)]*4
        for r, x in enumerate(Nu):
            for c, y in enumerate(Nv):
                m = (i+r)*nv+j+c; b = x*y*mpf(W[m]); s[3] += b
                for k in range(3): s[k] += b*mpf(P[m][k])
        return [s[k]/s[3] for k in range(3)]
    return S
def check(net, d, a):
    """The rounded net's own section near the bump."""
    S = surf(net)
    phi = lambda u, v: (lambda q: sqrt(q[0]**2+q[1]**2)-1)(S(u, v))
    uv = lambda s, z: (mpf(1)/2+s/Q, -z/L)
    n = 40; best = None
    for i in range(-n, n+1):
        z = -d + 2*a*mpf(i)/n
        if z >= -a*mpf('0.02'): continue
        for k in range(0, n+1, 2):
            f = phi(*uv(2*a*mpf(k)/n, z))
            if best is None or f < best[0]: best = (f, 2*a*mpf(k)/n, z)
    f0, s0, z0 = best
    if f0 >= 0:
        return dict(loop=False, min=f0, at=z0)
    pts = []
    for k in range(48):     # along 48 rays out of the deepest point, the first sign change, bisected
        t = 2*pi*k/48; hit = None
        for m in range(1, 401):
            r = 3*a*mpf(m)/400
            z = z0 + r*sin(t)
            if z >= 0: break
            if phi(*uv(s0+r*cos(t), z)) > 0: hit = (3*a*mpf(m-1)/400, r); break
        if hit is None: return dict(loop=None, why='a ray left with no sign change', min=f0, at=z0)
        lo, hi = hit
        for _ in range(170):
            m = (lo+hi)/2
            if phi(*uv(s0+m*cos(t), z0+m*sin(t))) > 0: hi = m
            else: lo = m
        pts.append((s0+lo*cos(t), z0+lo*sin(t), abs(phi(*uv(s0+lo*cos(t), z0+lo*sin(t))))))
    return dict(loop=True, min=f0, at=z0, top=max(p[1] for p in pts), wide=max(p[0] for p in pts)-min(p[0] for p in pts), tall=max(p[1] for p in pts)-min(p[1] for p in pts), res=max(p[2] for p in pts))
# (eps, d, depth); a = 0.4 d. Under d ~ 1e-7 the wall's own gap z^2/2 beside the bump falls under
# f64's rounding of the net, so no loop there is separate from the rim: the fixture's floor.
TANGENT = [
    ('1e-6', '0.1', '1e-3'), ('1e-6', '1e-2', '2e-5'), ('1e-6', '1e-2', '1e-5'), ('1e-6', '1e-4', '1e-5'),
    ('1e-6', '1e-4', '1e-3'), ('1e-6', '2e-5', '2e-5'), ('1e-6', '2e-5', '2e-4'),
    ('1e-9', '0.1', '1e-3'), ('1e-9', '1e-2', '1e-5'), ('1e-9', '1e-5', '1e-8'), ('1e-9', '1e-7', '1e-8'),
    ('1e-9', '1e-7', '1e-6'), ('1e-9', '1e-6', '1e-8'), ('1e-9', '3e-7', '2e-9'),
    ('1e-12', '0.1', '1e-3'), ('1e-12', '1e-2', '1e-5'), ('1e-12', '1e-5', '1e-11'),
    ('1e-12', '3e-7', '1e-11'), ('1e-12', '3e-7', '1e-9')]
CONTROL = [(e, '0.1', '1e-3') for e in ('1e-6', '1e-9', '1e-12')]
if __name__ == '__main__':
    only = int(sys.argv[1]) if len(sys.argv) > 1 else None
    rows = [(0, c) for c in TANGENT] + [(mpf(1)/10, c) for c in CONTROL]
    g = lambda x: mp.nstr(x, 4)
    with open('cases.all.txt', 'w') as out:
        for n, (tilt, (es, d, dep)) in enumerate(rows):
            if only is not None and n != only: continue
            d, dep = mpf(d), mpf(dep); a = mpf('0.4')*d
            for sg in (1, -1):
                net = build(d, a, sg*dep, tilt); c = check(net, d, a)
                name = f"{es}|tilt={g(tilt)}|d={g(d)}|a={g(a)}|depth={g(sg*dep)}"
                print(name, {k: v if isinstance(v, (bool, str)) else g(v) for k, v in c.items()}, flush=True)
                assert c['loop'] is (sg > 0), name
                KU, KV, P, W = net
                out.write('\t'.join([name, es, ' '.join(map(repr, KU)), ' '.join(map(repr, KV)), ' '.join(repr(x) for p in P for x in p), ' '.join(map(repr, W))])+'\n')
