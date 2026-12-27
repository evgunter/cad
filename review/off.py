#!/usr/bin/env python3
"""A plane section off its spheroid by part of the band. The truth is the face
bounded by the carrier's RADIAL image on the sphere, as `Stretch::slack` says:
area = loop integral of (W(1) - W(s)) dphi there, for a face without the south pole."""
import sys, random
from mpmath import mp, mpf, sqrt, asin, asinh, quad, pi, cos, sin, acos, linspace
from oracle import basis, dot, cross, mul, add, unit
mp.dps = 30
feet = len(sys.argv) > 3
R = random.Random(int(sys.argv[1])); done = 0
while done < int(sys.argv[2]):
    k = mpf(R.choice([1.0, 1.5, 10.0, 100.0, 0.1, 0.01])); t = mpf(R.uniform(.02, 3)); d = mpf(R.uniform(-.9, .995))
    if R.random() < .3: d = cos(t) + mpf(R.choice([1e-3, -1e-3, 1e-5, 0]))
    if t + acos(d) > pi - .05: continue
    n = (sin(t), mpf(0), cos(t)); e, f = basis(n); r = sqrt(1 - d*d); D = 10**R.uniform(-10.3, -9.2) * min(1, float(k)*4)
    g = lambda: mpf(R.uniform(-D, D)); c = add(mul(n, d), (g(), g(), g()/k)); p = mul(e, r*(1+g())); q = mul(f, r*(1+g()))
    e2 = 1 - k*k; E = sqrt(abs(e2)); w = lambda s: sqrt(k*k + e2*s*s)
    W = (lambda s: s) if k == 1 else (lambda s: (s*w(s) + k*k/E*(asinh if e2 > 0 else asin)(E*s/k))/2)
    M = W(mpf(1))
    def rate(u, which):
        x = add(c, mul(p, cos(u)), mul(q, sin(u))); y = add(mul(p, -sin(u)), mul(q, cos(u))); l = sqrt(dot(x, x))
        s = x[2]/l
        if feet:  # README [geom-brep.face-anchored.strip]: the spheroid's nearest point, and the strip to it
            m = (x[0], x[1], x[2]/k**2); g_ = dot(x, m); v = (dot(x, x) - 1)/2/g_; v = v*(1 + v*dot(m, m)/2/g_)
            s = x[2] - v*m[2]; strip = dot(x, cross(mul(m, v), y)) if which else 0
        else: strip = 0
        h = (x[0]*y[1] - x[1]*y[0])/(x[0]**2 + x[1]**2)
        return (M - W(s) if which == 0 else 1 - s)*h + strip
    # places where s = 0 or nearest a pole
    cuts = sorted(set([mpf(0), 2*pi] + [j*pi/8 for j in range(1, 16)] + [pi/2 + z for z in (-1e-1, -1e-2, -1e-3, -1e-4, -1e-5, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1)]))
    A = r*sqrt(1 - n[2]**2)
    if A > abs(n[2]*d):
        for z in (asin(-n[2]*d/A), pi - asin(-n[2]*d/A)):
            for j in (-.1, -.01, 0, .01, .1): cuts.append((z + j) % (2*pi))
    cuts = sorted(cuts); vals = []
    for which in (0, 1):
        v, err = quad(lambda u: rate(u, which), cuts, error=True, maxdegree=7); vals.append(v)
        if err > 1e-16: break
    if err > 1e-16: continue
    G = lambda x: " ".join(repr(float(y)) for y in x); K = lambda x: (x[0], x[1], k*x[2])
    print(f"case off-{sys.argv[1]}-{done} {float(k)!r} 1.0 {float(D):.1e}\nframe 0.0 0.0 0.0 0.0 0.0 1.0 1.0 0.0 0.0")
    print("want", repr(float(vals[0])), repr(float(k*vals[1])), repr(float(vals[1])))
    if n[2] > d: print("held", G((0, 0, k)))
    print("loop\nedge", G(K(c)), G(K(p)), G(K(q)), G((mpf(0), 2*pi)), "\nend", flush=True); done += 1
