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

def part(eps, row, T, sign, tan=False):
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
          (s, Spl(KV, [T*eps*a + sep*b for a, b in zip((exact(KV, lambda v: (v/vl)**2) if tan else Spl(KV, [x/vl for x in lin.c])).c, mu.c)])),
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
def lip(eps, row, sign, tan=False):
    UB = ['.4', '.45', '.5', '.55', '.6']; VB = ['.05', '.2', '.35', '.5', '.65', '.8']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    nb = len(KV)-4
    mu = Spl(KV, [mpf(0)]*(nb-5) + [F('.1'), F('.3'), F('.55'), F('.8'), mpf(1)])   # 0 on v <= .2
    para = exact(KV, lambda v: row*eps + F('.6')*eps*v*(F('.4')-v)/F('.04'))
    c0, h = F('1e-4'), F('1.08e-2')
    zt = [(cst(KU, 1), Spl(KV, [a - F('.05')*b for a, b in zip(para.c, mu.c)]))]
    off = Spl(KV, [mpf(0), mpf(0)] + [c0]*(nb-2)) if tan else cst(KV, c0)     # tan: on the cylinder and tangent to it along the row
    gt = [(cst(KU, 1), off),
          (exact(KU, lambda u: -sign*h*B((u-F('.5'))/F('.05'))), exact(KV, lambda v: B((v-F('.35'))/F('.15'))))]
    return net(UB, KV, gt, zt), dict(box=('.38', '.62', '.02', '.68'), inside=('.5', '.35'))
def pocket(eps, row, sign):
    """A slit along the rim. g = G (((u - .5)/.08)^2 + ((v - .5)/.3)^2 - 1): the wall crosses the
    cylinder inward 0.6 eps over the row and back outward 0.3 eps over it, 1 cm deep between, and
    in the middle of that hangs 5 cm down. The whole loop is within 0.6 eps of the end; the two
    crossings are two sheets of the wall 0.3 eps apart. The twin is the same wall 2 cm further out."""
    UB = ['.44', '.46', '.48', '.5', '.52', '.54', '.56']
    VB = ['.4', '.45', '.5', '.55', '.6']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    G = F('.01')
    level = shape(KV, lambda v: row*eps + F('.6')*eps*(1 if v < F('.5') else mpf(1)/2))
    zt = [(cst(KU, 1), level),
          (exact(KU, lambda u: -F('.05')*B((u-F('.5'))/F('.02'))), exact(KV, lambda v: B((v-F('.5'))/F('.05'))))]
    gt = [(exact(KU, lambda u: G*((u-F('.5'))/F('.08'))**2), cst(KV, 1)),
          (cst(KU, 1), exact(KV, lambda v: G*((v-F('.5'))/F('.3'))**2 - (G if sign > 0 else -G)))]
    return net(UB, KV, gt, zt), dict(box=('.38', '.62', '.1', '.9'), inside=('.5', '.5'))
def two(eps, row, sign):
    """Both ends of the face z in [-0.05, 0]: up 0.6 eps from the row, down to 0.9 eps over the
    lower end, and on down to 0.3 eps over it. The loop's top is on the upper lip, its bottom on
    the lower one."""
    UB = ['.4', '.45', '.5', '.55', '.6']
    VB = ['.05', '.2', '.275', '.35', '.5', '.65', '.725', '.8', '.95']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    lo, c0, h = -F('.05'), F('1e-4'), F('3.65e-2')
    top, bot = row*eps + F('.6')*eps, lo + F('.9')*eps
    def z(t):       # by coefficient: flat enough that each lip's strand is on it
        if t < F('.3'): return row*eps + F('.6')*eps*min(mpf(1), t/F('.175'))
        if t < F('.7'): return top + (bot-top)*(t-F('.3'))/F('.4')
        return bot - F('.6')*eps*(t-F('.7'))/F('.3')
    zt = [(cst(KU, 1), shape(KV, z))]
    gt = [(cst(KU, 1), cst(KV, c0)),
          (exact(KU, lambda u: -sign*h*B((u-F('.5'))/F('.05'))), exact(KV, lambda v: B((v-F('.5'))/F('.225'))))]
    return net(UB, KV, gt, zt), dict(box=('.38', '.62', '.06', '.94'), inside=('.5', '.5'))
def round_(eps, row, sign):
    """A loop round a patch at the end: the wall lies 2 cm under the end, and the loop is there;
    inside the loop a flat top stands 0.6 eps over the row, and on it the wall comes back to
    0.3 eps inside the cylinder."""
    UB = ['.3', '.35', '.4', '.44', '.45', '.47', '.5', '.53', '.55', '.56', '.6', '.65', '.7']
    VB = ['.3', '.35', '.4', '.44', '.45', '.47', '.5', '.53', '.55', '.56', '.6', '.65', '.7']
    KU, KV = clamped(UB, 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    c0, h, low = F('1e-3'), F('1.1e-2'), F('.02')
    flat = lambda K: shape(K, lambda t: mpf(1) if abs(t-F('.5')) < F('.07') else mpf(0))     # 1 on [.45, .55], 0 off [.35, .65]
    big = lambda K: exact(K, lambda t: B((t-F('.5'))/F('.1')))
    small = lambda K: exact(K, lambda t: B((t-F('.5'))/F('.03')))
    up = low + row*eps + F('.6')*eps
    zt = [(cst(KU, 1), cst(KV, -low)), (flat(KU), Spl(KV, [up*x for x in flat(KV).c]))]
    gt = [(cst(KU, 1), cst(KV, c0)), (big(KU), Spl(KV, [-sign*h*x for x in big(KV).c]))]
    if sign > 0: gt.append((small(KU), Spl(KV, [(h-c0-F('.3')*eps)*x for x in small(KV).c])))
    return net(UB, KV, gt, zt), dict(box=('.28', '.72', '.28', '.72'), inside=('.42', '.5'))
def lip2(eps, row, sign, both=False):
    """`lip` (or, with `both`, `two`) with one critical point: g = G (((u - .5)/.08)^2 +
    ((v - vc)/b)^2 - 1), an ellipse whose top is on the lip. The twin is the wall 2 cm further out."""
    VB = ['.05', '.2', '.275', '.35', '.5', '.65', '.725', '.8', '.95'] if both else ['.05', '.2', '.35', '.5', '.65', '.8']
    KU, KV = clamped([], 3), clamped(VB, 3)
    cst = lambda K, x: shape(K, lambda t: mpf(x))
    G, vc, b = F('.01'), (F('.5') if both else F('.45')), (F('.4') if both else F('.35'))
    if both:
        lo = -F('.05'); top, bot = row*eps + F('.6')*eps, lo + F('.9')*eps
        def z(t):
            if t < F('.3'): return row*eps + F('.6')*eps*min(mpf(1), t/F('.175'))
            if t < F('.7'): return top + (bot-top)*(t-F('.3'))/F('.4')
            return bot - F('.6')*eps*(t-F('.7'))/F('.3')
        zs = shape(KV, z)
    else:
        nb = len(KV)-4
        mu = Spl(KV, [mpf(0)]*(nb-5) + [F('.1'), F('.3'), F('.55'), F('.8'), mpf(1)])
        para = exact(KV, lambda v: row*eps + F('.6')*eps*v*(F('.4')-v)/F('.04'))
        zs = Spl(KV, [a - F('.05')*c for a, c in zip(para.c, mu.c)])
    zt = [(cst(KU, 1), zs)]
    gt = [(exact(KU, lambda u: G*((u-F('.5'))/F('.08'))**2), cst(KV, 1)),
          (cst(KU, 1), exact(KV, lambda v: G*((v-vc)/b)**2 - (G if sign > 0 else -G)))]
    return net([], KV, gt, zt), dict(box=('.38', '.62', '.05', '.95'), inside=('.5', '.5'))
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
    if partner.startswith('cyl'): f = lambda u, v: (lambda q: (sqrt(q[0]**2+q[1]**2)-1, q[2]))(S(u, v))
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
    # the second batch, after the first so that its line numbers stand
    for e in EPS:
        for r in ROWS:
            for sg in (1, -1): yield f"part-tan|{e}|row={r}|T=100|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, r=r, sg=sg: part(F(e), F(r), F(100), sg, True))
            for sg in (1, -1): yield f"lip-tan|{e}|row={r}|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, r=r, sg=sg: lip(F(e), F(r), sg, True))
        for sg in (1, -1): yield f"pocket|{e}|row=-0.9|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, sg=sg: pocket(F(e), F('-0.9'), sg))
        for sg in (1, -1): yield f"two|{e}|row=-0.9|{'loop' if sg > 0 else 'twin'}", e, 'cyl:-0.05:0', (lambda e=e, sg=sg: two(F(e), F('-0.9'), sg))
        for sg in (1, -1): yield f"round|{e}|row=-0.9|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, sg=sg: round_(F(e), F('-0.9'), sg))
    # the third batch
    for e in EPS:
        for r in ROWS:
            for sg in (1, -1): yield f"lip2|{e}|row={r}|{'loop' if sg > 0 else 'twin'}", e, 'cyl', (lambda e=e, r=r, sg=sg: lip2(F(e), F(r), sg))
        for sg in (1, -1): yield f"two2|{e}|row=-0.9|{'loop' if sg > 0 else 'twin'}", e, 'cyl:-0.05:0', (lambda e=e, sg=sg: lip2(F(e), F('-0.9'), sg, True))
if __name__ == '__main__':
    only = sys.argv[1:] and [int(x) for x in sys.argv[1:]]
    g = lambda x: mp.nstr(x, 5)
    with open('cases.txt' if not only else 'cases.some.txt', 'w') as out, open('truth.txt' if not only else 'truth.some.txt', 'w') as truth:
        for k, (name, es, partner, build) in enumerate(cases()):
            if only and k not in only: continue
            nt, hint = build(); c = check(nt, partner, hint)
            end = mpf(0) if partner.startswith('cyl') else mpf(1)
            if c['loop']: c['top_over_end_in_eps'] = (c['top']-end)/F(es); c['bottom_under_end'] = end-c['bottom']
            line = f"{k}\t{name}\t" + ' '.join(f"{a}={v if isinstance(v, (bool, int)) else g(v)}" for a, v in c.items())
            print(line, flush=True); truth.write(line+'\n'); truth.flush()
            assert c['loop'] is name.endswith('loop'), name
            assert c['rest'] > 0 and (c['loop'] or c['lowest'] > 0), name
            KU, KV, P, W = nt
            out.write('\t'.join([name, es, ' '.join(map(repr, KU)), ' '.join(map(repr, KV)), ' '.join(repr(x) for p in P for x in p), ' '.join(map(repr, W)), partner.split(':')[0], ' '.join(partner.split(':')[1:]) or ('-1 0' if partner == 'cyl' else '0.9 inf')])+'\n')
            out.flush()
