"""Section 4 of the probe (plain f64); run: python3 -I probe4.py"""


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


print("== 4. an edge end against its line after a chain: the vertex is moved as a point,")
print("   the line as origin + direction; |vertex - line(t)| in units of u*(|vertex| + |t|)")
for n in (100, 1000, 10000):
    out = {"today (t stretched)": [], "normalize, t kept": [], "step, t kept": []}
    for _ in range(60 if n < 10000 else 12):
        d0 = rand_unit(); o = tuple(rnd.uniform(-300, 300) for _ in range(3)); t0 = rnd.uniform(-600, 600)
        vtx = tuple(o[i] + t0 * d0[i] for i in range(3))
        dt, tt = d0, t0; dn = d0; ds = d0
        for i in range(n):
            m = rotation(rand_unit(), rnd.uniform(0, 2*math.pi)); b = tuple(rnd.uniform(-1, 1) for _ in range(3))
            if norm(tuple(dot(m[j], vtx) + b[j] for j in range(3))) > 900: b = (0.0, 0.0, 0.0)
            vtx = tuple(dot(m[j], vtx) + b[j] for j in range(3)); o = tuple(dot(m[j], o) + b[j] for j in range(3))
            dt, k = today(mat_vec(m, dt)); tt *= k
            dn = normalize(mat_vec(m, dn)); ds = step(mat_vec(m, ds))
        scale = U * (norm(vtx) + abs(t0))
        for name, (dd, t) in zip(out, [(dt, tt), (dn, t0), (ds, t0)]):
            out[name].append(norm(tuple(vtx[i] - (o[i] + t * dd[i]) for i in range(3))) / scale)
    for name, a in out.items():
        a = sorted(a); print(" n=%-6d %-22s median %.1f  max %.1f" % (n, name, a[len(a)//2], a[-1]))
