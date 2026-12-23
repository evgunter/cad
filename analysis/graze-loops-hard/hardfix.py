"""Loops in the sub-eps sliver at a face's end: the cases loopfix.py has none of.

Partner (cases `cyl`): the cylinder r = 1 about z, its face z in [-1, 0], ending at the rim z = 0.
Partner (cases `sphere`): the sphere r = 1 about the origin, its face the cap z >= 0.9, top (0, 0, 1).

The cylinder walls are S(u, v) = ((1 + g(u, v)) C(u), z(u, v)), C the exact arc of half-angle 1/4
loopfix.py uses, g and z bicubic splines, so the net is degree (5, 3) and phi = g. The wall's first
row v = 0 is at z = row * eps, row in {0, +0.9, -0.9}: on the face's end, above it, below it.

  part  z = row eps - (1 - s(u)) v / 2 + s(u) R(v), s a step 0 -> 1 over u in [0.4, 0.6]: the wall
        goes down from the row where u <= 0.4 and rises from it where u >= 0.6, there by 0.8 eps
        over the strip v <= 0.225 (R' = 3.6 eps, never less) and steeply above it. The section is
        one band v in about (0.07, 0.16), u in about (0.2, 0.75): 3.5 to 8 cm below the end where
        the wall goes down, and under the risen part between 0.25 eps and 0.6 eps above the row,
        T eps deep there (T = 100, or T = 0.3: a ripple inside the band).
  high  z = row eps + 0.005 (1 - (v - 0.3)^2 / 0.09): up 5 mm from the row everywhere (tangent to
        the cylinder along it), over, and back down past the end; the loop is 1 cm below the end.
  lip   z = row eps + 0.6 eps v (0.4 - v) / 0.04 - 0.05 m(v), m = 0 on v <= 0.2: up 0.6 eps from
        the row everywhere over v <= 0.2, then down 5 cm. The row stands 1e-4 outside the cylinder;
        the wall crosses inward at about 0.45 eps above the row and comes back out about 1 cm down.
  cap   (sphere) a plane patch whose row v = 0 is the line x = x0 in the plane z = 1 - below eps and
        which rises from it at slope s towards the axis. below = 0.9: the tangent plane's sliver.
        below = 100: the control, a row decided under the top.

Each has a twin with no section off the row. Everything is formed at 60 digits; the net handed
over is f64 and the CHECK reads that rounded net."""
import sys
from mpmath import mp, mpf, matrix, cos, sin, sqrt
mp.dps = 60
A, L = mpf(1)/4, mpf(1)/2
F = lambda s: mpf(s)

def basis(K, p, t):     # all B-splines of degree p at t, and the first one's index
    n = len(K)-p-1
    k = max(i for i in range(p, n) if K[i] <= t)
    N = [mpf(1)]
    for q in range(1, p+1):
        M = [mpf(0)]*(q+1)
        for r in range(q):
            i = k-q+1+r
            c = N[r]/(K[i+q]-K[i])
            M[r] += (K[i+q]-t)*c
            M[r+1] += (t-K[i])*c
        N = M
    return k-p, N
def clamped(breaks, p, mult=1):
    return [mpf(0)]*(p+1) + [F(b) for b in breaks for _ in range(mult)] + [mpf(1)]*(p+1)
def greville(K, p):
    return [sum(K[i+1:i+p+1])/p for i in range(len(K)-p-1)]
def collocation(K, p):
    g = greville(K, p); n = len(g); M = matrix(n, n)
    for r, t in enumerate(g):
        j, N = basis(K, p, t)
        for c, x in enumerate(N): M[r, j+c] = x
    return g, M**-1
class Spl:
    """A cubic spline by its coefficients."""
    def __init__(s, K, c): s.K, s.c = K, list(c)
    def __call__(s, t):
        j, N = basis(s.K, 3, t)
        return sum(x*s.c[j+i] for i, x in enumerate(N))
def exact(K, f):        # f in the span: interpolated at the Greville points
    g, Mi = collocation(K, 3)
    return Spl(K, Mi*matrix([f(t) for t in g]))
def shape(K, f):        # Schoenberg: coefficients are f at the Greville points (keeps monotone, exact on linear)
    return Spl(K, [f(t) for t in greville(K, 3)])
def B(x):               # cubic B-spline, spacing 1, support [-2, 2], peak 1
    x = abs(x)
    if x >= 2: return mpf(0)
    return (4-6*x**2+3*x**3)/4 if x <= 1 else (2-x)**3/4

def net(UB, KV, gt, zt):
    """The degree (5, 3) net of ((1 + g) C(u), z), g and z sums of a(u) b(v) over cubic splines."""
    K5 = clamped(UB, 5, 3)
    g5, Mi = collocation(K5, 5)
    c = cos(A)
    w = lambda u: (1-u)**2 + 2*u*(1-u)*c + u**2
    X = lambda u: ((1-u)**2 + u**2)*c + 2*u*(1-u)
    Y = lambda u: (u**2-(1-u)**2)*sin(A)
    nv = len(KV)-4
    ga = [[a(t) for t in g5] for a, _ in gt]; za = [[a(t) for t in g5] for a, _ in zt]
    wc = Mi*matrix([w(t) for t in g5])
    cols = []
    for j in range(nv):
        gj = [sum(ga[k][r]*gt[k][1].c[j] for k in range(len(gt))) for r in range(len(g5))]
        zj = [sum(za[k][r]*zt[k][1].c[j] for k in range(len(zt))) for r in range(len(g5))]
        cols.append((Mi*matrix([(1+gj[r])*X(t) for r, t in enumerate(g5)]),
                     Mi*matrix([(1+gj[r])*Y(t) for r, t in enumerate(g5)]),
                     Mi*matrix([zj[r]*w(t) for r, t in enumerate(g5)])))
    P, W = [], []
    for i in range(len(g5)):
        for j in range(nv):
            W.append(float(wc[i])); P.append([float(q[i]/wc[i]) for q in cols[j]])
    return [float(k) for k in K5], [float(k) for k in KV], P, W

def part(eps, row, T, sign):
    UB = ['.15', '.2', '.25', '.3', '.35', '.4', '.45', '.5', '.55', '.6', '.65', '.7', '.75', '.8']
    VB = ['.025', '.075', '.125', '.175', '.225', '.375', '.525', '.675']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    near = lambda t, x: abs(t-F(x)) < F('1e-9')
    def by(K, table, default):      # coefficients chosen at the Greville points
        return Spl(K, [next((val for x, val in table if near(t, x)), default(t)) for t in greville(K, 3)])
    half = mpf(1)/2
    s = by(KU, [('.5', half)], lambda t: mpf(t > half))                      # 0 on u <= .4, 1 on u >= .6
    om = by(KU, [('.5', half)], lambda t: mpf(F('.22') < t < half))          # the band where the wall goes down
    ta = by(KU, [('.5', half), ('.7', half)], lambda t: mpf(half < t < F('.68')))   # and under the risen part
    one, lin = shape(KV, lambda v: mpf(1)), shape(KV, lambda v: v)
    nb = len(KV)-4
    mu = Spl(KV, [mpf(0)]*(nb-4) + [F('.3'), F('.6'), F('.85'), mpf(1)])     # 0 on v <= .225, then up
    vl = F('.225')
    bt = exact(KV, lambda v: B((v-F('.125'))/F('.05')))
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    sm = Spl(KU, [1-x for x in s.c])
    Hs, kd, hd, sep = F('.05'), F('.05'), F('.02'), F('.02')
    zt = [(cst(KU, row*eps), one), (sm, Spl(KV, [-L*x for x in lin.c])),
          (s, Spl(KV, [F('.8')*eps*a/vl + Hs*b for a, b in zip(lin.c, mu.c)]))]
    amp = Spl(KU, [sign*(hd*a + F('1.56')*T*eps*b) for a, b in zip(om.c, ta.c)])
    gt = [(sm, Spl(KV, [kd*x for x in lin.c])),
          (s, Spl(KV, [T*eps*a/vl + sep*b for a, b in zip(lin.c, mu.c)])),
          (Spl(KU, [-x for x in amp.c]), bt)]
    return net(UB, KV, gt, zt), dict(box=('.1', '.85', '.03', '.22'), inside=('.3', '.115'))
def high(eps, row, sign):
    UB = ['.4', '.45', '.5', '.55', '.6']; VB = ['.75', '.785', '.82', '.855', '.89']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    Hup, cb, vc, depth = F('.005'), F('.03'), F('.82'), F('.002')
    zt = [(cst(KU, 1), exact(KV, lambda v: row*eps + Hup*(1-(v-F('.3'))**2/F('.09'))))]
    gt = [(cst(KU, 1), exact(KV, lambda v: cb*v*v)),
          (exact(KU, lambda u: -(cb*vc*vc + sign*depth)*B((u-F('.5'))/F('.05'))), exact(KV, lambda v: B((v-vc)/F('.035'))))]
    return net(UB, KV, gt, zt), dict(box=('.38', '.62', '.74', '.9'), inside=('.5', '.82'))
def lip(eps, row, sign):
    UB = ['.4', '.45', '.5', '.55', '.6']; VB = ['.05', '.2', '.35', '.5', '.65', '.8']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    nb = len(KV)-4
    mu = Spl(KV, [mpf(0)]*(nb-5) + [F('.1'), F('.3'), F('.55'), F('.8'), mpf(1)])   # 0 on v <= .2
    para = exact(KV, lambda v: row*eps + F('.6')*eps*v*(F('.4')-v)/F('.04'))
    c0, h = F('1e-4'), F('1.08e-2')
    zt = [(cst(KU, 1), Spl(KV, [a - F('.05')*b for a, b in zip(para.c, mu.c)]))]
    gt = [(cst(KU, 1), cst(KV, c0)),
          (exact(KU, lambda u: -sign*h*B((u-F('.5'))/F('.05'))), exact(KV, lambda v: B((v-F('.35'))/F('.15'))))]
    return net(UB, KV, gt, zt), dict(box=('.38', '.62', '.02', '.68'), inside=('.5', '.35'))
def cap(eps, below, sign):
    """Plane z = 1 - below eps + s (x0 - x), y = (2u - 1) W, x = x0 - 2 W v."""
    rc = sqrt(2*below*eps)
    x0, s = (F('1.25')*rc, F('.25')*rc) if sign > 0 else (12*rc, 12*rc)
    W = 4*x0/F('1.25')/4 if sign > 0 else 2*x0
    P = []
    for i in range(6):
        for j in range(4):
            u, v = mpf(i)/5, mpf(j)/3
            x = x0 - 2*W*v
            P.append([float(x), float((2*u-1)*W), float(1 - below*eps + s*(x0-x))])
    n = ([0.0]*6 + [1.0]*6, [0.0]*4 + [1.0]*4, P, [1.0]*24)
    # the section, if any, is the circle about x = s of radius sqrt((x0 - s)^2 - x0^2 + rc^2), in the chart:
    r = sqrt((x0-s)**2 - x0**2 + rc**2) if sign > 0 else rc
    um, vm = mpf(1)/2, (x0-s)/(2*W)
    du, dv = F('1.5')*r/(2*W), F('1.5')*r/(2*W)
    return n, dict(box=(um-du, um+du, max(vm-dv, vm/4), vm+dv), inside=(um, vm))

def surf(net):
    KU, KV, P, W = net
    ku, kv, nv = [mpf(k) for k in KU], [mpf(k) for k in KV], len(KV)-4
    Pm = [[mpf(x) for x in p] for p in P]; Wm = [mpf(x) for x in W]
    def S(u, v):
        i, Nu = basis(ku, 5, u); j, Nv = basis(kv, 3, v)
        s = [mpf(0)]*4
        for r, x in enumerate(Nu):
            for c, y in enumerate(Nv):
                m = (i+r)*nv+j+c; b = x*y*Wm[m]; s[3] += b
                for k in range(3): s[k] += b*Pm[m][k]
        return [s[k]/s[3] for k in range(3)]
    return S
def check(net, partner, hint, n=48):
    """The rounded net's own section: a fence round the box on which phi > 0, phi < 0 inside it,
    and the height of every point of the section found in the box (zero crossings along the
    grid's lines, bisected). `top` is the highest of them, `rest` the least phi on the rest of
    the wall off its first row."""
    S = surf(net)
    if partner == 'cyl': f = lambda u, v: (lambda q: (sqrt(q[0]**2+q[1]**2)-1, q[2]))(S(u, v))
    else: f = lambda u, v: (lambda q: (sqrt(q[0]**2+q[1]**2+q[2]**2)-1, q[2]))(S(u, v))
    u1, u2, v1, v2 = [F(x) for x in hint['box']]
    us = [u1+(u2-u1)*mpf(i)/n for i in range(n+1)]; vs = [v1+(v2-v1)*mpf(j)/n for j in range(n+1)]
    G = [[f(u, v) for v in vs] for u in us]
    fence = min(min(G[0][j][0], G[n][j][0], G[j][0][0], G[j][n][0]) for j in range(n+1))
    for k in range(4*n):    # the fence again, between the grid's points
        t = (mpf(k)+mpf(1)/2)/(4*n)
        fence = min(fence, f(u1+(u2-u1)*t, v1)[0], f(u1+(u2-u1)*t, v2)[0], f(u1, v1+(v2-v1)*t)[0], f(u2, v1+(v2-v1)*t)[0])
    lowest = min(G[i][j][0] for i in range(n+1) for j in range(n+1))
    lowest = min(lowest, f(*[F(x) for x in hint['inside']])[0])
    # the rest of the wall, off the row: is anything else under zero?
    m = 24
    rest = min(f(mpf(i)/m, mpf(j)/m)[0] for i in range(m+1) for j in range(1, m+1)
               if not (u1 <= mpf(i)/m <= u2 and v1 <= mpf(j)/m <= v2))
    out = dict(fence=fence, lowest=lowest, rest=rest)
    if lowest >= 0:
        return dict(out, loop=False)
    zs = []
    def cross(p, q):        # bisect a sign change between two chart points
        for _ in range(70):
            mid = ((p[0]+q[0])/2, (p[1]+q[1])/2)
            if (f(*mid)[0] > 0) == (f(*p)[0] > 0): p = mid
            else: q = mid
        zs.append((f(*p)[1], p[0]))
    for i in range(n+1):
        for j in range(n+1):
            if j < n and (G[i][j][0] > 0) != (G[i][j+1][0] > 0): cross((us[i], vs[j]), (us[i], vs[j+1]))
            if i < n and (G[i][j][0] > 0) != (G[i+1][j][0] > 0): cross((us[i], vs[j]), (us[i+1], vs[j]))
    return dict(out, loop=fence > 0, top=max(zs)[0], bottom=min(zs)[0], points=len(zs), u_from=min(u for _, u in zs), u_to=max(u for _, u in zs))

EPS = ['1e-6', '1e-9', '1e-12']
ROWS = ['0', '0.9', '-0.9']
def cases():
    for e in EPS:
        for r in ROWS:
            for T in ('100', '0.3'):
                for sg in (1, -1): yield f"part|{e}|row={r}|T={T}|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, r=r, T=T, sg=sg: part(F(e), F(r), F(T), sg))
            for sg in (1, -1): yield f"high|{e}|row={r}|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, r=r, sg=sg: high(F(e), F(r), sg))
            for sg in (1, -1): yield f"lip|{e}|row={r}|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, r=r, sg=sg: lip(F(e), F(r), sg))
        for below in ('0.9', '100'):
            for sg in (1, -1): yield f"cap|{e}|below={below}|{'loop' if sg > 0 else 'twin'}", e, 'sphere', (lambda e=e, below=below, sg=sg: cap(F(e), F(below), sg))
if __name__ == '__main__':
    only = sys.argv[1:] and [int(x) for x in sys.argv[1:]]
    g = lambda x: mp.nstr(x, 5)
    with open('cases.txt' if not only else 'cases.some.txt', 'w') as out, open('truth.txt' if not only else 'truth.some.txt', 'w') as truth:
        for k, (name, es, partner, build) in enumerate(cases()):
            if only and k not in only: continue
            nt, hint = build(); c = check(nt, partner, hint)
            end = mpf(0) if partner == 'cyl' else mpf(1)
            if c['loop']: c['top_over_end_in_eps'] = (c['top']-end)/F(es); c['bottom_under_end'] = end-c['bottom']
            line = f"{k}\t{name}\t" + ' '.join(f"{a}={v if isinstance(v, (bool, int)) else g(v)}" for a, v in c.items())
            print(line, flush=True); truth.write(line+'\n'); truth.flush()
            assert c['loop'] is name.endswith('loop'), name
            assert c['rest'] > 0 and (c['loop'] or c['lowest'] > 0), name
            KU, KV, P, W = nt
            out.write('\t'.join([name, es, ' '.join(map(repr, KU)), ' '.join(map(repr, KV)), ' '.join(repr(x) for p in P for x in p), ' '.join(map(repr, W)), partner])+'\n')
            out.flush()
