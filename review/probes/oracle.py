#!/usr/bin/env python3
"""Reviewer's oracle: the area of what a plane cuts from a spheroid, read
off no edge.  Unit sphere, plane {x.n >= d}, n leaning `tilt` from the pole.
area/a^2 = int w(s) L(s) ds, L the azimuth the cap spans at the sine s.
Cross-checked below against (i) the pole cap's closed form, (ii) a 2-D
integral in the cap's own polar coordinates, which uses no L(s)."""
import sys, math, random
from mpmath import mp, mpf, acos, asin, asinh, cos, sin, sqrt, pi, quad, nstr

mp.dps = 50

def w(k, s):
    return sqrt(k*k + (1 - k*k)*s*s)

def W(k, s):
    e2 = 1 - k*k
    if e2 == 0:
        return s
    e = sqrt(abs(e2))
    t = asinh(e*s/k) if e2 > 0 else asin(e*s/k)
    return (s*w(k, s) + k*k/e*t)/2

def stops(k, lo, hi):
    """Break points: geometric toward both ends, toward the poles, and for a
    flat spheroid toward the equator, where w turns over a width of k."""
    pts = {lo, hi}
    for j in range(1, 40):
        f = mpf(2)**(-2*j)
        pts.add(lo + (hi - lo)*f); pts.add(hi - (hi - lo)*f)
    pts.add((lo + hi)/2)
    for j in range(-30, 12):
        f = mpf(2)**j
        cs = []
        if k < 1: cs.append(f*k)
        if k > 1: cs.append(1 - f/(2*k*k))
        for c in cs:
            for sg in (-1, 1):
                x = sg*c
                if lo < x < hi: pts.add(x)
    if lo < 0 < hi: pts.add(mpf(0))
    return sorted(pts)

def cap(k, tilt, d):
    """Area on the spheroid (a=1, c=k) of the image of {x.n >= d}."""
    k, tilt, d = mpf(k), mpf(tilt), mpf(d)
    if tilt == 0:
        return 2*pi*(W(k, 1) - W(k, d))
    beta = acos(d)
    total = mpf(0)
    hi = cos(tilt - beta) if beta < tilt else None
    lo = cos(tilt + beta) if tilt + beta < pi else None
    top = cos(tilt - beta)
    bot = cos(tilt + beta)
    if beta > tilt:            # holds the north pole
        total += 2*pi*(W(k, 1) - W(k, top))
    if tilt + beta > pi:       # holds the south pole
        total += 2*pi*(W(k, bot) - W(k, -1))
    ct, st = cos(tilt), sin(tilt)
    def f(s):
        a = (d - s*ct)/(sqrt(1 - s*s)*st)
        a = max(min(a, mpf(1)), mpf(-1))
        return 2*acos(a)*w(k, s)
    val, err = quad(f, stops(k, bot, top), error=True, maxdegree=10)
    assert err < mpf(10)**-34, (k, tilt, d, err)
    return total + val

def whole(k):
    return 4*pi*W(mpf(k), 1)

def cap2d(k, tilt, d):
    """The same by a double integral over the cap's own polar angles."""
    k, tilt, d = mpf(k), mpf(tilt), mpf(d)
    beta = acos(d)
    ct, st = cos(tilt), sin(tilt)
    def f(al, be):
        s = cos(al)*ct + sin(al)*cos(be)*st
        return w(k, s)*sin(al)
    return quad(f, [0, beta/2, beta], [0, pi/2, pi, 3*pi/2, 2*pi], maxdegree=8)

def bracket(x):
    f = float(x)
    lo = f if mpf(f) <= x else math.nextafter(f, -math.inf)
    hi = f if mpf(f) >= x else math.nextafter(f, math.inf)
    return lo, hi

def selfcheck():
    old = mp.dps
    for k in (1.5, 0.3):
        for tilt, d in ((0.7, 0.3), (1.2, -0.4), (2.5, 0.1)):
            a, b = cap(k, tilt, d), None
            mp.dps = 20
            b = cap2d(k, tilt, d)
            mp.dps = old
            assert abs(a - b) < mpf(10)**-12, (k, tilt, d, a, b)
    # the author's table
    for k, tilt, d, want in ((1.5,0.7,0.3,5.813878792557767),(100.0,0.8,0.717,128.10449684730304),
                             (0.01,1.5,0.6,0.9003474515131197),(10.0,0.3,0.95,1.1001509516467338)):
        assert abs(cap(k,tilt,d)/want - 1) < 1e-15, (k,tilt,d)
    # a cap and its complement
    for k in (0.01, 100.0):
        a = cap(k, 0.9, 0.2) + cap(k, pi - mpf(0.9), -0.2)
        # the complement's normal is -n: tilt pi - 0.9 leaning the other way; same area by symmetry in azimuth
        assert abs(a/whole(k) - 1) < mpf(10)**-30, (k, a, whole(k))
    print("selfcheck ok", file=sys.stderr)

def rows():
    rnd = random.Random(20261227)
    out = []
    ratios = [0.01, 0.02, 0.1, 0.5, 0.9, 1.0, 1.1, 2.0, 10.0, 50.0, 100.0]
    # random caps
    for i in range(60):
        k = rnd.choice(ratios) if i % 3 else math.exp(rnd.uniform(math.log(0.01), math.log(100)))
        tilt = rnd.uniform(0.02, math.pi - 0.02)
        d = rnd.uniform(-0.97, 0.97)
        out.append(("rand", k, tilt, d))
    for k in (0.01, 0.1, 1.5, 10.0, 100.0):
        # rim through or near a pole
        for tilt in (0.4, 1.3):
            for off in (0.0, 1e-12, -1e-12, 1e-7, -1e-7, 1e-3, -1e-3):
                out.append(("pole", k, tilt, math.cos(tilt) + off))
        # nearly a parallel
        for tilt in (1e-7, 1e-5, 1e-3, 3e-2):
            for d in (-0.6, 0.0, 0.4, 0.99):
                out.append(("parallel", k, tilt, d))
        # nearly a meridian (a great circle through both poles)
        for tilt, d in ((math.pi/2, 1e-6), (math.pi/2 - 1e-6, 0.0), (math.pi/2 + 1e-5, 1e-5),
                        (math.pi/2 - 1e-3, 2e-3), (math.pi/2, 0.3), (math.pi/2, -0.3)):
            out.append(("meridian", k, tilt, d))
        # small beside the spheroid
        for tilt in (0.0003, 0.6, math.pi/2, 2.9):
            for small in (1e-3, 1e-5, 1e-7):
                out.append(("small", k, tilt, 1 - small))
        # nearly the whole spheroid
        for tilt in (0.6, math.pi/2, 2.9):
            for small in (1e-3, 1e-6):
                out.append(("most", k, tilt, -(1 - small)))
    return out

def main():
    selfcheck()
    print("// generated by review/probes/oracle.py: (kind, polar, tilt, d, area lo, area hi, whole lo, whole hi)")
    print("pub const ROWS: &[(&str, f64, f64, f64, f64, f64, f64, f64)] = &[")
    for kind, k, tilt, d in rows():
        a = cap(k, tilt, d)
        lo, hi = bracket(a)
        wl, wh = bracket(whole(k))
        print(f"    ({kind!r}, {k!r}, {tilt!r}, {d!r}, {lo!r}, {hi!r}, {wl!r}, {wh!r}),".replace("'", '"'))
    print("];")

if __name__ == "__main__":
    main()
