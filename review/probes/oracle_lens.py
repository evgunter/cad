#!/usr/bin/env python3
"""A lens: what two planes aslant both hold of the spheroid, a face whose two
corners each join two edges aslant.  area/a^2 = int w(s) L(s) ds, L the
azimuth that both caps span at the sine s.  Self-check: the lens with a cap
and the lens with what that cap leaves add to the other cap."""
import importlib.util, math, random
from mpmath import mp, mpf, acos, cos, sin, sqrt, quad, pi, matrix
spec = importlib.util.spec_from_file_location("oracle", "oracle.py"); o = importlib.util.module_from_spec(spec); spec.loader.exec_module(o)

def normal(t, p):
    return (sin(t)*cos(p), sin(t)*sin(p), cos(t))
def dot(a, b): return sum(x*y for x, y in zip(a, b))
def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])

def half(t, d, s):
    st = sin(t)
    if st == 0 or s*s >= 1:
        return pi if s*cos(t) >= d else mpf(0)
    a = (d - s*cos(t))/(sqrt(1 - s*s)*st)
    return acos(max(min(a, mpf(1)), mpf(-1)))

def lens(k, c1, c2):
    (t1, p1, d1), (t2, p2, d2) = [tuple(map(mpf, c)) for c in (c1, c2)]
    k = mpf(k)
    gap = abs(p1 - p2) % (2*pi)
    if gap > pi: gap = 2*pi - gap
    def L(s):
        h1, h2 = half(t1, d1, s), half(t2, d2, s)
        m = 2*min(h1, h2)
        return max(mpf(0), min(h1 + h2 - gap, m)) + max(mpf(0), min(h1 + h2 - (2*pi - gap), m))
    # break points: the caps' extremes and the two corners
    n1, n2 = normal(t1, p1), normal(t2, p2)
    g = dot(n1, n2)
    a = (d1 - g*d2)/(1 - g*g); b = (d2 - g*d1)/(1 - g*g)
    x0 = tuple(a*u + b*v for u, v in zip(n1, n2))
    dirn = cross(n1, n2)
    c = sqrt((1 - dot(x0, x0))/dot(dirn, dirn))
    pts = {mpf(-1), mpf(1), x0[2] + c*dirn[2], x0[2] - c*dirn[2]}
    for t, d in ((t1, d1), (t2, d2)):
        be = acos(d)
        pts.add(cos(t - be)); pts.add(cos(t + be))
    # the latitudes at which the two arcs' ends pass each other are the corners'; and where the wrap term opens
    pts = sorted(pts)
    total = mpf(0)
    for lo, hi in zip(pts, pts[1:]):
        if hi - lo < mpf(10)**-40: continue
        mid = (lo + hi)/2
        if L(mid) == 0 and L(lo + (hi-lo)/7) == 0 and L(hi - (hi-lo)/7) == 0: continue
        val, err = quad(lambda s: L(s)*o.w(k, s), o.stops(k, lo, hi), error=True, maxdegree=10)
        assert err < mpf(10)**-25, (float(lo), float(hi), err)
        total += val
    return total

def main():
    rnd = random.Random(11)
    rows = []
    while len(rows) < 30:
        k = [0.01, 0.1, 0.7, 1.5, 10.0, 100.0][len(rows) % 6]
        t1, p1 = rnd.uniform(0.2, 2.9), rnd.uniform(-3, 3)
        t2, p2 = rnd.uniform(0.2, 2.9), rnd.uniform(-3, 3)
        n1 = (math.sin(t1)*math.cos(p1), math.sin(t1)*math.sin(p1), math.cos(t1))
        n2 = (math.sin(t2)*math.cos(p2), math.sin(t2)*math.sin(p2), math.cos(t2))
        gam = math.acos(sum(x*y for x, y in zip(n1, n2)))
        b1, b2 = rnd.uniform(0.3, 1.8), rnd.uniform(0.3, 1.8)
        # the circles cross, well clear of touching, and the lens is one piece
        if not (abs(b1 - b2) + 0.15 < gam < b1 + b2 - 0.15 and b1 + b2 + gam < 2*math.pi - 0.3): continue
        rows.append((k, (t1, p1, math.cos(b1)), (t2, p2, math.cos(b2))))
    # self-check on the first few
    for k, c1, c2 in rows[:6]:
        (t2, p2, d2) = c2
        other = (pi - mpf(t2), mpf(p2) + pi, -mpf(d2))
        whole = lens(k, c1, c2) + lens(k, c1, other)
        assert abs(whole/o.cap(k, c1[0], c1[2]) - 1) < mpf(10)**-24, (k, c1, c2, whole)
    print("pub const LENSES: &[(f64, [f64; 3], [f64; 3], f64, f64)] = &[ // polar, (tilt, azimuth, d) twice, area lo, hi")
    for k, c1, c2 in rows:
        lo, hi = o.bracket(lens(k, c1, c2))
        print(f"    ({k!r}, {list(c1)!r}, {list(c2)!r}, {lo!r}, {hi!r}),")
    print("];")
main()
