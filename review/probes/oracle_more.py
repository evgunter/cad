#!/usr/bin/env python3
"""Holes and wedges.  A hole: the cap (tilt, d) less the cap (tilt2, d2)
inside it.  A wedge: from the north pole down to the plane between two
azimuths, by an integral over the azimuth of W(1) - W(foot)."""
import importlib.util, math, random
from mpmath import mp, mpf, acos, atan2, cos, sin, sqrt, quad, pi
spec = importlib.util.spec_from_file_location("oracle", "oracle.py"); o = importlib.util.module_from_spec(spec); spec.loader.exec_module(o)

def wedge(k, tilt, d, u0, u1):
    k, tilt, d, u0, u1 = map(mpf, (k, tilt, d, u0, u1))
    def foot(phi):
        a, b = cos(tilt), sin(tilt)*cos(phi)
        return cos(atan2(b, a) + acos(d/sqrt(a*a + b*b)))
    pts = {u0, u1}
    n = 64
    for i in range(1, n): pts.add(u0 + (u1 - u0)*i/n)
    if k < 1 and abs(d) < sin(tilt):
        t = acos(d/sin(tilt))
        for side in (-1, 1):
            for j in range(-30, 6):
                for sg in (-1, 1):
                    x = side*t + sg*k*mpf(2)**j
                    if u0 < x < u1: pts.add(x)
            if u0 < side*t < u1: pts.add(side*t)
    top = o.W(k, mpf(1))
    val, err = quad(lambda phi: top - o.W(k, foot(phi)), sorted(pts), error=True, maxdegree=10)
    assert err < mpf(10)**-30, err
    sph = quad(lambda phi: 1 - foot(phi), sorted(pts))
    return val, sph

def main():
    rnd = random.Random(7)
    ratios = [0.01, 0.1, 0.7, 1.5, 10.0, 100.0]
    # self-check: the wedge over the whole turn is the cap
    for k in (0.1, 1.5, 100.0):
        a, _ = wedge(k, 0.5, 0.2, -pi, pi)
        assert abs(a/o.cap(k, 0.5, 0.2) - 1) < mpf(10)**-28, (k, a)
    print("pub const HOLES: &[(f64, f64, f64, f64, f64, f64, f64)] = &[ // polar, tilt, d, tilt2, d2, area lo, area hi")
    for i in range(36):
        k = ratios[i % 6]
        tilt = rnd.uniform(0.05, 3.0)
        d = rnd.uniform(-0.9, 0.6)
        b1 = math.acos(d)
        b2 = rnd.uniform(0.05, 0.6)*b1
        tilt2 = tilt + rnd.uniform(-0.9, 0.9)*(b1 - b2)
        if not (0.0 < tilt2 < math.pi): tilt2 = tilt
        d2 = math.cos(b2)
        lo, hi = o.bracket(o.cap(k, tilt, d) - o.cap(k, tilt2, d2))
        print(f"    ({k!r}, {tilt!r}, {d!r}, {tilt2!r}, {d2!r}, {lo!r}, {hi!r}),")
    print("];")
    print("pub const WEDGES: &[(f64, f64, f64, f64, f64, f64, f64, f64)] = &[ // polar, tilt, d, u0, u1, area lo, area hi, sphere's")
    for i in range(30):
        k = ratios[i % 6]
        tilt = rnd.uniform(0.05, 1.4)
        d = rnd.uniform(-0.5, 0.95)*math.cos(tilt)
        u0 = rnd.uniform(-3.0, 2.0)
        u1 = u0 + rnd.uniform(0.2, min(3.0, 3.1 - u0))
        a, sph = wedge(k, tilt, d, u0, u1)
        lo, hi = o.bracket(a)
        print(f"    ({k!r}, {tilt!r}, {d!r}, {u0!r}, {u1!r}, {lo!r}, {hi!r}, {float(sph)!r}),")
    print("];")
main()
