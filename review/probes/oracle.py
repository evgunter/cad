"""The rates of a spheroid face, by formulas that read no kernel code, to 40 digits.

A face is {y on the unit sphere : y.n_i >= d_i}, stretched by kappa along z, scaled by a,
turned by R = Rz(beta) Ry(alpha) and moved to c.  A plane's number p moves the area by
  a^2 * int_edge w(s) (y.n' - d') dt,      w = sqrt(kappa^2 + (1-kappa^2) s^2), s = y.z
and the flux by the same of a^2 (c_local . D y + a kappa), D = diag(kappa, kappa, 1).
The other numbers move no boundary, and their rates are surface integrals, by Stokes.
"""
import sys, math
from mpmath import mp, mpf, sin, cos, sqrt, atan2, pi, asinh, asin
mp.dps = 40
from numpy.polynomial.legendre import leggauss

def gl(n):
    xs, _ = leggauss(n)
    out = []
    for x in xs:
        x = mpf(float(x))
        for _ in range(4):
            p0, p1 = mpf(1), x
            for k in range(2, n + 1):
                p0, p1 = p1, ((2*k-1)*x*p1 - (k-1)*p0)/k
            dp = n*(x*p1 - p0)/(x*x - 1)
            x -= p1/dp
        out.append((x, 2/((1 - x*x)*dp*dp)))
    return out
G = gl(16)

def quad(f, a, b, tol=mpf(10)**-24, depth=0, whole=None):
    def one(a, b):
        m, h = (a+b)/2, (b-a)/2
        tot = None
        for x, w in G:
            v = f(m + h*x)
            tot = [w*h*q for q in v] if tot is None else [t + w*h*q for t, q in zip(tot, v)]
        return tot
    if whole is None: whole = one(a, b)
    m = (a+b)/2
    l, r = one(a, m), one(m, b)
    s = [x+y for x, y in zip(l, r)]
    if depth > 60 or all(abs(x-y) <= tol*(1+abs(x)) for x, y in zip(s, whole)):
        return s
    return [x+y for x, y in zip(quad(f, a, m, tol, depth+1, l), quad(f, m, b, tol, depth+1, r))]

def dot(a, b): return sum(x*y for x, y in zip(a, b))
def cross(a, b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def add(*v): return [sum(x) for x in zip(*v)]
def mul(a, s): return [x*s for x in a]

def axes(l, u):
    sl, cl, su, cu = sin(l), cos(l), sin(u), cos(u)
    n = [sl*cu, sl*su, cl]
    lev = [-su, cu, mpf(0)]
    return n, lev, cross(n, lev), [cl*cu, cl*su, -sl], [-sl*su, sl*cu, mpf(0)]

def corner(p, q):
    (m, dp), (n, dq) = p, q
    c = dot(m, n); less = 1 - c*c
    foot = add(mul(m, (dp-dq*c)/less), mul(n, (dq-dp*c)/less))
    return add(foot, mul(cross(m, n), sqrt((1-dot(foot, foot))/less)))

def gradient(loops, P):
    """Value and gradient of (area, flux): ([A, F], [[dA..], [dF..]])."""
    P = [mpf(x) for x in P]
    a, k, c, al, be = P[0], P[1], P[2:5], P[5], P[6]
    sa, ca, sb, cb = sin(al), cos(al), sin(be), cos(be)
    R = [[cb*ca, sb*ca, -sa], [-sb, cb, mpf(0)], [cb*sa, sb*sa, ca]]          # columns ex, ey, ez
    Ra = [[-cb*sa, -sb*sa, -ca], [mpf(0)]*3, [cb*ca, sb*ca, -sa]]
    Rb = [[-sb*ca, cb*ca, mpf(0)], [-cb, -sb, mpf(0)], [-sb*sa, cb*sa, mpf(0)]]
    N = (len(P)-8)//3
    pl = []
    for i in range(N):
        n, l, u, nl, nu = axes(P[8+3*i], P[9+3*i])
        pl.append((n, l, u, nl, nu, P[10+3*i]))
    e2 = 1-k*k
    w = lambda s: sqrt(k*k+e2*s*s)
    e = sqrt(abs(e2))
    def VL(s):
        if e2 == 0: return s, s - s**3/3
        L = (asinh(e*s/k) if e2 > 0 else asin(e*s/k))/e
        V = (s*w(s)+k*k*L)/2
        return V, k*(L - (V-k*k*L)/e2)
    M, Mk = VL(mpf(1))
    # An axis q for the solid angle, whose antipode is well off every edge.
    arcs = []; b = 0
    for nn in loops:
        for i in range(nn):
            n, l, u, *_ , d = pl[b+i]
            if nn == 1: t0, t1 = mpf(0), 2*pi
            else:
                pq = lambda i: (pl[b+i % nn][0], pl[b+i % nn][5])
                x, y = corner(pq(i-1), pq(i)), corner(pq(i), pq(i+1))
                t0, t1 = atan2(dot(x, u), dot(x, l)), atan2(dot(y, u), dot(y, l))
                if t1 < t0: t1 += 2*pi
            arcs.append((b+i, t0, t1))
        b += nn
    pts = []
    for i, t0, t1 in arcs:
        n, l, u, *_, d = pl[i]; r = sqrt(1-d*d)
        for j in range(17):
            t = t0+(t1-t0)*j/16
            pts.append([float(x) for x in add(mul(n, d), mul(l, r*cos(t)), mul(u, r*sin(t)))])
    best = None
    for h in range(200):
        z = 1-(2*h+1)/200; ph = h*2.399963
        q = (math.sqrt(1-z*z)*math.cos(ph), math.sqrt(1-z*z)*math.sin(ph), z)
        g = min(1+sum(x*y for x, y in zip(q, p)) for p in pts)
        if best is None or g > best[0]: best = (g, q)
    q = [mpf(x) for x in best[1]]; q = mul(q, 1/sqrt(dot(q, q)))
    anti = all(dot(mul(q, -1), p[0]) >= p[5] for p in pl)
    cl = [dot(c, R[j]) for j in range(3)]
    D = [k, k, mpf(1)]
    cD = [x*y for x, y in zip(cl, D)]
    surf = [mpf(0)]*6          # omega, VA x3, int w - M, int w_k - Mk
    G2 = [[mpf(0)]*len(P) for _ in range(2)]
    for i, t0, t1 in arcs:
        n, l, u, nl, nu, d = pl[i]; r = sqrt(1-d*d)
        def f(t):
            st, ct = sin(t), cos(t)
            y = add(mul(n, d), mul(l, r*ct), mul(u, r*st))
            dy = add(mul(l, -r*st), mul(u, r*ct))
            yy = cross(y, dy)
            s = y[2]; ro = y[0]**2+y[1]**2
            V, Vk = VL(s)
            om = dot(yy, q)/(1+dot(y, q))
            ww = w(s); fl = dot(cD, y)+a*k
            g = [dot(y, nl), dot(y, nu), mpf(-1)]
            return [om, yy[0]/2, yy[1]/2, yy[2]/2, -(V-M*s)/ro*yy[2], -(Vk-Mk*s)/ro*yy[2]] + \
                   [ww*x for x in g] + [fl*x for x in g]
        v = quad(f, t0, t1)
        surf = [x+y for x, y in zip(surf, v[:6])]
        for j in range(3):
            G2[0][8+3*i+j] += a*a*v[6+j]
            G2[1][8+3*i+j] += a*a*v[9+j]
    om = surf[0] + (4*pi if anti else 0)
    VA = surf[1:4]
    area = surf[4]+M*om; areak = surf[5]+Mk*om
    DV = [x*y for x, y in zip(D, VA)]
    A = a*a*area; F = a*a*(dot(cl, DV)+a*k*om)
    G2[0][0] = 2*A/a; G2[0][1] = a*a*areak
    G2[1][0] = 2*a*dot(cl, DV)+3*a*a*k*om
    G2[1][1] = a*a*(cl[0]*VA[0]+cl[1]*VA[1]+a*om)
    for j in range(3):
        G2[1][2+j] = a*a*sum(R[m][j]*DV[m] for m in range(3))
    G2[1][5] = a*a*sum(dot(c, Ra[m])*DV[m] for m in range(3))
    G2[1][6] = a*a*sum(dot(c, Rb[m])*DV[m] for m in range(3))
    return [A, F], G2, om
