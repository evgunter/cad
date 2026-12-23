"""Probe for design/what-a-moved-direction-holds/round-1.md.
Exact rational arithmetic (fractions) on f64 inputs. Run: python3 -I probe.py
u = 2^-53. charge = today's rounding_charge(v.v + 1) = 16 * u * (v.v + 1).
"""
import math, random
from fractions import Fraction as F

U = 2.0 ** -53
rnd = random.Random(20261223)

def dot(a, b): return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
def norm(v): return math.sqrt(dot(v, v))
def normalize(v):
    n = norm(v); return (v[0]/n, v[1]/n, v[2]/n)
def step(v):
    k = 1.0 - 0.5 * (dot(v, v) - 1.0); return (v[0]*k, v[1]*k, v[2]*k)
def mat_vec(m, v): return tuple(dot(r, v) for r in m)
def rand_unit():
    while True:
        v = (rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(0, 1))
        if norm(v) > 1e-3: return normalize(v)
def rotation(axis, ang):
    x, y, z = axis; c, s = math.cos(ang), math.sin(ang); t = 1 - c
    return ((t*x*x + c, t*x*y - s*z, t*x*z + s*y),
            (t*x*y + s*z, t*y*y + c, t*y*z - s*x),
            (t*x*z - s*y, t*y*z + s*x, t*z*z + c))
def exact_defect(v):  # v.v - 1 exactly, in units of u
    e = sum(F(c) * F(c) for c in v) - 1
    return float(e) / U
def today(v):  # (stored, stretch) under measured(): keep within charge, else square
    n = dot(v, v)
    if abs(n - 1.0) <= 16 * U * (abs(n) + 1.0): return v, 1.0
    l = norm(v); return (v[0]/l, v[1]/l, v[2]/l), l

N = 40000
print("== 1. one rotation's image of a unit direction (N=%d)" % N)
sq = 0; raw = []; nd = []; sd = []; idem = 0
for _ in range(N):
    m = rotation(rand_unit(), rnd.uniform(0, 2*math.pi)); d = rand_unit()
    v = mat_vec(m, d)
    raw.append(abs(exact_defect(v)))
    s, k = today(v); sq += (k != 1.0)
    nv = normalize(v); nd.append(abs(exact_defect(nv))); sd.append(abs(exact_defect(step(v))))
    idem += (normalize(nv) != nv)
def stats(a): a = sorted(a); return "median %.2f  p99 %.2f  max %.2f" % (a[len(a)//2], a[int(len(a)*.99)], a[-1])
print(" |v.v-1|/u as computed : ", stats(raw))
print(" after normalize       : ", stats(nd))
print(" after one step        : ", stats(sd))
print(" today's door squares  : %.4f%% of images; keeps up to 32u+ unscaled" % (100*sq/N))
print(" normalize not bit-idempotent on a normalized vector: %.2f%%" % (100*idem/N))

print("== 2. chains of 10,000 moves, 40 chains: worst |v.v-1|/u seen along the chain")
worst = {"as computed": 0, "today": 0, "normalize": 0, "step": 0}; squarings = 0
for _ in range(40):
    d0 = rand_unit(); v = {k: d0 for k in worst}
    for i in range(10000):
        m = rotation(rand_unit(), rnd.uniform(0, 2*math.pi))
        v["as computed"] = mat_vec(m, v["as computed"])
        t, k = today(mat_vec(m, v["today"])); v["today"] = t; squarings += (k != 1.0)
        v["normalize"] = normalize(mat_vec(m, v["normalize"]))
        v["step"] = step(mat_vec(m, v["step"]))
        if i % 97 == 0 or i == 9999:
            for k in worst: worst[k] = max(worst[k], abs(exact_defect(v[k])))
for k, w in worst.items(): print(" %-12s worst %.1f u" % (k, w))
print(" today's door squared %d times in 400,000 chained moves (1 in %.0f)" % (squarings, 4e5/max(squarings,1)))
