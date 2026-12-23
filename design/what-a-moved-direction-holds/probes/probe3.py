"""Section 3 of the probe; run: python3 -I probe3.py"""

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


def stats(a): a = sorted(a); return 'median %.2f  p99 %.2f  max %.2f' % (a[len(a)//2], a[int(len(a)*.99)], a[-1])

print("== 3. a moved line's point at parameter t against the exact image M(o + t d) + b")
print("   at the moves where today's door squares (found along chains under today's rule);")
print("   distance in units of u*(|o'| + |t|): total, and its part along the line")
def exact_point(m, b, o, d, t):
    p = [F(o[i]) + F(t) * F(d[i]) for i in range(3)]
    return [sum(F(m[i][j]) * p[j] for j in range(3)) + F(b[i]) for i in range(3)]
names = ["today: squared, t*stretch", "squared, t kept", "kept as computed, t kept"]
res = {k: [] for k in names}; along = {k: [] for k in names}; stretch = []; moves = 0
d = rand_unit()
while len(stretch) < 400:
    moves += 1
    m = rotation(rand_unit(), rnd.uniform(0, 2*math.pi))
    v = mat_vec(m, d); s, k = today(v)
    if k != 1.0:
        stretch.append(abs(k - 1.0) / U)
        o = tuple(rnd.uniform(-500, 500) for _ in range(3)); b = tuple(rnd.uniform(-100, 100) for _ in range(3))
        t = rnd.uniform(-1000, 1000)
        o2 = tuple(dot(m[i], o) + b[i] for i in range(3))
        q = exact_point(m, b, o, d, t); scale = U * (norm(o2) + abs(t))
        for name, (dd, tt) in zip(names, [(s, t*k), (s, t), (v, t)]):
            e = [q[i] - (F(o2[i]) + F(tt) * F(dd[i])) for i in range(3)]
            res[name].append(math.sqrt(float(sum(x*x for x in e))) / scale)
            along[name].append(abs(float(sum(e[i] * F(s[i]) for i in range(3)))) / scale)
    d = s
print(" %d squarings in %d chained moves" % (len(stretch), moves))
print(" |stretch - 1|/u at a squaring: ", stats(stretch))
for name in names:
    print(" %-26s total %s" % (name, stats(res[name])))
    print(" %-26s along %s" % ("", stats(along[name])))
print("   (the direction entering such a move is itself up to 16u off unit length, unscaled, under today's rule)")
