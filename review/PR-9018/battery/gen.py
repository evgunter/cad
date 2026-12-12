#!/usr/bin/env python3
"""Review battery: bodies of the reviewer's own design + an oracle that is not the code.
Oracle: side of a pole = winding of the loop's stereographic image (projected from a
generic point Q off the loop) about the pole's image, with the image's orientation
(shoelace); distance = exact point-to-arc distance. 40 digits."""
import sys, math, itertools, random
from mpmath import mp, mpf, sin, cos, sqrt, atan2, acos, pi, matrix
mp.dps = 40

def V(*a): return [mpf(x) for x in a]
def add(a,b): return [x+y for x,y in zip(a,b)]
def sub(a,b): return [x-y for x,y in zip(a,b)]
def mul(a,s): return [x*s for x in a]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def cross(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def norm(a): return sqrt(dot(a,a))
def unit(a): return mul(a, 1/norm(a))
Z = V(0,0,1)

def expmap(x, y):
    """Point of the unit sphere at tangent coordinates (x, y) about north."""
    r = sqrt(x*x+y*y)
    if r == 0: return V(0,0,1)
    return [sin(r)*x/r, sin(r)*y/r, cos(r)]

class Arc:
    """Unit-sphere arc: axis a, angular radius beta, reference u (param 0), traversed ta -> tb."""
    def __init__(s, a, beta, u, ta, tb):
        s.a, s.beta, s.u, s.ta, s.tb = a, beta, u, ta, tb
        s.v = cross(a, u)
    def pt(s, t):
        return add(mul(s.a, cos(s.beta)), mul(add(mul(s.u, cos(t)), mul(s.v, sin(t))), sin(s.beta)))
    def start(s): return s.pt(s.ta)
    def end(s): return s.pt(s.tb)
    def rev(s): return Arc(s.a, s.beta, s.u, s.tb, s.ta)
    def dist(s, P):
        """Geodesic distance from unit P to the arc (as a point set), and to its circle (signed)."""
        phi = atan2(norm(cross(s.a, P)), dot(s.a, P))
        dc = s.beta - phi
        lo, hi = min(s.ta, s.tb), max(s.ta, s.tb)
        tf = atan2(dot(P, s.v), dot(P, s.u))
        inspan = False
        if norm(cross(s.a, P)) > 0:
            for k in (-2,-1,0,1,2):
                if lo <= tf + 2*pi*k <= hi: inspan = True
        if hi - lo >= 2*pi: inspan = True
        ends = min(acos(max(-1,min(1,dot(P, s.pt(lo))))), acos(max(-1,min(1,dot(P, s.pt(hi))))))
        ends = min(2*mp.asin(norm(sub(P, s.pt(lo)))/2), 2*mp.asin(norm(sub(P, s.pt(hi)))/2))
        return (abs(dc) if inspan else ends), dc, inspan

def arc_from(Vp, t, beta, left, length):
    """Arc leaving unit point Vp along unit tangent t, on a circle of angular radius beta whose
    cap centre is left (or right) of travel, of arc-length `length` (radians of sphere)."""
    n = cross(Vp, t)
    s = length / sin(beta)
    if left:
        a = add(mul(Vp, cos(beta)), mul(n, sin(beta)))
        u = sub(mul(Vp, sin(beta)), mul(n, cos(beta)))
        return Arc(a, beta, u, mpf(0), s)
    a = sub(mul(Vp, cos(beta)), mul(n, sin(beta)))
    u = add(mul(Vp, sin(beta)), mul(n, cos(beta)))
    return Arc(a, beta, u, mpf(0), -s)

def great(f, t):
    ax = unit(cross(f, t))
    ang = atan2(norm(cross(f, t)), dot(f, t))
    return Arc(ax, pi/2, f, mpf(0), ang)

def tangent_at(P, ang):
    """Unit tangent at unit P pointing at angle `ang` in the frame (east-ish, north-ish) transported
    from the north pole's (x, y)."""
    e1 = unit(sub(V(1,0,0), mul(P, P[0])))
    e2 = cross(P, e1)
    return add(mul(e1, cos(ang)), mul(e2, sin(ang)))

# ---------- oracle ----------
QS = [unit(V(*q)) for q in [(1,2,0.3),(-2,1,-0.4),(0.3,-1,0.5),(-1,-1,-0.6),(1,-0.2,-0.7),(-0.4,0.9,0.8),(0.7,0.7,-0.2),(-0.9,0.1,0.3),(0.2,0.5,-0.9),(-0.3,-0.8,0.1)]]

def rot_to_south(Q):
    """Proper rotation taking Q to (0,0,-1)."""
    S = V(0,0,-1)
    ax = cross(Q, S); s = norm(ax); c = dot(Q, S)
    if s == 0: return lambda X: X
    k = unit(ax)
    def R(X):
        return add(add(mul(X, c), mul(cross(k, X), s)), mul(k, dot(k, X)*(1-c)))
    return R

def side(loop, P):
    """'L' or 'R': which side of the loop (under the outward normal) unit P lies on."""
    best = None
    coarse = [a.pt(a.ta + (a.tb-a.ta)*i/12) for a in loop for i in range(12)]
    for Q in QS:
        if norm(sub(Q, P)) < 0.3: continue
        m = min(norm(sub(Q, X)) for X in coarse)
        if best is None or m > best[0]: best = (m, Q)
    R = rot_to_south(best[1])
    img = lambda X: (lambda Y: (Y[0]/(1+Y[2]), Y[1]/(1+Y[2])))(R(X))
    p0 = img(P)
    total = mpf(0); poly = []
    for a in loop:
        f = lambda t: (lambda q: (q[0]-p0[0], q[1]-p0[1]))(img(a.pt(t)))
        def rec(t0, f0, t1, f1, depth):
            ang = atan2(f0[0]*f1[1]-f0[1]*f1[0], f0[0]*f1[0]+f0[1]*f1[1])
            if abs(ang) < 0.7 or depth > 200: return ang
            tm = (t0+t1)/2; fm = f(tm)
            return rec(t0, f0, tm, fm, depth+1) + rec(tm, fm, t1, f1, depth+1)
        n = 24
        ts = [a.ta + (a.tb-a.ta)*i/n for i in range(n+1)]
        fs = [f(t) for t in ts]
        for i in range(n):
            total += rec(ts[i], fs[i], ts[i+1], fs[i+1], 0)
            poly.append((fs[i][0], fs[i][1]))
    w = int(round(float(total/(2*pi))))
    assert abs(float(total/(2*pi)) - w) < 1e-6, total
    area = sum(poly[i][0]*poly[(i+1)%len(poly)][1]-poly[(i+1)%len(poly)][0]*poly[i][1] for i in range(len(poly)))
    ccw = area > 0
    assert w in ((0,1) if ccw else (0,-1)), (w, ccw)
    left = (w == 1) if ccw else (w == 0)
    return 'L' if left else 'R'

def oracle(loop, R, eps, K=10):
    """Per pole: (distance to loop in eps, side, allowed readings)."""
    out = []
    for P in (Z, V(0,0,-1)):
        d = min(a.dist(P)[0] for a in loop) * R / eps
        s = side(loop, P) if d > 1e-6 else '?'
        reading = {'R': 'P', 'L': 'N', '?': '-'}[s]
        if d < 0.9: allowed = {'-'}
        elif d < 11: allowed = {'-', reading}
        else: allowed = {reading}
        edge = (0.9 < d < 1.1) or (9 < d < 11)
        out.append((float(d), s, allowed))
    return out

def combine(rn, rs):
    if rn == '-' and rs == '-': return 'Unencoded'
    if rn == '-': return 'Encoded(%s)' % {'P':'Positive','N':'Negative'}[rs]
    if rs == '-': return 'Encoded(%s)' % {'P':'Positive','N':'Negative'}[rn]
    return 'Unencoded' if rn != rs else 'Encoded(%s)' % {'P':'Positive','N':'Negative'}[rn]

def fmt(x): return repr(float(x))

def emit(idd, loops, R, c, eps):
    """Spec line + oracle line. loops: list of lists of Arc on the unit sphere."""
    ls = []
    for lp in loops:
        es = []
        for a in lp:
            C = add(c, mul(a.a, cos(a.beta)*R))
            vals = C + a.a + [sin(a.beta)*R] + a.u + [a.ta, a.tb]
            es.append(' '.join(fmt(x) for x in vals))
        ls.append(' , '.join(es))
    spec = '%s | %r 10 | %s %s | %s' % (idd, eps, ' '.join(fmt(x) for x in c), fmt(R), ' ; '.join(ls))
    if len(loops) == 1:
        o = oracle(loops[0], R, eps)
        allowed = sorted({combine(a, b) for a in o[0][2] for b in o[1][2]})
        orc = '%s # %.4g %s # %.4g %s # %s' % (idd, o[0][0], o[0][1], o[1][0], o[1][1], ' / '.join(allowed))
    else:
        orc = '%s # holes' % idd
    return spec, orc

def closed(loop, tol=1e-25):
    for i, a in enumerate(loop):
        assert norm(sub(a.end(), loop[(i+1)%len(loop)].start())) < tol, (i, norm(sub(a.end(), loop[(i+1)%len(loop)].start())))

# ---------- families ----------
def fam_corner(e, kinds, ax, ay, turn=1.75):
    """A three-sided face with a corner V at tangent coords (ax, ay)*e from north: arc A arrives
    heading +x, arc B leaves turned left by `turn`; closed by a great arc."""
    Vp = expmap(ax*e, ay*e)
    def mk(kind, t, length):
        beta = {'G': pi/2, 'L': mpf('0.35'), 'R': mpf('0.35'), 'l': mpf('0.02'), 'r': mpf('0.02')}[kind]
        return arc_from(Vp, t, beta, kind in 'GLl', length)
    tA = tangent_at(Vp, mpf(0)); tB = tangent_at(Vp, mpf(turn))
    lenA = mpf('0.6') if kinds[0] in 'GLR' else mpf('0.05')
    lenB = mpf('0.5') if kinds[1] in 'GLR' else mpf('0.04')
    # A: leave V along -tA, then reverse so it arrives along +tA.
    A = mk({'L':'R','R':'L','l':'r','r':'l','G':'G'}[kinds[0]], mul(tA, -1), lenA).rev()
    B = mk(kinds[1], tB, lenB)
    C = great(B.end(), A.start())
    return [A, B, C]

def fam_split_cap(e, beta, d, m, big_first):
    """A cap of angular radius beta whose rim passes d*e from north (d>0: north inside), the rim
    split at two vertices: one m*e along the rim from north's foot, the other 2 rad on."""
    alpha = beta - d*e
    a = V(sin(alpha), 0, cos(alpha))
    u = V(-cos(alpha), 0, sin(alpha))  # param 0 at north's foot
    t1 = m*e/sin(beta); t2 = t1 + 2
    A = Arc(a, beta, u, t1, t2); B = Arc(a, beta, u, t2, t1 + 2*pi)
    return [A, B]

def fam_lune(e, ax, ay, width=mpf(1)):
    """A lune between two great half circles through a vertex at (ax, ay)*e from north and its antipode."""
    Vp = expmap(ax*e, ay*e); Wp = mul(Vp, -1)
    t1 = tangent_at(Vp, mpf('0.3')); t2 = tangent_at(Vp, mpf('0.3') + width)
    A = arc_from(Vp, t1, pi/2, True, pi)          # V -> W
    B = arc_from(Vp, t2, pi/2, True, pi).rev()    # W -> V
    return [A, B]

def circ_through(c_xy, r, e):
    """Small circle about the tangent point c_xy*e of angular radius r*e."""
    a = expmap(c_xy[0]*e, c_xy[1]*e)
    u = unit(sub(expmap((c_xy[0]+1)*e, c_xy[1]*e), mul(a, dot(a, expmap((c_xy[0]+1)*e, c_xy[1]*e)))))
    return a, r*e, u

def param(a, u, X):
    v = cross(a, u)
    return atan2(dot(X, v), dot(X, u))

def fam_bulb(e, s, gap_deg, c1x=-1, r1=9, c2x=2, wdeg=35, long=False):
    """A bulb about north: arc A1 of circle 1 (radius r1*s about (c1x*s, 0)), the whole circle less a
    gap of half-angle gap_deg facing +x; arcs of circle 2 (about (c2x*s, 0)) from the gap's ends to
    W± at ±wdeg; radial great legs out to colatitude 1; closed far away."""
    a1, b1, u1 = circ_through((c1x*s, 0), r1*s, e)
    g = mpf(gap_deg)*pi/180
    A1 = Arc(a1, b1, u1, 2*pi - g, g)  # from V- (param -g) clockwise ... traversed decreasing
    Vp, Vm = A1.pt(g), A1.pt(-g)
    A1 = Arc(a1, b1, u1, 2*pi - g, g)   # starts at V-, ends at V+, the long way (decreasing param)
    a2 = expmap(c2x*s*e, 0)
    b2 = atan2(norm(cross(a2, Vp)), dot(a2, Vp))
    u2 = unit(sub(expmap((c2x*s+1)*e, 0), mul(a2, dot(a2, expmap((c2x*s+1)*e, 0)))))
    w = mpf(wdeg)*pi/180
    tp = param(a2, u2, Vp)
    Bp = Arc(a2, b2, u2, tp, w)        # V+ -> W+ (decreasing param)
    Bm = Arc(a2, b2, u2, -w, -tp)      # W- -> V- (decreasing param)
    Wp, Wm = Bp.end(), Bm.start()
    def far(W):
        d = unit(sub(W, mul(Z, dot(W, Z))))
        return add(mul(Z, cos(1)), mul(d, sin(1)))
    Fp, Fm = far(Wp), far(Wm)
    close = great(Fp, Fm)
    if long: close = Arc(close.a, close.beta, close.u, mpf(0), close.tb - 2*pi)
    return [A1, Bp, great(Wp, Fp), close, great(Fm, Wm), Bm]

def rev_loop(loop): return [a.rev() for a in reversed(loop)]

GRID = [0, 0.6, -0.6, 3, -3, 7, -7, 14, -14, 40, -40, 1000, -1000]

def bodies(R, eps, which):
    e = mpf(eps)/mpf(R)
    if 'corner' in which:
        for kinds in ('GG', 'LG', 'rL', 'll', 'Rr'):
            for ax in GRID:
                for ay in GRID:
                    lp = fam_corner(e, kinds, ax, ay)
                    yield 'corner-%s-%g-%g-f' % (kinds, ax, ay), [lp]
                    yield 'corner-%s-%g-%g-r' % (kinds, ax, ay), [rev_loop(lp)]
    if 'cap' in which:
        for beta in ('0.003', '0.4', '1.3', '1.5707963267948966'):
            for d in (0, 0.6, -0.6, 3, -3, 7, -7, 14, -14, 60, -60):
                for m in (0, 0.6, -0.6, 3, -3, 7, -7, 14, -14, 60, -60, 10000, -10000):
                    if abs(m*e/sin(mpf(beta))) > 1: continue
                    lp = fam_split_cap(e, mpf(beta), d, m, True)
                    yield 'cap-%s-%g-%g-f' % (beta, d, m), [lp]
                    yield 'cap-%s-%g-%g-r' % (beta, d, m), [rev_loop(lp)]
    if 'lune' in which:
        for ax in GRID:
            for ay in GRID:
                lp = fam_lune(e, ax, ay)
                yield 'lune-%g-%g-f' % (ax, ay), [lp]
                yield 'lune-%g-%g-r' % (ax, ay), [rev_loop(lp)]
    if 'bulb' in which:
        for s in ('0.4', '0.6', '0.8', '1.0', '1.2', '1.5', '3'):
            for gap in (40, 60, 70, 77, 85, 100):
                for c1x in (-1, -3, 0.5):
                    lp = fam_bulb(e, mpf(s), gap, c1x=c1x)
                    yield 'bulb-%s-%d-%g-f' % (s, gap, c1x), [lp]
                    yield 'bulb-%s-%d-%g-r' % (s, gap, c1x), [rev_loop(lp)]

def bodies2(R, eps, which):
    e = mpf(eps)/mpf(R)
    if 'tiny' in which:
        for r in ('0.5', '2', '5', '9', '12', '30', '1e6'):
            for tilt in (0, 1e-3, 0.3):   # the axis off the pole by tilt*r*e: 0 = the pole on the axis
                b = mpf(r)*e; al = mpf(tilt)*b
                a = V(sin(al), 0, cos(al)); u = V(cos(al), 0, -sin(al))
                for nm, cuts in (('1', [0, 2*pi]), ('2', [0, 2, 2*pi]), ('3', [0, 2, 4, 2*pi]), ('2h', [mpf('0.3'), mpf('0.3')+pi, mpf('0.3')+2*pi])):
                    lp = [Arc(a, b, u, cuts[i], cuts[i+1]) for i in range(len(cuts)-1)]
                    yield 'tiny-%s-%g-%s-f' % (r, tilt, nm), [lp]
                    yield 'tiny-%s-%g-%s-r' % (r, tilt, nm), [rev_loop(lp)]
    if 'bulb2' in which:
        for s in ('0.8', '1.0', '1.1', '1.2', '1.24', '1.5'):
            for gap in (60, 70, 77, 85):
                for (c1x, r1) in ((-1, 9), (-3, 9), (-5, 14), (-11, 20), (-31, 40), (-91, 100)):
                    for sc in (1, 1.0/abs(r1+c1x)*8):
                        lp = fam_bulb(e, mpf(s)*sc, gap, c1x=c1x, r1=r1, long=True, c2x=2)
                        yield 'bulb2-%s-%d-%g-%g-%.3g-f' % (s, gap, c1x, r1, sc), [lp]
                        yield 'bulb2-%s-%d-%g-%g-%.3g-r' % (s, gap, c1x, r1, sc), [rev_loop(lp)]

if __name__ == '__main__':
    R = float(sys.argv[1]); eps = float(sys.argv[2]); which = sys.argv[3].split(','); out = sys.argv[4]
    c = V(*[float(x) for x in sys.argv[5].split(',')]) if len(sys.argv) > 5 else V(0,0,0)
    with open(out + '.spec', 'w') as fs, open(out + '.oracle', 'w') as fo:
        for idd, loops in itertools.chain(bodies(R, eps, which), bodies2(R, eps, which)):
            for lp in loops: closed(lp)
            try:
                spec, orc = emit(idd, loops, R, c, eps)
            except AssertionError as ex:
                print('skip', idd, str(ex)[:60]); continue
            fs.write(spec + '\n'); fo.write(orc + '\n')
