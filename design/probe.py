"""Throwaway probe for design/report.md. Checks, in plain f64:
1. Stretched's reading does not depend on where the stretch is centred.
2. A cylinder's wall runs into a 2:1 head with the derived departure exactly along the wall.
3. A whole ellipse as two checked halves: each derived departure equals the bearing it meets.
4. r*factor does not reproduce a written semi-axis bit for bit.
"""
import math, random

def unstretch(p, o, along, f):
    d = (p[0]-o[0], p[1]-o[1]); t = d[0]*along[0] + d[1]*along[1]
    k = t/f - t
    return (p[0] + k*along[0], p[1] + k*along[1])

def stretch(p, o, along, f):
    return unstretch(p, o, along, 1/f)

def tangent_at(tip, c, along, f, ccw=True):
    """Departure of the stretched circle about c through tip."""
    t0 = unstretch(tip, c, along, f)
    r = (t0[0]-c[0], t0[1]-c[1])
    tan = (-r[1], r[0]) if ccw else (r[1], -r[0])
    a = tan[0]*along[0] + tan[1]*along[1]
    return (tan[0] + (f-1)*a*along[0], tan[1] + (f-1)*a*along[1])

def point_at(c, along, f, r, E, o):
    perp = (-along[1], along[0])
    p0 = (c[0] + r*math.cos(E)*along[0] + r*math.sin(E)*perp[0],
          c[1] + r*math.cos(E)*along[1] + r*math.sin(E)*perp[1])
    return p0

random.seed(1)
# 1: pull back about two different origins, push forward, compare a point of the curve
worst = 0.0
for _ in range(1000):
    th = random.uniform(0, 6.28); along = (math.cos(th), math.sin(th)); f = random.uniform(0.3, 3)
    c = (random.uniform(-5, 5), random.uniform(-5, 5)); tip = (random.uniform(-5, 5), random.uniform(-5, 5))
    out = []
    for o in [(0.0, 0.0), (random.uniform(-9, 9), random.uniform(-9, 9))]:
        c0, t0 = unstretch(c, o, along, f), unstretch(tip, o, along, f)
        v = (t0[0]-c0[0], t0[1]-c0[1]); q0 = (c0[0]-v[1], c0[1]+v[0])  # a quarter turn on
        out.append(stretch(q0, o, along, f))
    worst = max(worst, math.hypot(out[0][0]-out[1][0], out[0][1]-out[1][1]))
print("1. origin independence, worst gap:", worst)

# 2: wall up x = r to (r, h); head about (0, h), factor 1/2 along y
r, h = 0.37, 1.13
print("2. head departure:", tangent_at((r, h), (0.0, h), (0.0, 1.0), 0.5), "wall bearing: (0, 1)")

# 3: whole ellipse about c, a along x: halves from (a,0) to (-a,0) and back
c, a, b = (0.2, -0.1), 3.0, 2.0
f = a/b; A = (c[0]+a, c[1]); B = (c[0]-a, c[1])
d0 = tangent_at(A, c, (1.0, 0.0), f); d1 = tangent_at(B, c, (1.0, 0.0), f)
print("3. departures at the two joints:", d0, d1, "(antiparallel: each is the other half's arrival)")

# 4
bad = sum(1 for _ in range(10000) if (lambda a, b: b*(a/b) != a)(random.uniform(1, 9), random.uniform(1, 9)))
print("4. b*(a/b) != a in", bad, "of 10000 draws")
